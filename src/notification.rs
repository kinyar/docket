use notify_rust::Notification;

// update to include a tick to complete or snooze
pub fn notification_popup(reminder: String) {
    let reminder_message = format!("Psst, it's time to {}", reminder);
    Notification::new()
        .summary("Docket")
        .body(&reminder_message)
        .show().unwrap();
}

