# Docket

A terminal reminder app with desktop notifications. Add reminders in a TUI, and Docket notifies you when they're due, even when the TUI is minimised.

```
╭━━━━━━━━━━━━━━━━━ Docket ━━━━━━━━━━━━━━━━━╮
┃          Reminders: 3                    ┃
┃ ╭ Reminders ───────────────────────────╮ ┃
┃ │=^.^= 1: Do the laundry               │ ┃
┃ │      2: Wash the dishes              │ ┃
┃ │      3: Email wifi provider          │ ┃
┃ ╰──────────────────────────────────────╯ ┃
╰━ Add <A> Edit <E> Delete <BK> Quit <Q> ━━╯
```

## Features

- Keyboard-driven TUI built with [ratatui](https://ratatui.rs)
- Reminders sorted earliest to latest in CSV file.
- Desktop notifications via [notify-rust](https://crates.io/crates/notify-rust)
- Each reminder fires once, then stays in your list until you delete it.
- Plain CSV storage you can read or back up.

## Install

Requires [Rust](https://rustup.rs).

```bash
cargo install --git https://github.com/kinyar/docket
```

This puts `docket` in `~/.cargo/bin`.

## Usage

```bash
docket               # open the TUI
```

### Keys
*non case sensitive*

| Key       | Action                   |
|-----------|--------------------------|
| `↑` / `↓` | Move selection           |
| `A`       | Add a reminder           |
| `E`       | Edit time                |
| `BKSPC`   | Delete selected reminder |
| `Esc`     | Close the popup          |
| `Q`       | Quit                     |

### Time format
Reminders are, by default set to remind at 10am tomorrow from when you set the reminder.
You can edit the time/day that the reminder would fire by clicking 'E'.

Enter times as `HH:MM DD/MM/YYYY` (24-hour, day first), e.g. `14:30 12/03/2026`.
Or enter times as `HH:MM` to update time but not the day.

## Where your data lives

| OS | Path |
|----|------|
| Linux | `~/.local/share/docket/reminders.csv` |
| macOS | `~/Library/Application Support/docket/reminders.csv` |
| Windows | `%APPDATA%\docket\reminders.csv` |

Format:

```csv
Reminders,Time,Fired
where did my file go,2026-12-30T10:00:00+00:00,false
```

Times are RFC 3339. `Fired` records whether the notification has already been sent.

## How it works

- Reminders are kept in memory and saved to the CSV on every change.
- The app sleeps until the earliest unfired reminder is due, waking at least every hour so laptop sleep and clock changes don't cause missed reminders.
- When a reminder is due it sends a notification and sets `Fired = true`.
- Reminders that came due while the machine was off fire the next time docket is open.

## Future features
- Background mode that can start automatically at login.

## License

Copyright (c) 2026 Kinya

Permission is hereby granted, free of charge, to any person obtaining a copy
of this software and associated documentation files (the "Software"), to deal
in the Software without restriction, including without limitation the rights
to use, copy, modify, merge, publish, distribute, sublicense, and/or sell
copies of the Software, and to permit persons to whom the Software is
furnished to do so, subject to the following conditions:

The above copyright notice and this permission notice shall be included in all
copies or substantial portions of the Software.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,
OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE
SOFTWARE.