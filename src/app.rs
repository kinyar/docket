use crossterm::event;
use crossterm::event::{Event, KeyCode, KeyEvent, KeyEventKind};
use ratatui::buffer::Buffer;
use ratatui::layout::{Constraint, Rect};
use ratatui::prelude::{Line, Span, Stylize, Text, Widget};
use ratatui::symbols::border;
use ratatui::widgets::{Block, HighlightSpacing, List, ListItem, ListState, Paragraph};
use ratatui::{DefaultTerminal, Frame};
use std::io;
use std::time::Duration;
use chrono::{DateTime, Local};
use csv::Reader;
use ratatui::style::palette::tailwind::{FUCHSIA};
use ratatui::style::{Modifier, Style};
use crate::notification::notification_popup;
use crate::store::csv_path;

#[derive(Debug, Default)]
pub struct App {
    pub counter: u8,
    pub exit: bool,
    pub reminder_list: ReminderList,
    pub input: String,
    pub add_popup: bool,
    pub delete_popup: bool,
    pub input_mode: InputMode,
    pub character_index: usize,
    pub edit_reminder_popup: bool,
}

#[derive(Debug, Default)]
pub struct ReminderList {
    pub reminders: Vec<(String, DateTime<Local>, bool)>,
    pub state: ListState,
}

#[derive(Debug, Default)]
pub enum InputMode {
    #[default]
    Normal,
    Editing,
    Deleting,
}

const MAX_SNOOZE: Duration = Duration::from_hours(1); // re-check at least this often
const IDLE_SNOOZE: Duration = Duration::from_secs(3600); // no reminders at all

impl App {
    pub fn run(&mut self, terminal: &mut DefaultTerminal) -> io::Result<()> {
        //read from csv
        //add reminders to reminders list
        self.read_reminders();
        self.check_for_notifications();
        while !self.exit {
            terminal.draw(|frame| self.draw(frame))?;
            self.handle_events()?;
        }
        Ok(())
    }

    fn draw(&mut self, frame:&mut Frame) {
        frame.render_widget(&* self, frame.area());
        if self.add_popup {
            self.reminder_popup(frame);
        }
        else if self.delete_popup {
            self.delete_popup(frame);
        }
        else if self.edit_reminder_popup {
            self.input_mode = InputMode::Editing;
            self.edit_reminder_popup(frame);
        }

        let messages_area = frame.area().centered(Constraint::Percentage(100), Constraint::Percentage(70));
        let messages: Vec<ListItem> = self
            .reminder_list.reminders
            .iter()
            .enumerate()
            .map(|(i, m)| {
                let i = i+1;
                let m = &m.0;
                let content = Line::from(Span::raw(format!("{i}: {m}")));
                ListItem::new(content)
            })
            .collect();
        let messages = List::new(messages).block(Block::bordered().title(" Reminders "))
            .highlight_style(Style::new().bg(FUCHSIA.c800).add_modifier(Modifier::BOLD))
            .highlight_symbol("^-^ ")
            .highlight_spacing(HighlightSpacing::Always);
        frame.render_stateful_widget(messages, messages_area,&mut self.reminder_list.state);
    }

    fn handle_events(&mut self) -> io::Result<()> {
        let wait = self
            .time_until_next_notification()
            .unwrap_or(IDLE_SNOOZE)
            .min(MAX_SNOOZE);

        if event::poll(wait)? {
            if let Event::Key(key_event) = event::read()? {
                if key_event.kind == KeyEventKind::Press {
                    self.handle_key_event(key_event);
                }
            }
        }

        self.check_for_notifications();
        Ok(())
    }

    pub fn handle_key_event(&mut self, key_event: KeyEvent) {
        match self.input_mode {
            InputMode::Normal => match key_event.code {
                KeyCode::Char('a') => {self.add_reminder();
                    self.input_mode = InputMode::Editing},
                KeyCode::Backspace => {self.delete_reminder()},
                KeyCode::Char('q') => {self.exit()},
                KeyCode::Up => {self.select_previous()},
                KeyCode::Down => {self.select_next()},
                KeyCode::Char('e') => self.edit_reminder(),
                _ => {}
            },
            InputMode::Editing if key_event.kind == KeyEventKind::Press => match key_event.code {
                // If the self mode is add then submit message.
                // If the self mode is edit then call a different function.
                KeyCode::Enter => {
                    if self.add_popup {
                        self.submit_message()
                    } else if self.edit_reminder_popup {
                        self.submit_edit_time()
                    }
                },
                KeyCode::Char(to_insert) => self.enter_char(to_insert),
                KeyCode::Backspace => self.delete_char(),
                KeyCode::Left => self.move_cursor_left(),
                KeyCode::Right => self.move_cursor_right(),
                KeyCode::Esc => {self.add_popup = false; self.edit_reminder_popup = false; self.input_mode = InputMode::Normal},
                _ => {}
            },
            InputMode::Editing => {},
            InputMode::Deleting if key_event.kind == KeyEventKind::Press => match key_event.code {
                // Backspace to confirm, Esc to go back
                KeyCode::Esc => {self.delete_popup = false; self.input_mode = InputMode::Normal; },
                KeyCode::Backspace => {
                    // Deletion has been confirmed, proceed to delete
                    let index = self.reminder_list.state.selected();
                    match index {
                        Some(i) => {self.delete_message(i);
                        // save state as something has been deleted.
                            self.write_reminders();
                            self.delete_popup = false;
                            self.input_mode = InputMode::Normal;
                        },
                        None => {
                            self.delete_popup = false;
                            self.input_mode = InputMode::Normal;
                        },
                    }
                },
                _ => {}
                },
            InputMode::Deleting => {}
        }
    }

    pub fn delete_message(&mut self, index: usize){
        self.reminder_list.reminders.remove(index);
        self.counter -= 1;
    }

    fn time_until_next_notification(&self) -> Option<Duration> {
        let now = Local::now();
        self.reminder_list
            .reminders
            .iter()
            .filter(|(_, _, fired)| !fired)
            .map(|(_, time, _)| *time)
            .min()
            .map(|first| (first - now).to_std().unwrap_or(Duration::ZERO))
    }

    fn check_for_notifications(&mut self) {
        let now = Local::now();
        let mut changed = false;

        for (reminder, time, fired) in self.reminder_list.reminders.iter_mut() {
            if !*fired && *time <= now {
                notification_popup(reminder.clone());
                *fired = true;
                changed = true;
            }
        }

        if changed {
            self.write_reminders();
        }
    }

    fn exit(&mut self) { self.exit = true; }
    fn add_reminder(&mut self) {
        self.add_popup = true;
    }
    fn delete_reminder(&mut self) {
        self.delete_popup = true;
        self.input_mode = InputMode::Deleting;
    }

    fn edit_reminder(&mut self) {
        self.edit_reminder_popup = true;
        // call edit reminder popup
        // check for selected reminder
        // take new string for date and time
        // break string up, convert to datetime
        // input new reminder at point in list with updated time.
    }

    fn select_previous(&mut self) {
        self.reminder_list.state.select_previous();
    }

    fn select_next(&mut self) {
        self.reminder_list.state.select_next();
    }

    fn read_reminders(&mut self) {
        let path = csv_path();
        if !path.exists() {
            return; // first run, nothing to load
        }
        let mut rdr = Reader::from_path(path).unwrap();
        for result in rdr.records() {
            let record = result.unwrap();
            let reminder = record[0].to_string();
            let time = DateTime::parse_from_rfc3339(&record[1]).unwrap().with_timezone(&Local);
            let fired = record.get(2) == Some("true");
            self.reminder_list.reminders.push((reminder, time, fired));
            self.counter += 1;
        }
    }
}

impl Widget for &App {
    fn render(self, area: Rect, buf: &mut Buffer) {
        // Any time this is updated please update the test
        let title = Line::from(" Docket ".bold());
        // These instruct the user on how to use the TUI
        let mut instructions = Line::from(vec![
            " Add ".into(),
            "<A>".blue().bold(),
            " Edit Time ".into(),
            "<E>".blue().bold(),
            " Delete ".into(),
            "<BCKSPC>".blue().bold(),
            " Quit ".into(),
            "<Q> ".blue().bold(),
        ]);
        // potentially could move to add popup section
        if self.add_popup {
            instructions.push_span("Exit Add ");
            instructions.push_span("<ESC> ".blue().bold());
        }

        if self.delete_popup {
            instructions.push_span("Exit Delete ");
            instructions.push_span("<N> ".blue().bold());
        }

        // This is just a space blocker
        let block = Block::bordered()
            .title(title.centered())
            .title_bottom(instructions.centered())
            .border_set(border::THICK);

        // This is sub text for under the title, display how many pending reminders
        let counter_text = Text::from(vec![Line::from(vec![
            "Reminders: ".into(),
            self.counter.to_string().green(),
        ])]);

        Paragraph::new(counter_text)
            .centered()
            .block(block)
            .render(area, buf);
    }
}