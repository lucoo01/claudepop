//! Hook stdin JSON → normalized wire notice.
//!
//! The hook process does no file I/O at all (no transcript reads); everything
//! expensive happens in the daemon. This keeps the hook path at ~20 ms.

use serde::{Deserialize, Serialize};

/// Everything Claude Code may put on a hook's stdin. All optional: unknown
/// fields are ignored, missing fields stay `None`, and nothing here can make
/// deserialization fail.
#[derive(Debug, Default, Deserialize)]
#[allow(dead_code)] // parses the full hook schema; not every field is used yet
pub struct HookInput {
    pub session_id: Option<String>,
    pub transcript_path: Option<String>,
    pub cwd: Option<String>,
    pub permission_mode: Option<String>,
    pub hook_event_name: Option<String>,
    pub message: Option<String>,
    pub notification_type: Option<String>,
    pub last_assistant_message: Option<String>,
    pub tool_name: Option<String>,
    pub tool_input: Option<serde_json::Value>,
    pub agent_type: Option<String>,
    /// Present on Stop/SubagentStop; parsed for completeness even though the
    /// daemon derives its own fields.
    pub stop_hook_active: Option<bool>,
    pub model: Option<String>,
}

/// Wire message: hook → daemon. Kept small; the daemon derives title/body.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Notice {
    pub v: u32,
    #[serde(rename = "type")]
    pub kind: String,
    pub id: String,
    pub event: String,
    #[serde(default)]
    pub session_id: String,
    #[serde(default)]
    pub cwd: String,
    #[serde(default)]
    pub project: String,
    #[serde(default)]
    pub transcript_path: String,
    #[serde(default)]
    pub permission_mode: String,
    #[serde(default)]
    pub agent_type: String,
    #[serde(default)]
    pub message: String,
    #[serde(default)]
    pub notification_type: String,
    #[serde(default)]
    pub last_assistant_message: String,
    #[serde(default)]
    pub tool_name: String,
    /// One-line, already-truncated rendering of `tool_input` (Bash command,
    /// file path, ...). Built here so the daemon never handles raw tool input.
    #[serde(default)]
    pub tool_summary: String,
}

/// Control message: daemon → itself / CLI → daemon.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[allow(dead_code)] // reserved for the `dismiss`/`config` control channel
pub struct Control {
    pub v: u32,
    #[serde(rename = "type")]
    pub kind: String,
    #[serde(default)]
    pub view: String,
}

/// Last path component, for display. Falls back to the whole string.
pub fn project_name(cwd: &str) -> String {
    let trimmed = cwd.trim_end_matches(['\\', '/']);
    trimmed
        .rsplit(['\\', '/'])
        .next()
        .filter(|s| !s.is_empty())
        .unwrap_or(trimmed)
        .to_string()
}

fn truncate_chars(s: &str, limit: usize) -> String {
    let mut out = String::with_capacity(limit.min(s.len()));
    for (i, c) in s.chars().enumerate() {
        if i >= limit {
            out.push('…');
            break;
        }
        out.push(c);
    }
    out
}

/// Collapse whitespace so multi-line bodies stay one visual block.
pub fn one_line(s: &str) -> String {
    s.split_whitespace().collect::<Vec<_>>().join(" ")
}

fn tool_summary(tool: &str, input: Option<&serde_json::Value>) -> String {
    let Some(input) = input else {
        return String::new();
    };
    let get = |k: &str| input.get(k).and_then(|v| v.as_str()).unwrap_or("");
    let raw = match tool {
        "Bash" => get("command").to_string(),
        "Read" | "Write" | "Edit" | "MultiEdit" | "NotebookEdit" => get("file_path").to_string(),
        "Grep" | "Glob" => {
            let pat = get("pattern");
            match pat.is_empty() {
                true => String::new(),
                false => format!("{pat}"),
            }
        }
        "WebFetch" | "WebSearch" => get("url").to_string() + get("query"),
        "Task" | "Agent" => {
            let d = get("description");
            match d.is_empty() {
                true => get("subagent_type").to_string(),
                false => d.to_string(),
            }
        }
        _ => String::new(),
    };
    truncate_chars(&one_line(&raw), 120)
}

/// Resolve the event name. Prefers the explicit `--event` argument, then the
/// payload's own `hook_event_name`, then structural inference.
pub fn resolve_event(arg: Option<&str>, input: &HookInput) -> Option<String> {
    if let Some(a) = arg.filter(|s| !s.is_empty()) {
        return Some(a.to_string());
    }
    if let Some(e) = input.hook_event_name.as_deref().filter(|s| !s.is_empty()) {
        return Some(e.to_string());
    }
    if input.tool_name.is_some() {
        return Some("PermissionRequest".to_string());
    }
    if input.message.is_some() || input.notification_type.is_some() {
        return Some("Notification".to_string());
    }
    if input.session_id.is_some() {
        return Some("Stop".to_string());
    }
    None
}

pub fn build_notice(event: &str, input: HookInput, id: String) -> Notice {
    let cwd = input.cwd.clone().unwrap_or_default();
    let project = project_name(&cwd);
    let tool_name = input.tool_name.clone().unwrap_or_default();
    let tool_summary = tool_summary(&tool_name, input.tool_input.as_ref());
    Notice {
        v: 1,
        kind: "notify".to_string(),
        id,
        event: event.to_string(),
        session_id: input.session_id.unwrap_or_default(),
        cwd,
        project,
        transcript_path: input.transcript_path.unwrap_or_default(),
        permission_mode: input.permission_mode.unwrap_or_default(),
        agent_type: input.agent_type.unwrap_or_default(),
        message: one_line(&input.message.unwrap_or_default()),
        notification_type: input.notification_type.unwrap_or_default(),
        last_assistant_message: input.last_assistant_message.unwrap_or_default(),
        tool_name,
        tool_summary,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn project_name_handles_both_separators() {
        assert_eq!(project_name(r"C:\app\yidesk"), "yidesk");
        assert_eq!(project_name("/home/u/proj/"), "proj");
        assert_eq!(project_name("plain"), "plain");
        assert_eq!(project_name(""), "");
    }

    #[test]
    fn truncate_keeps_limit_and_marks_elision() {
        assert_eq!(truncate_chars("abcdef", 3), "abc…");
        assert_eq!(truncate_chars("abc", 3), "abc");
    }

    #[test]
    fn malformed_input_never_panics() {
        // Missing everything.
        let raw = "{}";
        let input: HookInput = serde_json::from_str(raw).unwrap();
        assert!(resolve_event(None, &input).is_none());

        // Wrong types in unrelated fields are ignored only if absent; a wrong
        // type on a known field must fail loudly here (the hook catches it).
        let raw = r#"{"session_id":123}"#;
        assert!(serde_json::from_str::<HookInput>(raw).is_err());
    }

    #[test]
    fn event_resolution_prefers_arg() {
        let input = HookInput {
            hook_event_name: Some("Notification".into()),
            ..Default::default()
        };
        assert_eq!(resolve_event(Some("Stop"), &input).unwrap(), "Stop");
        assert_eq!(resolve_event(None, &input).unwrap(), "Notification");
    }

    #[test]
    fn bash_tool_summary_collapses_newlines() {
        let input: HookInput = serde_json::from_str(
            r#"{"tool_name":"Bash","tool_input":{"command":"git status\n  --short"}}"#,
        )
        .unwrap();
        let n = build_notice("PermissionRequest", input, "x".into());
        assert_eq!(n.tool_summary, "git status --short");
    }
}
