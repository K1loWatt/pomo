use crate::app::Phase;
use notify_rust::{Notification, Timeout, Urgency};
use std::{
    io::Write,
    path::Path,
    process::{Command, Stdio},
    thread,
};

const SOUND: &str = "/usr/share/sounds/freedesktop/stereo/alarm-clock-elapsed.oga";

/// Fire the desktop notification and/or sound for a finished phase.
/// Runs in background threads so the UI never blocks.
pub fn phase_done(finished: Phase, next: Phase, popup: bool, sound: bool) {
    if popup {
        let summary = format!("{} finished", title(finished));
        let body = format!("Next: {}", title(next));
        thread::spawn(move || {
            // Critical + no timeout: stays on screen until dismissed, shown on every workspace.
            let _ = Notification::new()
                .appname("Pomodoro")
                .summary(&summary)
                .body(&body)
                .icon("alarm-clock")
                .urgency(Urgency::Critical)
                .timeout(Timeout::Never)
                .show();
        });
    }
    if sound {
        thread::spawn(play_sound);
    }
}

fn play_sound() {
    if Path::new(SOUND).exists() {
        for player in ["pw-play", "paplay"] {
            let ok = Command::new(player)
                .arg(SOUND)
                .stdin(Stdio::null())
                .stdout(Stdio::null())
                .stderr(Stdio::null())
                .status()
                .is_ok_and(|s| s.success());
            if ok {
                return;
            }
        }
    }
    // Fallback: terminal bell.
    let mut out = std::io::stdout();
    let _ = out.write_all(b"\x07").and_then(|_| out.flush());
}

fn title(p: Phase) -> &'static str {
    match p {
        Phase::Focus => "Focus",
        Phase::ShortBreak => "Short break",
        Phase::LongBreak => "Long break",
    }
}
