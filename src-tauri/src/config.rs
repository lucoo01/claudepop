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
    /// `corner` | `center` — where info cards appear.
    pub info_position: String,
    /// Show action cards centred on the primary monitor.
    pub action_center: bool,
    /// `system` | `light` | `dark`
    pub theme: String,
    /// `system` | `zh-CN` | `en-US`
    pub locale: String,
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
    /// Info card lifetime, milliseconds.
    pub info_ttl_ms: u64,
    /// Maximum cards visible in the corner panel.
    pub max_visible: usize,
    /// `bottom-right` | `top-right` | `bottom-left` | `top-left` |
    /// `top-center` | `bottom-center`
    pub panel_corner: String,
    /// Persisted top-left of a dragged panel, physical screen pixels.
    /// `None` means use `panel_corner`.
    pub panel_pos: Option<[i32; 2]>,
    /// Panel background opacity, 0.1–1.0 (1.0 = opaque).
    pub panel_opacity: f64,
    /// Defer notifications inside the quiet window.
    pub quiet_hours_enabled: bool,
    /// `HH:MM`, local time.
    pub quiet_start: String,
    /// `HH:MM`, local time.
    pub quiet_end: String,
    /// Check GitHub Releases for a newer version once every 24 hours.
    pub auto_update_check: bool,
    /// Text scale for cards and settings, 0.8–1.5 (1.0 = default).
    pub font_scale: f64,
    /// Feishu (Lark) group bot webhook URL. Empty = disabled.
    pub feishu_webhook: String,
    /// WeCom (WeChat Work) group bot webhook URL. Empty = disabled.
    pub wecom_webhook: String,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            info_position: "corner".to_string(),
            action_center: true,
            theme: "system".to_string(),
            locale: "system".to_string(),
            respect_shell_state: true,
            foreground_delay_ms: 1500,
            muted_projects: Vec::new(),
            paused_until_ms: 0,
            sound: true,
            idle_teardown_minutes: 0,
            info_ttl_ms: 6000,
            max_visible: 4,
            panel_corner: "bottom-right".to_string(),
            panel_pos: None,
            panel_opacity: 1.0,
            quiet_hours_enabled: false,
            quiet_start: "22:00".to_string(),
            quiet_end: "07:00".to_string(),
            auto_update_check: true,
            font_scale: 1.0,
            feishu_webhook: String::new(),
            wecom_webhook: String::new(),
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
    /// Keep hand-edited or older config values inside the ranges the UI offers.
    fn normalized(mut self) -> Self {
        if !matches!(self.theme.as_str(), "system" | "light" | "dark") {
            self.theme = "system".to_string();
        }
        if !matches!(self.locale.as_str(), "system" | "zh-CN" | "en-US") {
            self.locale = "system".to_string();
        }
        if !matches!(
            self.panel_corner.as_str(),
            "bottom-right"
                | "top-right"
                | "bottom-left"
                | "top-left"
                | "top-center"
                | "bottom-center"
        ) {
            self.panel_corner = "bottom-right".to_string();
        }
        if self.info_position != "center" {
            self.info_position = "corner".to_string();
        }
        self.info_ttl_ms = self.info_ttl_ms.clamp(2000, 30_000);
        self.max_visible = self.max_visible.clamp(1, 6);
        self.panel_opacity = self.panel_opacity.clamp(0.1, 1.0);
        self.font_scale = self.font_scale.clamp(0.8, 1.5);
        // A pasted URL often carries surrounding whitespace. Invalid URLs are
        // kept as-is: the test button and the send log tell the user, rather
        // than silently discarding what they typed.
        self.feishu_webhook = self.feishu_webhook.trim().to_string();
        self.wecom_webhook = self.wecom_webhook.trim().to_string();
        self
    }

    pub fn load() -> Self {
        let path = config_path();
        let Ok(raw) = fs::read_to_string(&path) else {
            return Self::default();
        };
        serde_json::from_str::<Self>(&raw)
            .unwrap_or_default()
            .normalized()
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

    /// True when `now_minutes` (minutes since local midnight) is inside the
    /// configured window. Cross-midnight windows like 22:00–07:00 wrap.
    pub fn in_quiet_hours(&self, now_minutes: Option<u32>) -> bool {
        if !self.quiet_hours_enabled {
            return false;
        }
        let Some(now) = now_minutes else {
            return false;
        };
        let Some(start) = parse_hhmm(&self.quiet_start) else {
            return false;
        };
        let Some(end) = parse_hhmm(&self.quiet_end) else {
            return false;
        };
        if start == end {
            return false;
        }
        if start < end {
            now >= start && now < end
        } else {
            now >= start || now < end
        }
    }
}

fn parse_hhmm(value: &str) -> Option<u32> {
    let (hour, minute) = value.trim().split_once(':')?;
    let hour: u32 = hour.trim().parse().ok()?;
    let minute: u32 = minute.trim().parse().ok()?;
    if hour > 23 || minute > 59 {
        return None;
    }
    Some(hour * 60 + minute)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn defaults_are_sane() {
        let c = Config::default();
        assert_eq!(c.info_position, "corner");
        assert_eq!(c.theme, "system");
        assert_eq!(c.locale, "system");
        assert!(c.respect_shell_state);
        assert_eq!(c.paused_until_ms, 0);
        assert_eq!(c.info_ttl_ms, 6000);
        assert_eq!(c.max_visible, 4);
        assert_eq!(c.panel_corner, "bottom-right");
        assert_eq!(c.panel_pos, None);
        assert_eq!(c.panel_opacity, 1.0);
        assert_eq!(c.font_scale, 1.0);
        assert!(c.auto_update_check);
    }

    #[test]
    fn unknown_and_missing_fields_fall_back() {
        let c: Config = serde_json::from_str(r#"{"info_position":"center"}"#).unwrap();
        assert_eq!(c.info_position, "center");
        assert!(c.respect_shell_state, "missing field keeps default");
        assert_eq!(c.feishu_webhook, "", "webhooks default to disabled");
        assert_eq!(c.wecom_webhook, "");

        let c: Config = serde_json::from_str(r#"{"future_field":true}"#).unwrap();
        assert_eq!(c.info_position, "corner");
    }

    #[test]
    fn webhook_urls_are_trimmed_and_kept() {
        let c = serde_json::from_str::<Config>(
            r#"{"feishu_webhook":"  https://open.feishu.cn/hook/x  ","wecom_webhook":"https://qyapi.weixin.qq.com/hook?key=y"}"#,
        )
        .unwrap()
        .normalized();
        assert_eq!(c.feishu_webhook, "https://open.feishu.cn/hook/x");
        assert_eq!(c.wecom_webhook, "https://qyapi.weixin.qq.com/hook?key=y");
    }

    #[test]
    fn mute_matching_is_case_insensitive() {
        let mut c = Config::default();
        c.muted_projects.push("Yidesk".into());
        assert!(c.is_muted("yidesk"));
        assert!(!c.is_muted("other"));
    }

    #[test]
    fn invalid_enums_fall_back() {
        let c: Config = serde_json::from_str::<Config>(
            r#"{"theme":"neon","locale":"fr","panel_corner":"middle","info_position":"left"}"#,
        )
        .unwrap()
        .normalized();
        assert_eq!(c.theme, "system");
        assert_eq!(c.locale, "system");
        assert_eq!(c.panel_corner, "bottom-right");
        assert_eq!(c.info_position, "corner");
    }

    #[test]
    fn numeric_ranges_are_clamped() {
        let c: Config = serde_json::from_str::<Config>(
            r#"{"info_ttl_ms":10,"max_visible":99,"panel_opacity":0,"font_scale":9}"#,
        )
            .unwrap()
            .normalized();
        assert_eq!(c.info_ttl_ms, 2000);
        assert_eq!(c.max_visible, 6);
        assert_eq!(c.panel_opacity, 0.1);
        assert_eq!(c.font_scale, 1.5);
    }

    #[test]
    fn quiet_hours_cross_midnight() {
        let mut c = Config::default();
        c.quiet_hours_enabled = true;
        c.quiet_start = "22:00".into();
        c.quiet_end = "07:00".into();
        assert!(c.in_quiet_hours(Some(22 * 60)));
        assert!(c.in_quiet_hours(Some(2 * 60)));
        assert!(c.in_quiet_hours(Some(6 * 60 + 59)));
        assert!(!c.in_quiet_hours(Some(7 * 60)));
        assert!(!c.in_quiet_hours(Some(12 * 60)));
    }

    #[test]
    fn quiet_hours_same_day() {
        let mut c = Config::default();
        c.quiet_hours_enabled = true;
        c.quiet_start = "09:00".into();
        c.quiet_end = "17:30".into();
        assert!(c.in_quiet_hours(Some(9 * 60)));
        assert!(c.in_quiet_hours(Some(17 * 60 + 29)));
        assert!(!c.in_quiet_hours(Some(17 * 60 + 30)));
        assert!(!c.in_quiet_hours(Some(8 * 60 + 59)));
    }

    #[test]
    fn invalid_or_disabled_quiet_hours_are_off() {
        let mut c = Config::default();
        c.quiet_start = "25:00".into();
        assert!(!c.in_quiet_hours(Some(0)));

        c.quiet_hours_enabled = true;
        assert!(!c.in_quiet_hours(Some(0)), "invalid start is ignored");
        assert!(!c.in_quiet_hours(None), "unknown local time is ignored");
    }
}
