
#[cfg(test)]
mod tests {
    use crate::app::App;
    use crate::notification::{notification_popup};
    use crossterm::event::KeyCode;
    use csv::Reader;

    #[test]
    fn handle_key_event_test() {
        let mut app = App::default();
        app.handle_key_event(KeyCode::Char('q').into());
        assert!(app.exit);
    }

    #[test]
    fn read_csv_file_test() {
        let mut rdr = Reader::from_path("src/reminders.csv").unwrap();
        for result in rdr.records() {
            let record = result.unwrap();
            println!("{:?}", record);
        }
    }

    #[test]
    fn convert_time_test() {
        let mut app = App::default();
        app.input = String::from("17:00 16/08/26");
        App::convert_time(app.input);
    }

    #[test]
    fn notify_rust_test() {
        notify_rust::set_application("com.apple.Terminal").unwrap();
        let reminder = "Wash the dishes".to_string();
        notification_popup(reminder);
    }
}
