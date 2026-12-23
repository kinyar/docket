use chrono::{DateTime, Local, NaiveDateTime, NaiveTime, TimeDelta, TimeZone};
use crate::app::{App, InputMode};
use ratatui::layout::{Constraint, Layout, Position};
use ratatui::prelude::{Color, Line, Stylize, Text};
use ratatui::style::{Modifier, Style};
use ratatui::widgets::{Block, Clear, Paragraph};
use ratatui::Frame;
use crate::store::csv_path;

impl App {
    pub fn reminder_popup(&self, frame:&mut Frame, ) {
        let centered_area = frame.area().centered(Constraint::Percentage(60), Constraint::Percentage(20));
        // clears out any background in the area before rendering the popup
        frame.render_widget(Clear, centered_area);
        let input = Paragraph::new(self.input.as_str())
            .style(match self.input_mode {
                InputMode::Normal => Style::default(),
                InputMode::Editing => Style::default().fg(Color::Yellow),
                InputMode::Deleting => Style::default().fg(Color::Red),
            })
            .block(Block::bordered().title("Input"));
        frame.render_widget(input, centered_area);
        // Handling input
        let layout = Layout::vertical([Constraint::Length(1)]);
        let [help_area] = frame.area().layout(&layout);
        let input_area = centered_area;

        let (msg, style) = match self.input_mode {
            InputMode::Normal => (
                vec![
                    "Press ".into(),
                    "q".bold(),
                    " to exit, ".into(),
                    "e".bold(),
                    " to start editing.".bold(),
                ],
                Style::default().add_modifier(Modifier::RAPID_BLINK),
            ),
            InputMode::Editing => (
                vec![
                    "Press ".into(),
                    "Esc".bold(),
                    " to stop editing, ".into(),
                    "Enter".bold(),
                    " to record the message ".into(),
                ],
                Style::default(),
            ),
            InputMode::Deleting => (
                vec!["Press ".into(),
                     "N".bold(),
                     " to go back, ".into(),
                     "Y".bold(),
                     " to delete ".into(),
                ],
                Style::default(),
                )
        };
        let text = Text::from(Line::from(msg)).patch_style(style);
        let help_message = Paragraph::new(text);
        frame.render_widget(help_message, help_area);

        match self.input_mode {
            // Hide the cursor. `Frame` does this by default, so we don't need to do anything here
            InputMode::Normal => {}
            #[expect(clippy::cast_possible_truncation)]
            InputMode::Editing => frame.set_cursor_position(Position::new(
                // Draw the cursor at the current position in the input field.
                // This position can be controlled via the left and right arrow key
                input_area.x + self.character_index as u16 + 1,
                // Move one line down, from the border to the input line
                input_area.y + 1,
            )),
            InputMode::Deleting => {},
        }
    }

    pub fn move_cursor_left(&mut self) {
        let cursor_moved_left = self.character_index.saturating_sub(1);
        self.character_index = self.clamp_cursor(cursor_moved_left);
    }

    pub fn move_cursor_right(&mut self) {
        let cursor_moved_right = self.character_index.saturating_add(1);
        self.character_index = self.clamp_cursor(cursor_moved_right);
    }

    pub fn enter_char(&mut self, new_char: char) {
        let index = self.byte_index();
        self.input.insert(index, new_char);
        self.move_cursor_right();
    }
    fn byte_index(&self) -> usize {
        self.input
            .char_indices()
            .map(|(i, _)| i)
            .nth(self.character_index)
            .unwrap_or(self.input.len())
    }

    pub fn delete_char(&mut self) {
        let is_not_cursor_leftmost = self.character_index != 0;
        if is_not_cursor_leftmost {
            let current_index = self.character_index;
            let from_left_to_current_index = current_index - 1;

            // Getting all characters before the selected character.
            let before_char_to_delete = self.input.chars().take(from_left_to_current_index);
            // Getting all characters after selected character.
            let after_char_to_delete = self.input.chars().skip(current_index);

            // Put all characters together except the selected one.
            // By leaving the selected one out, it is forgotten and therefore deleted.
            self.input = before_char_to_delete.chain(after_char_to_delete).collect();
            self.move_cursor_left();
        }
    }

    fn clamp_cursor(&self, new_cursor_pos: usize) -> usize {
        new_cursor_pos.clamp(0, self.input.chars().count())
    }

    const fn reset_cursor(&mut self) {
        self.character_index = 0;
    }

    // submit add message
    pub fn submit_message(&mut self) {
        self.reminder_list.reminders.push((self.input.clone(), Self::default_time(), false));
        self.write_reminders();
        self.input.clear();
        self.reset_cursor();
        self.counter += 1;
    }

    // submit edit time
    pub fn submit_edit_time(&mut self) {
        // take the input string
        // take selected reminder if no selected reminder close here
        // update reminder time in list
        let index = self.reminder_list.state.selected();
        match index {
            None => {
                self.edit_reminder_popup = false;
                self.input_mode = InputMode::Normal;
            }
            Some(i) => {
                let message = self.reminder_list.reminders[i].0.clone();
                self.delete_message(i);
                let input_time = self.input.clone();
                let date_time = Self::convert_time(input_time);
                self.reminder_list.reminders.push((message, date_time, false));
                self.write_reminders();
                self.input.clear();
                self.reset_cursor();
                self.counter += 1;
            }
        }
    }

    fn default_time() -> DateTime<Local> {
        let tomorrow = Local::now() + TimeDelta::days(1);
        let default_time = NaiveTime::from_hms_opt(10, 0, 0).expect("Default time");
        let reminder_at_time = tomorrow.with_time(default_time).unwrap();
        // if system time hits this time push reminder
        reminder_at_time
    }

    pub fn convert_time(time_string: String) -> DateTime<Local> {
        // string like 17:00 16/23/26
        let converted_time;
        let with_date ;
        match time_string.split_once(' '){
            None => { with_date = false; }
            Some(_) => { with_date = true; }
        };
        if with_date {
            converted_time = NaiveDateTime::parse_from_str(&time_string,"%H:%M %d/%m/%y").unwrap();
        } else {
            let time = NaiveTime::parse_from_str(&time_string,"%H:%M").unwrap();
            // if local time now has passed time then set day to tomorrow
            if Local::now().time() > time {
                let tomorrow = Local::now() + TimeDelta::days(1);
                converted_time = NaiveDateTime::new(tomorrow.date_naive(), time);
            } else {
                converted_time = NaiveDateTime::new(Local::now().date_naive(), time);
            }
        }
        Local.from_local_datetime(&converted_time).unwrap()
    }

    // get rid of unwraps pls
    pub fn write_reminders(&mut self) {
        // earliest to latest
        self.reminder_list.reminders.sort_by_key(|(_, time, _)| *time);

        let mut wtr = csv::Writer::from_path(csv_path()).unwrap();
        wtr.write_record(["Reminders", "Time", "Notified"]).unwrap();
        for (reminder, time, fired) in &self.reminder_list.reminders {
            wtr.write_record(&[reminder, &time.to_rfc3339(), &fired.to_string()]).unwrap();
        }
        wtr.flush().unwrap();
    }

    pub fn delete_popup(&mut self, frame:&mut Frame) {
        let centered_area = frame.area().centered(Constraint::Percentage(60), Constraint::Percentage(20));
        let delete_message = Paragraph::new("Press 'Backspace' to delete and 'ESC' to go back.")
            .style(match self.input_mode {
                InputMode::Normal => Style::default(),
                InputMode::Editing => Style::default(),
                InputMode::Deleting => Style::default().fg(Color::Red),
            })
            .block(Block::bordered().title("WAIT!! they don't love you like ily"));
        frame.render_widget(delete_message, centered_area);
    }

    pub fn edit_reminder_popup(&mut self, frame:&mut Frame) {
        let centered_area = frame.area().centered(Constraint::Percentage(60), Constraint::Percentage(20));
        // clears out any background in the area before rendering the popup
        frame.render_widget(Clear, centered_area);
        let input = Paragraph::new(self.input.as_str())
            .style(Style::default().fg(Color::Yellow))
            .block(Block::bordered().title(" Time manipulation(HH:MM) or (HH:MM dd/mm/yy) "));
        frame.render_widget(input, centered_area);
        // Handling input
        let layout = Layout::vertical([Constraint::Length(1)]);
        let [help_area] = frame.area().layout(&layout);
        let input_area = centered_area;

        let (msg, style) =(
                vec![
                    "Press ".into(),
                    "Esc".bold(),
                    " to stop editing, ".into(),
                    "Enter".bold(),
                    " to update the time.".into(),
                ],
                Style::default(),
            );
        let text = Text::from(Line::from(msg)).patch_style(style);
        let help_message = Paragraph::new(text);
        frame.render_widget(help_message, help_area);

        frame.set_cursor_position(Position::new(
            // Draw the cursor at the current position in the input field.
            // This position can be controlled via the left and right arrow key
            input_area.x + self.character_index as u16 + 1,
            // Move one line down, from the border to the input line
            input_area.y + 1,
        ))
    }
}