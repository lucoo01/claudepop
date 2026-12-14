//! Turn a notice into the text a card displays.
//!
//! Order of preference for the body:
//!   1. `Notification.message` (what Claude actually asked for)
//!   2. tool summary for permission events (`Bash: git push --force`)
//!   3. `last_assistant_message` — supplied by Claude Code on Stop/SubagentStop
//!      precisely so hooks need not read the transcript
//!   4. tail of the transcript as a fallback, read incrementally

use std::fs::File;
use std::io::{Read, Seek, SeekFrom};
use std::path::Path;

use crate::i18n::{self, Lang};
use crate::payload::{one_line, Notice};
use crate::rules::{self, Urgency};

/// How much of the transcript tail to consider. Transcripts grow to tens of MB;
/// the last assistant turn is always inside the final few KB.
const TAIL_BYTES: u64 = 8 * 1024;
const BODY_LIMIT: usize = 220;

pub struct Card {
    pub title: String,
    pub body: String,
    pub subtitle: String,
    pub urgency: Urgency,
    pub project: String,
}

fn truncate(s: &str, limit: usize) -> String {
    let s = s.trim();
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

fn title_for(n: &Notice, urgency: Urgency, lang: Lang) -> String {
    let s = i18n::strings(lang);
    match urgency {
        Urgency::Action => match n.notification_type.as_str() {
            "idle_prompt" => s.title_idle.to_string(),
            "agent_needs_input" => s.title_agent.to_string(),
            k if k.starts_with("elicitation") => s.title_elicitation.to_string(),
            "permission_prompt" | "" => s.title_permission.to_string(),
            _ => s.title_action_other.to_string(),
        },
        Urgency::Info => match n.event.as_str() {
            "SubagentStop" => s.title_subtask_done.to_string(),
            _ => s.title_done.to_string(),
        },
    }
}

fn subtitle_for(n: &Notice) -> String {
    let mut parts: Vec<String> = Vec::new();
    if !n.project.is_empty() {
        parts.push(n.project.clone());
    }
    if !n.permission_mode.is_empty() && n.permission_mode != "default" {
        parts.push(n.permission_mode.clone());
    }
    if !n.agent_type.is_empty() {
        parts.push(n.agent_type.clone());
    }
    parts.join(" · ")
}

pub fn render(n: &Notice, lang: Lang) -> Card {
    let urgency = rules::urgency_of(n);

    let body = if !n.message.is_empty() {
        n.message.clone()
    } else if !n.tool_summary.is_empty() && !n.tool_name.is_empty() {
        format!("{}: {}", n.tool_name, n.tool_summary)
    } else if !n.last_assistant_message.is_empty() {
        one_line(&n.last_assistant_message)
    } else if !n.tool_name.is_empty() {
        n.tool_name.clone()
    } else {
        read_transcript_tail(&n.transcript_path).unwrap_or_default()
    };

    Card {
        title: title_for(n, urgency, lang),
        body: truncate(&body, BODY_LIMIT),
        subtitle: subtitle_for(n),
        urgency,
        project: n.project.clone(),
    }
}

/// Read the last assistant text from a Claude Code JSONL transcript.
///
/// Reads only the tail, and drops the first (possibly partial) line when the
/// file is longer than the window.
pub fn read_transcript_tail(path: &str) -> Option<String> {
    if path.is_empty() {
        return None;
    }
    let p = Path::new(path);
    let mut f = File::open(p).ok()?;
    let size = f.metadata().ok()?.len();
    let start = size.saturating_sub(TAIL_BYTES);
    f.seek(SeekFrom::Start(start)).ok()?;

    let mut buf = Vec::with_capacity(TAIL_BYTES as usize);
    f.read_to_end(&mut buf).ok()?;

    let text = String::from_utf8_lossy(&buf);
    let mut lines: Vec<&str> = text.split('\n').filter(|l| !l.trim().is_empty()).collect();
    if size > TAIL_BYTES && !lines.is_empty() {
        lines.remove(0); // first line may start mid-object
    }

    for raw in lines.iter().rev() {
        let Ok(entry) = serde_json::from_str::<serde_json::Value>(raw) else {
            continue;
        };
        if entry.get("type").and_then(|v| v.as_str()) != Some("assistant") {
            continue;
        }
        let content = entry.get("message").and_then(|m| m.get("content"));
        let extracted = match content {
            Some(serde_json::Value::String(s)) => Some(s.clone()),
            Some(serde_json::Value::Array(blocks)) => {
                let joined: String = blocks
                    .iter()
                    .filter(|b| b.get("type").and_then(|t| t.as_str()) == Some("text"))
                    .filter_map(|b| b.get("text").and_then(|t| t.as_str()))
                    .collect();
                Some(joined)
            }
            _ => None,
        };
        if let Some(t) = extracted {
            let collapsed = one_line(&t);
            if !collapsed.is_empty() {
                return Some(collapsed);
            }
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::i18n::Lang;
    use std::io::Write;

    fn notice() -> Notice {
        Notice {
            v: 1,
            kind: "notify".into(),
            id: "id".into(),
            event: "Stop".into(),
            session_id: "s".into(),
            cwd: r"C:\app\demo".into(),
            project: "demo".into(),
            transcript_path: String::new(),
            permission_mode: String::new(),
            agent_type: String::new(),
            message: String::new(),
            notification_type: String::new(),
            last_assistant_message: String::new(),
            tool_name: String::new(),
            tool_summary: String::new(),
        }
    }

    #[test]
    fn notification_message_wins() {
        let mut n = notice();
        n.event = "Notification".into();
        n.notification_type = "permission_prompt".into();
        n.message = "Claude needs permission to run Bash".into();
        n.last_assistant_message = "ignored".into();
        let c = render(&n, Lang::Zh);
        assert_eq!(c.body, "Claude needs permission to run Bash");
        assert_eq!(c.urgency, Urgency::Action);
    }

    #[test]
    fn tool_summary_used_for_permission_without_message() {
        let mut n = notice();
        n.event = "PermissionRequest".into();
        n.tool_name = "Bash".into();
        n.tool_summary = "git push --force".into();
        let c = render(&n, Lang::Zh);
        assert_eq!(c.body, "Bash: git push --force");
    }

    #[test]
    fn last_assistant_message_is_preferred_over_transcript() {
        let mut n = notice();
        n.last_assistant_message = "已修复 3 处空指针，测试通过".into();
        let c = render(&n, Lang::Zh);
        assert_eq!(c.body, "已修复 3 处空指针，测试通过");
    }

    #[test]
    fn long_body_is_truncated() {
        let mut n = notice();
        n.message = "x".repeat(1000);
        let c = render(&n, Lang::Zh);
        assert!(c.body.chars().count() <= BODY_LIMIT + 1);
        assert!(c.body.ends_with('…'));
    }

    #[test]
    fn transcript_tail_finds_last_assistant_text() {
        let dir = std::env::temp_dir().join(format!("claudepop-test-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("t.jsonl");
        let mut f = File::create(&path).unwrap();
        // Pass JSON as an argument so no brace escaping is involved.
        writeln!(f, "{}", r#"{"type":"user","message":{"content":"hi"}}"#).unwrap();
        writeln!(
            f,
            "{}",
            r#"{"type":"assistant","message":{"content":[{"type":"text","text":"先做 A"},{"type":"tool_use","id":"x"}]}}"#
        )
        .unwrap();
        writeln!(
            f,
            "{}",
            r#"{"type":"assistant","message":{"content":[{"type":"text","text":"全部完成\n测试通过"}]}}"#
        )
        .unwrap();
        drop(f);

        let got = read_transcript_tail(path.to_str().unwrap()).unwrap();
        assert_eq!(got, "全部完成 测试通过");

        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn missing_transcript_is_none() {
        let n = notice();
        assert!(read_transcript_tail(&n.transcript_path).is_none());
        assert!(read_transcript_tail(r"C:\nope\nope.jsonl").is_none());
    }

    #[test]
    fn partial_first_line_is_skipped_when_truncated() {
        let dir = std::env::temp_dir().join(format!("claudepop-part-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("t.jsonl");
        let mut f = File::create(&path).unwrap();
        // Pad past TAIL_BYTES so the first line of the window is mid-object.
        for _ in 0..400 {
            writeln!(
                f,
                "{}",
                r#"{"type":"assistant","message":{"content":"filler filler filler"}}"#
            )
            .unwrap();
        }
        writeln!(
            f,
            "{}",
            r#"{"type":"assistant","message":{"content":"最后一次"}}"#
        )
        .unwrap();
        drop(f);

        let got = read_transcript_tail(path.to_str().unwrap()).unwrap();
        assert_eq!(got, "最后一次");
        let _ = std::fs::remove_dir_all(&dir);
    }
}
