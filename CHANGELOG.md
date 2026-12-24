### v0.1.0
Initial version for docket:
- Includes adding a new reminder.
- Counter increments after reminder is added,

### v0.1.1
- Introducing highlighting, on selected items
- Started working on deletion

### v0.1.2
- Complete deletion
- Introduced some tweaks

### v0.1.3
- Update reminders to save the time they were added.
- Update app tests and app.

### v0.1.4
- Update allowing for users to edit the times of reminders.
- Include test for the convert time function.

### v0.1.5
- Add notifications so that users can see a popup when a reminder is due.

### v0.2.0
- Order the reminders in the csv file by date earliest to latest.
- Update the path name to the reminders.csv file
- Calculate the time between the first reminder in the list and the local time now and
  add a fired bool to reminders to see if they've been fired already.
- Add a snooze until the next reminder is due then fire a notification when it is due with the reminder.
- Update write and read to include fired or not fired flags.

### v1.0.0
- Add Readme, license and update notifications to not just work on Mac.