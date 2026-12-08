use serde::{Deserialize, Serialize};
use std::{fs, io, path::PathBuf};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct Config {
    pub focus_min: u32,
    pub short_break_min: u32,
    pub long_break_min: u32,
    pub rounds_before_long: u32,
    pub auto_start: bool,
    pub notification: bool,
    pub sound: bool,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            focus_min: 25,
            short_break_min: 5,
            long_break_min: 15,
            rounds_before_long: 4,
            auto_start: false,
            notification: true,
            sound: true,
        }
    }
}

impl Config {
    pub fn path() -> PathBuf {
        dirs::config_dir()
            .unwrap_or_else(|| PathBuf::from("."))
            .join("pomodoro")
            .join("config.toml")
    }

    pub fn load() -> Self {
        fs::read_to_string(Self::path())
            .ok()
            .and_then(|s| toml::from_str::<Config>(&s).ok())
            .map(Config::clamped)
            .unwrap_or_default()
    }

    pub fn save(&self) -> io::Result<()> {
        let path = Self::path();
        if let Some(dir) = path.parent() {
            fs::create_dir_all(dir)?;
        }
        fs::write(
            path,
            toml::to_string_pretty(self).map_err(io::Error::other)?,
        )
    }

    pub fn clamped(mut self) -> Self {
        self.focus_min = self.focus_min.clamp(1, 180);
        self.short_break_min = self.short_break_min.clamp(1, 60);
        self.long_break_min = self.long_break_min.clamp(1, 120);
        self.rounds_before_long = self.rounds_before_long.clamp(1, 12);
        self
    }
}
