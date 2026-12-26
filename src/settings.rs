use crate::i18n::Lang;
use serde::{Deserialize, Serialize};
use std::{io, path::PathBuf};

pub const LIMIT_RANGE: std::ops::RangeInclusive<f32> = 30.0..=100.0;

/// In seconds.
pub const ALERT_DELAYS: [f32; 6] = [0.0, 0.5, 1.0, 2.0, 3.0, 5.0];

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Device {
    pub id: String,
    pub name: String,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    pub limit: f32,
    /// For how many seconds the voice has to stay above the limit.
    pub alert_delay: f32,
    pub volume: f32,
    // `None` in the ones below means the default: the one of Windows, or the built-in chime.
    pub microphone: Option<Device>,
    pub output: Option<Device>,
    pub sound: Option<PathBuf>,
    pub language: Option<Lang>,
    pub auto_update: bool,
    /// When Lodab last looked for a new version by itself, in seconds since 1970.
    pub update_checked: u64,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            limit: 80.0,
            alert_delay: 0.5,
            volume: 0.5,
            microphone: None,
            output: None,
            sound: None,
            language: None,
            auto_update: true,
            update_checked: 0,
        }
    }
}

fn file() -> PathBuf {
    PathBuf::from(std::env::var_os("APPDATA").unwrap_or_default()).join(r"Lodab\settings.json")
}

impl Settings {
    fn parse(text: &str) -> Self {
        let mut s: Self = serde_json::from_str(text).unwrap_or_default();
        s.limit = s.limit.clamp(*LIMIT_RANGE.start(), *LIMIT_RANGE.end());
        s.alert_delay = s.alert_delay.clamp(0.0, 5.0);
        s.volume = s.volume.clamp(0.0, 1.0);
        s
    }

    pub fn load() -> Self {
        Self::parse(&std::fs::read_to_string(file()).unwrap_or_default())
    }

    pub fn save(&self) -> io::Result<()> {
        std::fs::create_dir_all(file().parent().unwrap())?;
        std::fs::write(file(), serde_json::to_string_pretty(self)?)
    }

    pub fn lang(&self) -> Lang {
        self.language.unwrap_or_else(Lang::of_windows)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn round_trips() {
        let s = Settings {
            limit: 72.0,
            alert_delay: 2.0,
            volume: 0.3,
            microphone: Some(Device { id: "wasapi:{1}".into(), name: "Microphone".into() }),
            output: None,
            sound: Some(r"C:\Sons\Olá 你好.mp3".into()),
            language: Some(Lang::Portuguese),
            auto_update: false,
            update_checked: 1_800_000_000,
        };
        let text = serde_json::to_string(&s).unwrap();
        assert!(text.contains(r#""language":"pt-BR""#), "{text}");
        assert_eq!(Settings::parse(&text), s);
    }

    #[test]
    fn tolerates_broken_partial_and_out_of_range_files() {
        assert_eq!(Settings::parse("{oops"), Settings::default());
        let s = Settings::parse(r#"{"limit": 70}"#);
        assert_eq!((s.limit, s.auto_update), (70.0, true));
        let s = Settings::parse(r#"{"limit": 900, "alert_delay": -1, "volume": -4}"#);
        assert_eq!((s.limit, s.alert_delay, s.volume), (100.0, 0.0, 0.0));
    }
}
