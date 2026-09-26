use crossterm::event;
use crossterm::event::{Event, KeyCode, KeyEvent, KeyEventKind};
use ratatui::buffer::Buffer;
use ratatui::layout::{Constraint, Rect};
use ratatui::prelude::{Line, Span, Stylize, Text, Widget};
use ratatui::symbols::border;
use ratatui::widgets::{Block, List, ListItem, Paragraph};
use ratatui::{DefaultTerminal, Frame};
use std::io;
use csv::Reader;

#[derive(Debug, Default)]
pub struct App {
    pub counter: u8,
    pub exit: bool,
    pub reminders: Vec<String>,
    pub input: String,
    pub add_popup: bool,
    pub input_mode: InputMode,
    pub character_index: usize,
}

#[derive(Debug, Default)]
pub enum InputMode {
    #[default]
    Normal,
    Editing,
}

impl App {
    pub fn run(&mut self, terminal: &mut DefaultTerminal) -> io::Result<()> {
        //read from csv
        //add reminders to reminders list
        self.read_reminders();
        while !self.exit {
            terminal.draw(|frame| self.draw(frame))?;
            self.handle_events()?;
        }
        Ok(())
    }

    fn draw(&self, frame:&mut Frame) {
        frame.render_widget(self, frame.area());
        if self.add_popup {
            self.reminder_popup(frame);
        }

        let messages_area = frame.area().centered(Constraint::Percentage(100), Constraint::Percentage(70));
        let messages: Vec<ListItem> = self
            .reminders
            .iter()
            .enumerate()
            .map(|(i, m)| {
                let i = i+1;
                let content = Line::from(Span::raw(format!("{i}: {m}")));
                ListItem::new(content)
            })
            .collect();
        let messages = List::new(messages).block(Block::bordered().title(" Reminders "));
        frame.render_widget(messages, messages_area);
    }

    fn handle_events(&mut self) -> io::Result<()> {
        match event::read()? {
            Event::Key(key_event) if key_event.kind == KeyEventKind::Press => {
                self.handle_key_event(key_event)
            }
            _ => {}
        };
        Ok(())
    }

    pub fn handle_key_event(&mut self, key_event: KeyEvent) {
        match self.input_mode {
            InputMode::Normal => match key_event.code {
                KeyCode::Char('e') => { self.input_mode = InputMode::Editing; },
                KeyCode::Char('a') => {self.add_reminder()},
                KeyCode::Char('d') => {self.delete_reminder()},
                KeyCode::Char('q') => {self.exit()},
                KeyCode::Up => {},
                KeyCode::Down => {},
                _ => {}
            },
            InputMode::Editing if key_event.kind == KeyEventKind::Press => match key_event.code {
                KeyCode::Enter => self.submit_message(),
                KeyCode::Char(to_insert) => self.enter_char(to_insert),
                KeyCode::Backspace => self.delete_char(),
                KeyCode::Left => self.move_cursor_left(),
                KeyCode::Right => self.move_cursor_right(),
                KeyCode::Esc => {self.add_popup = false; self.input_mode = InputMode::Normal},
                _ => {}
            },
            InputMode::Editing => {}
        }
    }
    fn exit(&mut self) { self.exit = true; }
    fn add_reminder(&mut self) {
        self.add_popup = true;
    }
    fn delete_reminder(&mut self) { self.counter -= 1; }

    fn read_reminders(&mut self) {
        let mut rdr = Reader::from_path("src/reminders.csv").unwrap();
        for result in rdr.records() {
            let record = result.unwrap();
            self.reminders.push(record.as_slice().to_string());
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
            " Edit ".into(),
            "<E>".blue().bold(),
            " Delete ".into(),
            "<D>".blue().bold(),
            " Quit ".into(),
            "<Q> ".blue().bold(),
        ]);
        // potentially could move to add popup section
        if self.add_popup {
            instructions.push_span("Exit Add ");
            instructions.push_span("<ESC> ".blue().bold());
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