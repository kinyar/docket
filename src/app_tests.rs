use crossterm::event::KeyCode;
use crate::app::App;

#[cfg(test)]
mod tests {
    use csv::Reader;
    use super::*;
    #[test]
    fn handle_key_event_test() {
        let mut app = App::default();
        app.handle_key_event(KeyCode::Char('q').into());
        assert!(app.exit);
    }

    #[test]
    fn read_csv_file() {
        let mut rdr = Reader::from_path("src/reminders.csv").unwrap();
        for result in rdr.records() {
            let record = result.unwrap();
            println!("{:?}", record);
        }
    }
}