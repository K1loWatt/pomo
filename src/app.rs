use crate::config::Config;
use std::time::{Duration, Instant};

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Phase {
    Focus,
    ShortBreak,
    LongBreak,
}

impl Phase {
    pub fn label(self) -> &'static str {
        match self {
            Phase::Focus => "FOCUS",
            Phase::ShortBreak => "SHORT BREAK",
            Phase::LongBreak => "LONG BREAK",
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Screen {
    Timer,
    Settings,
}

/// Rows of the settings panel.
pub const FIELDS: [&str; 7] = [
    "Focus length",
    "Short break",
    "Long break",
    "Rounds before long break",
    "Auto-start next phase",
    "Popup notification",
    "Sound",
];

pub struct App {
    pub config: Config,
    pub phase: Phase,
    pub screen: Screen,
    pub selected: usize,
    pub rounds_done: u32,
    pub message: Option<String>,
    pub quit: bool,
    /// Set while running.
    deadline: Option<Instant>,
    /// Time left while paused.
    left: Duration,
    /// (finished, next) set when a phase ends on its own.
    done: Option<(Phase, Phase)>,
    /// Phase was untouched (full and paused) when settings opened.
    fresh: bool,
}

impl App {
    pub fn new(config: Config) -> Self {
        let mut app = Self {
            config,
            phase: Phase::Focus,
            screen: Screen::Timer,
            selected: 0,
            rounds_done: 0,
            message: None,
            quit: false,
            deadline: None,
            left: Duration::ZERO,
            done: None,
            fresh: true,
        };
        app.left = app.total();
        app
    }

    pub fn total(&self) -> Duration {
        let m = match self.phase {
            Phase::Focus => self.config.focus_min,
            Phase::ShortBreak => self.config.short_break_min,
            Phase::LongBreak => self.config.long_break_min,
        };
        Duration::from_secs(u64::from(m) * 60)
    }

    pub fn remaining(&self) -> Duration {
        self.deadline
            .map(|d| d.saturating_duration_since(Instant::now()))
            .unwrap_or(self.left)
    }

    /// 1.0 = full phase left, 0.0 = done.
    pub fn fraction_left(&self) -> f64 {
        (self.remaining().as_secs_f64() / self.total().as_secs_f64()).clamp(0.0, 1.0)
    }

    pub fn running(&self) -> bool {
        self.deadline.is_some()
    }

    pub fn toggle(&mut self) {
        match self.deadline.take() {
            Some(d) => self.left = d.saturating_duration_since(Instant::now()),
            None => self.deadline = Some(Instant::now() + self.left),
        }
    }

    pub fn reset(&mut self) {
        self.deadline = None;
        self.left = self.total();
    }

    pub fn skip(&mut self) {
        self.next_phase(false);
    }

    pub fn tick(&mut self) {
        if self.running() && self.remaining().is_zero() {
            self.next_phase(true);
        }
    }

    fn next_phase(&mut self, finished: bool) {
        let prev = self.phase;
        self.phase = match self.phase {
            Phase::Focus => {
                if finished {
                    self.rounds_done += 1;
                }
                if finished && self.rounds_done % self.config.rounds_before_long == 0 {
                    Phase::LongBreak
                } else {
                    Phase::ShortBreak
                }
            }
            _ => Phase::Focus,
        };
        self.left = self.total();
        let auto = finished && self.config.auto_start;
        self.deadline = auto.then(|| Instant::now() + self.left);
        if finished {
            self.done = Some((prev, self.phase));
        }
    }

    pub fn take_done(&mut self) -> Option<(Phase, Phase)> {
        self.done.take()
    }

    // ---- settings panel ----

    pub fn field_value(&self, i: usize) -> String {
        let c = &self.config;
        let onoff = |b: bool| if b { "on" } else { "off" }.to_string();
        match i {
            0 => format!("{} min", c.focus_min),
            1 => format!("{} min", c.short_break_min),
            2 => format!("{} min", c.long_break_min),
            3 => c.rounds_before_long.to_string(),
            4 => onoff(c.auto_start),
            5 => onoff(c.notification),
            _ => onoff(c.sound),
        }
    }

    pub fn adjust(&mut self, delta: i32) {
        let c = &mut self.config;
        let step = |v: &mut u32| *v = (*v as i32 + delta).max(1) as u32;
        match self.selected {
            0 => step(&mut c.focus_min),
            1 => step(&mut c.short_break_min),
            2 => step(&mut c.long_break_min),
            3 => step(&mut c.rounds_before_long),
            4 => c.auto_start = !c.auto_start,
            5 => c.notification = !c.notification,
            _ => c.sound = !c.sound,
        }
        self.config = self.config.clone().clamped();
    }

    pub fn open_settings(&mut self) {
        self.screen = Screen::Settings;
        self.message = None;
        self.fresh = !self.running() && self.left == self.total();
    }

    pub fn close_settings(&mut self) {
        self.screen = Screen::Timer;
        self.message = Some(match self.config.save() {
            Ok(()) => "Settings saved".into(),
            Err(e) => format!("Could not save settings: {e}"),
        });
        // A phase that hadn't started takes the new length; a paused one is capped to it.
        if !self.running() {
            let total = self.total();
            self.left = if self.fresh {
                total
            } else {
                self.left.min(total)
            };
        }
    }
}
