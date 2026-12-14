//! Rules that decide whether and how a notice is shown.
//!
//! Deliberately free of window handles, Win32 calls and time sources so every
//! rule is unit-testable. The daemon feeds it facts and calls `timeout_ms`.

use crate::payload::Notice;

/// Corner panel holds at most this many cards; the rest fold into the overflow
/// row. Mirrored in `src/panel.ts` — the frontend owns the actual geometry.
pub const MAX_VISIBLE: usize = 4;
/// Info cards self-dismiss after this long.
pub const INFO_TTL_MS: u64 = 6000;
/// Action cards stay until dismissed, but collapse into the tray after this.
pub const ACTION_TTL_MS: u64 = 30 * 60 * 1000;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Urgency {
    Info,
    Action,
}

impl Urgency {
    pub fn as_str(self) -> &'static str {
        match self {
            Urgency::Info => "info",
            Urgency::Action => "action",
        }
    }
}

/// Facts about the moment the notice arrives. Supplied by the daemon.
#[derive(Debug, Clone, Default)]
pub struct Env {
    /// `SHQueryUserNotificationState` says fullscreen/presentation/busy.
    pub suppressed_by_shell: bool,
    /// Windows focus assist / do not disturb is on.
    pub focus_assist: bool,
    /// The notice's own project window is already foreground.
    pub project_foreground: bool,
    /// Seconds since the last keyboard/mouse input.
    pub idle_secs: u64,
    /// Project the user muted.
    pub muted_project: bool,
    /// Global "pause notifications" until this epoch-millis.
    pub paused_until_ms: u64,
    /// Local time is inside the configured quiet window.
    pub quiet_hours: bool,
    /// Show info cards centred instead of in the corner.
    pub info_center: bool,
    /// Show action cards centred instead of in the corner.
    pub action_center: bool,
    /// How long the project may be foreground before an info card is shown.
    pub foreground_delay_ms: u64,
    /// Now, epoch-millis.
    pub now_ms: u64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Decision {
    /// Show now in the corner panel as an info card.
    ShowCorner,
    /// Show now as a centred action card.
    ShowCenter,
    /// Hold in the pending queue; show when the shell quiets down.
    Defer,
    /// Drop entirely (muted project, duplicate that already expired).
    Drop,
}

/// Notification matcher values we care about. `agent_completed` is deliberately
/// excluded: subagent completion is noise, and Claude Code's matcher has been
/// unreliable for it, so we also filter it in code.
pub fn is_action_notification(kind: &str) -> bool {
    matches!(
        kind,
        "permission_prompt"
            | "idle_prompt"
            | "elicitation_dialog"
            | "elicitation_url_dialog"
            | "agent_needs_input"
    )
}

pub fn urgency_of(n: &Notice) -> Urgency {
    match n.event.as_str() {
        "Notification" => {
            if is_action_notification(&n.notification_type) {
                Urgency::Action
            } else {
                Urgency::Info
            }
        }
        // A permission event surfaced through the tool path is always action.
        "PermissionRequest" => Urgency::Action,
        _ => Urgency::Info,
    }
}

pub fn dedupe_key(n: &Notice) -> String {
    let kind = if n.notification_type.is_empty() {
        n.event.clone()
    } else {
        n.notification_type.clone()
    };
    format!("{}:{}", n.session_id, kind)
}

pub fn decide(n: &Notice, env: &Env) -> Decision {
    if env.muted_project {
        return Decision::Drop;
    }
    if env.now_ms < env.paused_until_ms {
        return Decision::Defer;
    }
    if env.quiet_hours {
        return Decision::Defer;
    }
    // Never interrupt a fullscreen app or an explicit do-not-disturb window.
    if env.suppressed_by_shell || env.focus_assist {
        return Decision::Defer;
    }

    let urgency = urgency_of(n);

    // The user is watching this project and actively typing: an info card adds
    // nothing, and an action card still matters because Claude is blocked.
    if urgency == Urgency::Info
        && env.project_foreground
        && env.idle_secs.saturating_mul(1000) < env.foreground_delay_ms
    {
        return Decision::Drop;
    }

    match urgency {
        Urgency::Action if env.action_center => Decision::ShowCenter,
        Urgency::Action => Decision::ShowCorner,
        Urgency::Info if env.info_center => Decision::ShowCenter,
        Urgency::Info => Decision::ShowCorner,
    }
}

pub fn timeout_ms(urgency: Urgency) -> u64 {
    match urgency {
        Urgency::Info => INFO_TTL_MS,
        Urgency::Action => ACTION_TTL_MS,
    }
}

/// Visible rows plus the collapsed "+N" count.
///
/// Geometry is decided by the frontend, which is the only place that knows how
/// many cards survived eviction and expiry. This helper stays because it
/// documents the folding rule and is covered by tests.
#[allow(dead_code)]
pub fn fold(total: usize) -> (usize, usize) {
    if total <= MAX_VISIBLE {
        (total, 0)
    } else {
        (MAX_VISIBLE, total - MAX_VISIBLE)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn notice(event: &str, nt: &str, session: &str) -> Notice {
        Notice {
            v: 1,
            kind: "notify".into(),
            id: "id".into(),
            event: event.into(),
            session_id: session.into(),
            cwd: r"C:\app\demo".into(),
            project: "demo".into(),
            transcript_path: String::new(),
            permission_mode: String::new(),
            agent_type: String::new(),
            message: String::new(),
            notification_type: nt.into(),
            last_assistant_message: String::new(),
            tool_name: String::new(),
            tool_summary: String::new(),
        }
    }

    fn env() -> Env {
        Env {
            now_ms: 1_000_000,
            action_center: true,
            foreground_delay_ms: 1500,
            ..Default::default()
        }
    }

    #[test]
    fn agent_completed_is_not_action() {
        assert!(!is_action_notification("agent_completed"));
        assert!(is_action_notification("permission_prompt"));
        assert!(is_action_notification("idle_prompt"));
        assert!(is_action_notification("elicitation_dialog"));
    }

    #[test]
    fn stop_is_info_and_permission_is_action() {
        assert_eq!(urgency_of(&notice("Stop", "", "s")), Urgency::Info);
        assert_eq!(
            urgency_of(&notice("Notification", "permission_prompt", "s")),
            Urgency::Action
        );
        assert_eq!(
            urgency_of(&notice("PermissionRequest", "", "s")),
            Urgency::Action
        );
    }

    #[test]
    fn muted_project_always_drops() {
        let e = Env {
            muted_project: true,
            ..env()
        };
        assert_eq!(decide(&notice("Notification", "permission_prompt", "s"), &e), Decision::Drop);
        assert_eq!(decide(&notice("Stop", "", "s"), &e), Decision::Drop);
    }

    #[test]
    fn fullscreen_defers_even_action_cards() {
        let e = Env {
            suppressed_by_shell: true,
            ..env()
        };
        assert_eq!(
            decide(&notice("Notification", "permission_prompt", "s"), &e),
            Decision::Defer
        );
    }

    #[test]
    fn focus_assist_defers() {
        let e = Env {
            focus_assist: true,
            ..env()
        };
        assert_eq!(decide(&notice("Stop", "", "s"), &e), Decision::Defer);
    }

    #[test]
    fn active_typing_in_foreground_project_drops_info_only() {
        let e = Env {
            project_foreground: true,
            idle_secs: 0,
            ..env()
        };
        assert_eq!(decide(&notice("Stop", "", "s"), &e), Decision::Drop);
        // An action card still matters: Claude is blocked waiting.
        assert_eq!(
            decide(&notice("Notification", "permission_prompt", "s"), &e),
            Decision::ShowCenter
        );
    }

    #[test]
    fn idle_long_enough_shows_info() {
        let e = Env {
            project_foreground: true,
            idle_secs: 30,
            ..env()
        };
        assert_eq!(decide(&notice("Stop", "", "s"), &e), Decision::ShowCorner);
    }

    #[test]
    fn quiet_hours_defers_everything() {
        let e = Env {
            quiet_hours: true,
            ..env()
        };
        assert_eq!(decide(&notice("Stop", "", "s"), &e), Decision::Defer);
        assert_eq!(
            decide(&notice("Notification", "permission_prompt", "s"), &e),
            Decision::Defer
        );
    }

    #[test]
    fn position_settings_choose_the_surface() {
        let corner_info = Env {
            info_center: false,
            ..env()
        };
        assert_eq!(
            decide(&notice("Stop", "", "s"), &corner_info),
            Decision::ShowCorner
        );

        let centred_info = Env {
            info_center: true,
            ..env()
        };
        assert_eq!(
            decide(&notice("Stop", "", "s"), &centred_info),
            Decision::ShowCenter
        );

        let panel_actions = Env {
            action_center: false,
            ..env()
        };
        assert_eq!(
            decide(&notice("Notification", "permission_prompt", "s"), &panel_actions),
            Decision::ShowCorner
        );
    }

    #[test]
    fn foreground_delay_is_configurable() {
        let quick = Env {
            project_foreground: true,
            idle_secs: 3,
            foreground_delay_ms: 5_000,
            ..env()
        };
        assert_eq!(decide(&notice("Stop", "", "s"), &quick), Decision::Drop);

        let waited = Env {
            idle_secs: 6,
            ..quick
        };
        assert_eq!(decide(&notice("Stop", "", "s"), &waited), Decision::ShowCorner);
    }

    #[test]
    fn pause_window_defers_everything() {
        let e = Env {
            paused_until_ms: 2_000_000,
            ..env()
        };
        assert_eq!(decide(&notice("Stop", "", "s"), &e), Decision::Defer);
    }

    #[test]
    fn dedupe_key_includes_session_and_kind() {
        let a = dedupe_key(&notice("Notification", "permission_prompt", "s1"));
        let b = dedupe_key(&notice("Notification", "permission_prompt", "s2"));
        let c = dedupe_key(&notice("Stop", "", "s1"));
        assert_ne!(a, b, "different sessions must not dedupe together");
        assert_ne!(a, c, "different kinds must not dedupe together");
        assert_eq!(a, dedupe_key(&notice("Notification", "permission_prompt", "s1")));
    }

    #[test]
    fn fold_counts_overflow() {
        assert_eq!(fold(0), (0, 0));
        assert_eq!(fold(4), (4, 0));
        assert_eq!(fold(5), (4, 1));
        assert_eq!(fold(9), (4, 5));
    }

    #[test]
    fn info_expires_before_action() {
        assert!(timeout_ms(Urgency::Info) < timeout_ms(Urgency::Action));
    }
}
