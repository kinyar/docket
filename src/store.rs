use std::{fs, path::PathBuf};

pub fn csv_path() -> PathBuf {
    let dir = dirs::data_dir()
        .expect("no data directory found")
        .join("docket");
    fs::create_dir_all(&dir).ok(); // create the folder on first run
    dir.join("reminders.csv")
}