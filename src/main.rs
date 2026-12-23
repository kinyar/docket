mod app;
mod app_tests;
mod reminder_handler;
mod notification;
mod store;

use std::io;
use crate::app::App;

fn main() -> io::Result<()> {
    notify_rust::set_application("com.apple.Terminal").unwrap();
    ratatui::run(|terminal| App::default().run(terminal))
}
