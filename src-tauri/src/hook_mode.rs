//! `claudepop hook` — the hot path.
//!
//! Contract with Claude Code:
//!   * read the JSON payload from stdin
//!   * hand it to the daemon, or spool it if the daemon is down
//!   * **always exit 0** and print nothing on stdout
//!
//! Everything that could be slow (transcript reads, rendering, window creation)
//! happens in the daemon. This function touches no files unless delivery fails.

use std::io::Read;
use std::time::Duration;

use crate::payload::{build_notice, resolve_event, HookInput};
use crate::{pipe, spool};

/// Hard ceiling on stdin. A hook payload is a few KB; this only guards against
/// an unbounded read if something upstream misbehaves.
const MAX_STDIN: u64 = 1024 * 1024;
/// Delivery budget. A wedged daemon must not slow Claude's turn down.
const SEND_TIMEOUT: Duration = Duration::from_millis(150);

/// Read stdin as UTF-8, capped at `MAX_STDIN`.
pub fn read_stdin() -> String {
    let mut buf = Vec::new();
    // Non-UTF-8 cannot happen (Claude Code writes UTF-8) but must not panic.
    let _ = std::io::stdin().take(MAX_STDIN).read_to_end(&mut buf);
    String::from_utf8_lossy(&buf).into_owned()
}

/// Parse and deliver one hook event. Returns the notice that was handled, if
/// any, for the `--print` debug mode.
pub fn handle(event_arg: Option<&str>, raw: &str) -> Option<(bool, String)> {
    let input: HookInput = serde_json::from_str(raw).ok()?;
    let event = resolve_event(event_arg, &input)?;

    // Drop events we do not notify on before doing any work at all.
    if !is_notifying_event(&event) {
        return None;
    }

    let id = uuid_like();
    let notice = build_notice(&event, input, id.clone());

    match pipe::send(&notice, SEND_TIMEOUT) {
        Ok(()) => Some((true, id)),
        Err(_) => {
            // Spool, then try to start the daemon so this notice still lands.
            let _ = spool::stash(&notice);
            launch_daemon();
            Some((false, id))
        }
    }
}

fn is_notifying_event(event: &str) -> bool {
    matches!(
        event,
        "Stop" | "SubagentStop" | "Notification" | "PermissionRequest"
    )
}

/// Start the daemon detached, without inheriting this process's console.
fn launch_daemon() {
    let Ok(exe) = std::env::current_exe() else {
        return;
    };
    let mut cmd = std::process::Command::new(exe);
    cmd.arg("daemon");

    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        // DETACHED_PROCESS (0x8) | CREATE_NEW_PROCESS_GROUP (0x200): the daemon
        // outlives this hook and never shares its console.
        const DETACHED_PROCESS: u32 = 0x0000_0008;
        const CREATE_NEW_PROCESS_GROUP: u32 = 0x0000_0200;
        cmd.creation_flags(DETACHED_PROCESS | CREATE_NEW_PROCESS_GROUP);
    }
    #[cfg(not(windows))]
    {
        use std::os::unix::process::CommandExt;
        use std::process::Stdio;
        // Own process group and session: the daemon must not die when Claude
        // Code tears down the hook's process group.
        cmd.process_group(0);
        cmd.stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null());
    }

    // Spawn and forget: waiting here would defeat the point of detaching.
    let _ = cmd.spawn();
}

/// A UUIDv4-shaped id without pulling in a uuid crate. Uniqueness only needs to
/// hold among the handful of notices in flight, but this is the full 122-bit
/// space anyway.
fn uuid_like() -> String {
    use std::time::{SystemTime, UNIX_EPOCH};
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    let pid = std::process::id() as u128;
    let mixed = nanos
        ^ (pid << 64)
        ^ ((&nanos as *const u128 as usize) as u128).rotate_left(37);
    format!(
        "{:08x}-{:04x}-4{:03x}-{:04x}-{:012x}",
        (mixed >> 96) as u32,
        (mixed >> 80) as u16,
        (mixed >> 68) as u16 & 0x0fff,
        (mixed >> 52) as u16 & 0x3fff | 0x8000,
        mixed as u64 & 0xffff_ffff_ffff
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn uuid_like_has_uuid_shape() {
        let id = uuid_like();
        let parts: Vec<&str> = id.split('-').collect();
        assert_eq!(parts.len(), 5);
        assert_eq!([8, 4, 4, 4, 12], [
            parts[0].len(),
            parts[1].len(),
            parts[2].len(),
            parts[3].len(),
            parts[4].len()
        ]);
        assert!(parts[2].starts_with('4'), "version nibble");
        assert!(
            parts[3].starts_with(['8', '9', 'a', 'b']),
            "variant nibble"
        );
    }

    #[test]
    fn only_notifying_events_pass() {
        assert!(is_notifying_event("Stop"));
        assert!(is_notifying_event("Notification"));
        assert!(!is_notifying_event("PreToolUse"));
        assert!(!is_notifying_event("SessionStart"));
    }

    #[test]
    fn garbage_input_returns_none_without_panicking() {
        assert!(handle(None, "").is_none());
        assert!(handle(None, "not json").is_none());
        assert!(handle(None, "{}{}").is_none());
        assert!(handle(None, r#"{"session_id":123}"#).is_none());
    }

    #[test]
    fn non_notifying_event_is_dropped_early() {
        let raw = r#"{"hook_event_name":"PreToolUse","tool_name":"Bash"}"#;
        assert!(handle(Some("PreToolUse"), raw).is_none());
    }
}
