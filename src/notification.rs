use notify_rust::Notification;

pub fn notification_popup(reminder: String) {
    let reminder_message = format!("Psst, it's time to {}", reminder);
    Notification::new()
        .summary("Docket")
        .body(&reminder_message)
        .show().unwrap();
}

// if the csv time hits the system time call notification popup with reminder
