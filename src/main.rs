mod app;
mod app_tests;
mod reminder_handler;

use std::io;
use ratatui::{style::Stylize, widgets::{Widget, }, };
use crate::app::App;

fn main() -> io::Result<()> {
    ratatui::run(|terminal| App::default().run(terminal))
}
