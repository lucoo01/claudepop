//! Persistent settings.
//!
//! Everything is advisory: a missing or corrupt file falls back to defaults
//! rather than failing to start, because a notification daemon that will not
//! run is worse than one with default behaviour.

use std::fs;
use std::path::PathBuf;

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct Config {
    /// `corner` | `center`
    pub info_position: String,
    /// Show action cards centred on the primary monitor.
    pub action_center: bool,
    /// Respect fullscreen / focus assist and defer instead of popping.
    pub respect_shell_state: bool,
    /// Delay (ms) before showing an info card when the project is foreground.
    pub foreground_delay_ms: u64,
    /// Projects matching these names never notify.
    pub muted_projects: Vec<String>,
    /// Notifications paused until this epoch-millis (0 = not paused).
    pub paused_until_ms: u64,
    /// Play a sound with action cards.
    pub sound: bool,
    /// Destroy the WebView after this many idle minutes (0 = never).
    pub idle_teardown_minutes: u64,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            info_position: "corner".to_string(),
            action_center: true,
            respect_shell_state: true,
            foreground_delay_ms: 1500,
            muted_projects: Vec::new(),
            paused_until_ms: 0,
            sound: true,
            idle_teardown_minutes: 0,
        }
    }
}

pub fn config_dir() -> PathBuf {
    dirs::config_dir()
        .unwrap_or_else(std::env::temp_dir)
        .join("claudepop")
}

pub fn config_path() -> PathBuf {
    config_dir().join("config.json")
}

impl Config {
    pub fn load() -> Self {
        let path = config_path();
        let Ok(raw) = fs::read_to_string(&path) else {
            return Self::default();
        };
        serde_json::from_str(&raw).unwrap_or_default()
    }

    pub fn save(&self) -> std::io::Result<()> {
        let dir = config_dir();
        fs::create_dir_all(&dir)?;
        let raw = serde_json::to_string_pretty(self)
            .map_err(|e| std::io::Error::new(std::io::ErrorKind::InvalidData, e))?;
        let tmp = dir.join(".config.json.tmp");
        fs::write(&tmp, raw)?;
        fs::rename(tmp, dir.join("config.json"))
    }

    pub fn is_muted(&self, project: &str) -> bool {
        self.muted_projects
            .iter()
            .any(|p| p.eq_ignore_ascii_case(project))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn defaults_are_sane() {
        let c = Config::default();
        assert_eq!(c.info_position, "corner");
        assert!(c.respect_shell_state);
        assert_eq!(c.paused_until_ms, 0);
    }

    #[test]
    fn unknown_and_missing_fields_fall_back() {
        let c: Config = serde_json::from_str(r#"{"info_position":"center"}"#).unwrap();
        assert_eq!(c.info_position, "center");
        assert!(c.respect_shell_state, "missing field keeps default");

        let c: Config = serde_json::from_str(r#"{"future_field":true}"#).unwrap();
        assert_eq!(c.info_position, "corner");
    }

    #[test]
    fn mute_matching_is_case_insensitive() {
        let mut c = Config::default();
        c.muted_projects.push("Yidesk".into());
        assert!(c.is_muted("yidesk"));
        assert!(!c.is_muted("other"));
    }
}
