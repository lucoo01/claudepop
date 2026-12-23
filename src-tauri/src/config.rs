//! Persistent settings.
//!
//! Everything is advisory: a missing or corrupt file falls back to defaults
//! rather than failing to start, because a notification daemon that will not
//! run is worse than one with default behaviour.

use std::fs;
use std::path::PathBuf;

use serde::{Deserialize, Serialize};

/// Per-project overrides, matched by project name (case-insensitive).
/// Unset fields inherit the global config.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct ProjectRule {
    /// Project name as shown on the card (the working directory's leaf).
    pub project: String,
    pub mute: bool,
    /// Overrides `Config::info_ttl_ms` for this project.
    pub info_ttl_ms: Option<u64>,
    /// Overrides `Config::sound` for this project.
    pub sound: Option<bool>,
    /// `default` | `off` | `feishu` | `wecom` | `custom`
    pub webhook_route: String,
    /// Target URL when `webhook_route` is `custom`.
    pub webhook_url: String,
    /// `feishu` | `wecom` when `webhook_route` is `custom`.
    pub webhook_kind: String,
}

impl ProjectRule {
    /// Trim and clamp one rule; `None` when it cannot match anything.
    fn normalized(mut self) -> Option<Self> {
        self.project = self.project.trim().to_string();
        if self.project.is_empty() {
            return None;
        }
        self.info_ttl_ms = self.info_ttl_ms.map(|ms| ms.clamp(2000, 30_000));
        if !matches!(
            self.webhook_route.as_str(),
            "default" | "off" | "feishu" | "wecom" | "custom"
        ) {
            self.webhook_route = "default".to_string();
        }
        if !matches!(self.webhook_kind.as_str(), "feishu" | "wecom") {
            self.webhook_kind = "feishu".to_string();
        }
        self.webhook_url = self.webhook_url.trim().to_string();
        Some(self)
    }

    /// Fold a duplicate rule into `self`: booleans OR, unset fields fill in.
    fn merge(&mut self, from: ProjectRule) {
        self.mute |= from.mute;
        if self.info_ttl_ms.is_none() {
            self.info_ttl_ms = from.info_ttl_ms;
        }
        if self.sound.is_none() {
            self.sound = from.sound;
        }
        if self.webhook_route == "default" && from.webhook_route != "default" {
            self.webhook_route = from.webhook_route;
            self.webhook_url = from.webhook_url;
            self.webhook_kind = from.webhook_kind;
        }
    }
}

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
    /// Per-project overrides, matched by project name.
    pub project_rules: Vec<ProjectRule>,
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
            project_rules: Vec::new(),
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

        // Fold the legacy mute list into project rules and clear it: the
        // settings UI edits one list. `is_muted` still honours the old field
        // in case a config is used without passing through here.
        for name in std::mem::take(&mut self.muted_projects) {
            let name = name.trim();
            if name.is_empty() {
                continue;
            }
            match self
                .project_rules
                .iter_mut()
                .find(|r| r.project.eq_ignore_ascii_case(name))
            {
                Some(rule) => rule.mute = true,
                None => self.project_rules.push(ProjectRule {
                    project: name.to_string(),
                    mute: true,
                    ..Default::default()
                }),
            }
        }
        let mut rules: Vec<ProjectRule> = Vec::new();
        for rule in self.project_rules.drain(..).filter_map(ProjectRule::normalized) {
            match rules
                .iter_mut()
                .find(|r| r.project.eq_ignore_ascii_case(&rule.project))
            {
                Some(existing) => existing.merge(rule),
                None => rules.push(rule),
            }
        }
        self.project_rules = rules;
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
            || self
                .project_rule(project)
                .is_some_and(|rule| rule.mute)
    }

    /// The first rule matching `project`, case-insensitively.
    pub fn project_rule(&self, project: &str) -> Option<&ProjectRule> {
        self.project_rules
            .iter()
            .find(|r| r.project.eq_ignore_ascii_case(project.trim()))
    }

    /// Config with this project's overrides applied. Only per-notice values are
    /// merged; window layout, theme and locale stay global.
    pub fn for_project(&self, project: &str) -> Config {
        let Some(rule) = self.project_rule(project) else {
            return self.clone();
        };
        let mut merged = self.clone();
        if let Some(ttl) = rule.info_ttl_ms {
            merged.info_ttl_ms = ttl;
        }
        if let Some(sound) = rule.sound {
            merged.sound = sound;
        }
        merged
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
    fn legacy_mutes_migrate_into_project_rules() {
        let c = serde_json::from_str::<Config>(r#"{"muted_projects":["Yidesk"]}"#)
            .unwrap()
            .normalized();
        assert!(c.muted_projects.is_empty(), "legacy list is folded in");
        let rule = c.project_rule("yidesk").expect("migrated rule");
        assert!(rule.mute);
        assert!(c.is_muted("YIDESK"));
        assert!(!c.is_muted("other"));
    }

    #[test]
    fn project_rules_override_ttl_and_sound() {
        let c = serde_json::from_str::<Config>(
            r#"{"project_rules":[{"project":"jkx","info_ttl_ms":12000,"sound":false}]}"#,
        )
        .unwrap()
        .normalized();
        let merged = c.for_project("JKX");
        assert_eq!(merged.info_ttl_ms, 12000);
        assert!(!merged.sound);
        // Other projects keep the global values.
        let other = c.for_project("other");
        assert_eq!(other.info_ttl_ms, c.info_ttl_ms);
        assert!(other.sound);
    }

    #[test]
    fn project_rules_are_deduped_merged_and_clamped() {
        let c = serde_json::from_str::<Config>(
            r#"{"project_rules":[
                {"project":" a ","info_ttl_ms":1},
                {"project":"A","mute":true},
                {"project":"","mute":true},
                {"project":"b","webhook_route":"bogus","webhook_kind":"x"}
            ]}"#,
        )
        .unwrap()
        .normalized();
        assert_eq!(c.project_rules.len(), 2);
        let a = c.project_rule("a").unwrap();
        assert_eq!(a.project, "a");
        assert_eq!(a.info_ttl_ms, Some(2000), "clamped to the UI range");
        assert!(a.mute, "duplicate rules are merged");
        let b = c.project_rule("b").unwrap();
        assert_eq!(b.webhook_route, "default");
        assert_eq!(b.webhook_kind, "feishu");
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
