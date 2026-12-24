mod app;
mod app_tests;
mod reminder_handler;
mod notification;
mod store;

use std::io;
use crate::app::App;

fn main() -> io::Result<()> {
    #[cfg(target_os = "macos")]
    {
        let _ = notify_rust::set_application("com.apple.Terminal");
    }
    ratatui::run(|terminal| App::default().run(terminal))
}
