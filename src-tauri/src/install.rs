//! `claudepop install` / `uninstall` — manage Claude Code hooks in
//! `settings.json`.
//!
//! Rules:
//!   * back up to `settings.json.bak` before writing
//!   * merge into our own events only; never touch other events or other hooks
//!   * remove every hook entry that belongs to a previous notifier
//!     (`claude-notify`, `.local/bin/claude-notify.exe`, the PowerShell variant),
//!     because two notifiers means two popups
//!   * be idempotent: running twice leaves exactly one of each entry

use std::fs;
use std::path::{Path, PathBuf};

use serde_json::{json, Value};

/// Markers that identify a hook entry we own or must remove.
const OURS: &str = "claudepop";
/// Previous notifiers. The Python build ships a `claude-notify.exe`, the
/// PowerShell build lands at `%USERPROFILE%\.claude\hooks\notify.ps1` — whose
/// command line contains no `claude-notify` at all, so the path is matched
/// separately. Leaving either in place means two popups per event.
const LEGACY_MARKERS: [&str; 4] = [
    "claude-notify",
    "claudenotify",
    "claude_notify",
    "hooks/notify.ps1",
];

/// Events we register. Notification is narrowed by matcher so we never receive
/// the noisy `agent_completed` / `auth_*` kinds.
const EVENTS: [&str; 3] = ["Stop", "SubagentStop", "Notification"];

/// Notification matcher: only the kinds worth interrupting a human for.
/// `agent_completed` is excluded here *and* filtered in rules.rs.
const NOTIFICATION_MATCHER: &str = "permission_prompt|idle_prompt|elicitation_dialog|elicitation_url_dialog|agent_needs_input";

/// Resolve the settings file, honouring `CLAUDEPOP_CLAUDE_HOME` when set.
///
/// The override exists for tests and for users who keep their Claude
/// configuration outside the default home. Without it, `dirs::home_dir()` uses
/// `SHGetKnownFolderPath` on Windows and ignores `USERPROFILE`, so a "sandboxed"
/// run would silently write the real file.
pub fn claude_settings_path() -> Option<PathBuf> {
    if let Some(root) = std::env::var_os("CLAUDEPOP_CLAUDE_HOME") {
        let base = PathBuf::from(root);
        // Accept either the Claude home itself or the settings file path.
        if base.extension().map(|e| e == "json").unwrap_or(false) {
            return Some(base);
        }
        return Some(base.join("settings.json"));
    }
    dirs::home_dir().map(|h| h.join(".claude").join("settings.json"))
}

fn is_ours(command: &str) -> bool {
    let lower = command.to_ascii_lowercase();
    lower.contains(OURS)
}

fn is_legacy(command: &str) -> bool {
    // Normalise separators so `...\hooks\notify.ps1` matches too.
    let lower = command.to_ascii_lowercase().replace('\\', "/");
    LEGACY_MARKERS.iter().any(|m| lower.contains(m))
}

/// True for any hook entry we should delete: ours (re-added fresh) or a
/// previous notifier's.
fn should_remove(command: &str) -> bool {
    is_ours(command) || is_legacy(command)
}

/// Build the hook entry for one event.
fn entry_for(event: &str, exe: &str) -> Value {
    let mut hook = json!({
        "type": "command",
        // exec form: `command` is spawned directly with `args`, no shell. This
        // is what keeps the hook at ~20 ms instead of a 200-600 ms PowerShell
        // cold start.
        "command": exe,
        "args": ["hook", "--event", event],
        "timeout": 5
    });
    if event == "Notification" {
        hook["statusMessage"] = json!("Claudepop 通知…");
    }

    let mut group = json!({ "hooks": [hook] });
    if event == "Notification" {
        group["matcher"] = json!(NOTIFICATION_MATCHER);
    }
    group
}

/// Remove our and legacy entries from a hooks object for the given event,
/// returning whether anything was left.
fn prune_event(event_value: &mut Value) -> bool {
    let Some(groups) = event_value.as_array_mut() else {
        return false;
    };
    for group in groups.iter_mut() {
        let Some(hooks) = group.get_mut("hooks").and_then(|h| h.as_array_mut()) else {
            continue;
        };
        hooks.retain(|h| {
            let cmd = h.get("command").and_then(|c| c.as_str()).unwrap_or("");
            !should_remove(cmd)
        });
    }
    // Drop groups whose hook list became empty.
    groups.retain(|g| {
        g.get("hooks")
            .and_then(|h| h.as_array())
            .map(|a| !a.is_empty())
            .unwrap_or(false)
    });
    !groups.is_empty()
}

/// Merge our hooks into a settings document. Pure function: returns the
/// document and a summary of what changed, so it is trivially unit-testable.
pub fn apply(settings: &mut Value, exe: &str) -> ChangeSummary {
    let mut summary = ChangeSummary::default();

    if !settings.is_object() {
        *settings = json!({});
    }
    let root = settings.as_object_mut().unwrap();
    if !root.contains_key("hooks") || !root["hooks"].is_object() {
        root.insert("hooks".to_string(), json!({}));
    }
    let hooks = root["hooks"].as_object_mut().unwrap();

    for event in EVENTS {
        // Count removals for the report.
        if let Some(existing) = hooks.get_mut(event) {
            let before = count_commands(existing);
            prune_event(existing);
            let after = count_commands(existing);
            summary.removed_legacy += before.saturating_sub(after);

            // Keep the event if anything survived; otherwise we will overwrite.
            if hooks.get(event).map(|v| v.as_array().map(|a| a.is_empty()).unwrap_or(true)).unwrap_or(false) {
                hooks.remove(event);
            }
        }
    }

    for event in EVENTS {
        let entry = entry_for(event, exe);
        match hooks.get_mut(event).and_then(|v| v.as_array_mut()) {
            Some(groups) => groups.push(entry),
            None => {
                hooks.insert(event.to_string(), json!([entry]));
            }
        }
        summary.installed += 1;
    }

    summary
}

fn count_commands(v: &Value) -> usize {
    v.as_array()
        .map(|groups| {
            groups
                .iter()
                .filter_map(|g| g.get("hooks").and_then(|h| h.as_array()))
                .map(|a| a.len())
                .sum()
        })
        .unwrap_or(0)
}

/// Remove every hook we or a legacy notifier installed.
pub fn uninstall(settings: &mut Value) -> ChangeSummary {
    let mut summary = ChangeSummary::default();
    let Some(root) = settings.as_object_mut() else {
        return summary;
    };
    let Some(hooks) = root.get_mut("hooks").and_then(|h| h.as_object_mut()) else {
        return summary;
    };

    let events: Vec<String> = hooks.keys().cloned().collect();
    for event in events {
        let Some(value) = hooks.get_mut(&event) else {
            continue;
        };
        let before = count_commands(value);
        let kept = prune_event(value);
        let after = count_commands(value);
        summary.removed_legacy += before.saturating_sub(after);
        if !kept {
            hooks.remove(&event);
        }
    }
    summary
}

#[derive(Debug, Default, PartialEq, Eq)]
pub struct ChangeSummary {
    pub installed: usize,
    pub removed_legacy: usize,
}

fn read_settings(path: &Path) -> std::io::Result<Value> {
    match fs::read_to_string(path) {
        Ok(raw) if !raw.trim().is_empty() => serde_json::from_str(&raw).map_err(|e| {
            std::io::Error::new(
                std::io::ErrorKind::InvalidData,
                format!("settings.json is not valid JSON: {e}"),
            )
        }),
        Ok(_) => Ok(json!({})),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(json!({})),
        Err(e) => Err(e),
    }
}

fn write_settings(path: &Path, value: &Value) -> std::io::Result<()> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    // Back up before touching it, and only once per run of the tool so a second
    // run does not overwrite the original backup with our own output.
    let backup = path.with_extension("json.bak");
    if path.exists() && !backup.exists() {
        fs::copy(path, &backup)?;
    }
    let raw = serde_json::to_string_pretty(value)
        .map_err(|e| std::io::Error::new(std::io::ErrorKind::InvalidData, e))?;
    let tmp = path.with_extension("json.tmp");
    fs::write(&tmp, raw)?;
    fs::rename(tmp, path)
}

pub fn run_install() -> anyhow::Result<String> {
    let exe = std::env::current_exe()?;
    let exe_str = exe.to_string_lossy().to_string();
    let path = claude_settings_path()
        .ok_or_else(|| anyhow::anyhow!("cannot locate home directory"))?;

    let mut settings = read_settings(&path)?;
    let summary = apply(&mut settings, &exe_str);
    write_settings(&path, &settings)?;

    Ok(format!(
        "已写入 {} 条 hook（Stop / SubagentStop / Notification），清理旧通知条目 {} 条。\n配置：{}\n可执行文件：{}",
        summary.installed,
        summary.removed_legacy,
        path.display(),
        exe_str
    ))
}

pub fn run_uninstall() -> anyhow::Result<String> {
    let path = claude_settings_path()
        .ok_or_else(|| anyhow::anyhow!("cannot locate home directory"))?;
    let mut settings = read_settings(&path)?;
    let summary = uninstall(&mut settings);
    write_settings(&path, &settings)?;
    Ok(format!(
        "已移除 {} 条通知相关 hook（含旧的 claude-notify 条目）。\n配置：{}",
        summary.removed_legacy,
        path.display()
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXE: &str = r"C:\app\claudepop\claudepop.exe";

    /// Every command string registered for an event, in document order.
    fn commands_for(settings: &Value, event: &str) -> Vec<String> {
        settings["hooks"][event]
            .as_array()
            .map(|groups| {
                groups
                    .iter()
                    .filter_map(|g| g["hooks"].as_array())
                    .flatten()
                    .filter_map(|h| h["command"].as_str())
                    .map(str::to_string)
                    .collect()
            })
            .unwrap_or_default()
    }

    #[test]
    fn install_adds_three_events_and_is_idempotent() {
        let mut s = json!({});
        let first = apply(&mut s, EXE);
        assert_eq!(first.installed, 3);
        assert_eq!(first.removed_legacy, 0);

        let second = apply(&mut s, EXE);
        assert_eq!(second.installed, 3);
        // The entries we added were removed and re-added, not duplicated.
        for event in EVENTS {
            let groups = s["hooks"][event].as_array().unwrap();
            assert_eq!(groups.len(), 1, "{event} must have exactly one group");
            let hooks = groups[0]["hooks"].as_array().unwrap();
            assert_eq!(hooks.len(), 1, "{event} must have exactly one hook");
        }
    }

    #[test]
    fn install_uses_exec_form_not_shell() {
        let mut s = json!({});
        apply(&mut s, EXE);
        let hook = &s["hooks"]["Stop"][0]["hooks"][0];
        assert_eq!(hook["command"], EXE);
        assert_eq!(hook["args"][0], "hook");
        assert_eq!(hook["args"][2], "Stop");
        assert!(hook["timeout"].is_number());
    }

    #[test]
    fn notification_gets_a_matcher_excluding_agent_completed() {
        let mut s = json!({});
        apply(&mut s, EXE);
        let matcher = s["hooks"]["Notification"][0]["matcher"]
            .as_str()
            .unwrap();
        assert!(matcher.contains("permission_prompt"));
        assert!(!matcher.contains("agent_completed"));
    }

    #[test]
    fn legacy_notifier_entries_are_removed() {
        let mut s = json!({
            "hooks": {
                "Stop": [{"hooks": [
                    {"type":"command","command":"C:/Users/example/.local/bin/claude-notify.exe hook --event-type Stop"}
                ]}],
                "Notification": [{"hooks": [
                    {"type":"command","command":"powershell -File C:\\Users\\example\\.claude\\hooks\\notify.ps1"}
                ]}]
            }
        });
        let summary = apply(&mut s, EXE);
        assert_eq!(summary.removed_legacy, 2);

        let stop_cmds = commands_for(&s, "Stop");
        assert_eq!(stop_cmds, vec![EXE.to_string()]);
        let notif_cmds = commands_for(&s, "Notification");
        assert_eq!(notif_cmds, vec![EXE.to_string()]);
    }

    #[test]
    fn unrelated_hooks_are_preserved() {
        let mut s = json!({
            "hooks": {
                "SessionStart": [{"hooks": [
                    {"type":"command","command":"node \"C:/Users/example/claude-provider-switcher/provider-context.mjs\""}
                ]}],
                "Stop": [{"hooks": [
                    {"type":"command","command":"C:/tools/feishu-push.exe"}
                ]}]
            },
            "model": "sonnet"
        });
        apply(&mut s, EXE);

        // SessionStart untouched entirely.
        assert_eq!(
            s["hooks"]["SessionStart"][0]["hooks"].as_array().unwrap().len(),
            1
        );
        // Unrelated Stop hook survives alongside ours.
        let stop = commands_for(&s, "Stop");
        assert!(stop.contains(&"C:/tools/feishu-push.exe".to_string()));
        assert!(stop.contains(&EXE.to_string()));
        // Other top-level keys untouched.
        assert_eq!(s["model"], "sonnet");
    }

    #[test]
    fn uninstall_removes_only_ours_and_legacy() {
        let mut s = json!({
            "hooks": {
                "SessionStart": [{"hooks": [
                    {"type":"command","command":"node provider-context.mjs"}
                ]}],
                "Stop": [{"hooks": [
                    {"type":"command","command":"C:/tools/feishu-push.exe"}
                ]}]
            }
        });
        apply(&mut s, EXE);
        let summary = uninstall(&mut s);

        assert!(summary.removed_legacy >= 3);
        // Our events disappear because nothing of ours is left.
        assert!(s["hooks"].get("SubagentStop").is_none());
        // Foreign hooks survive.
        assert_eq!(s["hooks"]["Stop"][0]["hooks"].as_array().unwrap().len(), 1);
        assert!(s["hooks"].get("SessionStart").is_some());
    }

    #[test]
    fn corrupt_settings_file_is_reported_not_clobbered() {
        let dir = std::env::temp_dir().join(format!("cp-install-{}", std::process::id()));
        fs::create_dir_all(&dir).unwrap();
        let path = dir.join("settings.json");
        fs::write(&path, "{ not json").unwrap();

        let err = read_settings(&path).unwrap_err();
        assert_eq!(err.kind(), std::io::ErrorKind::InvalidData);
        // The original bytes are still there: we never wrote.
        assert_eq!(fs::read_to_string(&path).unwrap(), "{ not json");

        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn missing_file_is_treated_as_empty() {
        let dir = std::env::temp_dir().join(format!("cp-missing-{}", std::process::id()));
        fs::create_dir_all(&dir).unwrap();
        let path = dir.join("settings.json");
        let v = read_settings(&path).unwrap();
        assert!(v.is_object());
        let _ = fs::remove_dir_all(&dir);
    }
}
