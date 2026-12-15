//! Turn a notice into the text a card displays.
//!
//! Title preference: Claude's generated conversation title (`ai-title`), then
//! the last user prompt (`last-prompt`), then the last user message in the
//! transcript, then the event status ("reply finished", "permission needed").
//!
//! Body preference:
//!   1. `Notification.message` (what Claude actually asked for)
//!   2. tool summary for permission events (`Bash: git push --force`)
//!   3. `last_assistant_message` — supplied by Claude Code on Stop/SubagentStop
//!   4. tail of the transcript as a fallback, read incrementally
//!
//! The body is kept as Markdown (newlines intact) and rendered by the frontend.

use std::fs::File;
use std::io::{Read, Seek, SeekFrom};
use std::path::Path;

use serde_json::Value;

use crate::i18n::{self, Lang};
use crate::payload::{one_line, Notice};
use crate::rules::{self, Urgency};

/// How much of the transcript tail to consider. Claude appends `ai-title` and
/// `last-prompt` near the end; 64 KiB covers a long final answer plus them.
const TAIL_BYTES: u64 = 64 * 1024;
/// The body is sent in full (the frontend collapses it); this only guards
/// against pathological payloads.
const BODY_LIMIT: usize = 16_000;
/// The conversation title is a single line.
const TITLE_LIMIT: usize = 80;

pub struct Card {
    pub title: String,
    pub body: String,
    pub subtitle: String,
    pub urgency: Urgency,
    pub project: String,
}

#[derive(Default)]
struct TranscriptInfo {
    ai_title: Option<String>,
    last_prompt: Option<String>,
    last_user: Option<String>,
    last_assistant: Option<String>,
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

fn subtitle_for(n: &Notice, status: &str) -> String {
    // The project name is shown as its own badge in the UI, so leave it out
    // here and keep the status / mode / agent metadata.
    let mut parts: Vec<String> = vec![status.to_string()];
    if !n.permission_mode.is_empty() && n.permission_mode != "default" {
        parts.push(n.permission_mode.clone());
    }
    if !n.agent_type.is_empty() {
        parts.push(n.agent_type.clone());
    }
    parts.join(" · ")
}

/// Extract text blocks from a transcript message. Tool results and tool_use
/// blocks have no `text`, so they are skipped naturally.
fn message_text(message: &Value) -> Option<String> {
    let content = message.get("content")?;
    let text = match content {
        Value::String(s) => s.clone(),
        Value::Array(blocks) => blocks
            .iter()
            .filter(|b| b.get("type").and_then(|t| t.as_str()) == Some("text"))
            .filter_map(|b| b.get("text").and_then(|t| t.as_str()))
            .collect::<Vec<_>>()
            .join("\n"),
        _ => return None,
    };
    if text.trim().is_empty() {
        None
    } else {
        Some(text)
    }
}

pub fn render(n: &Notice, lang: Lang) -> Card {
    let urgency = rules::urgency_of(n);
    let info = read_transcript(&n.transcript_path).unwrap_or_default();
    let status = title_for(n, urgency, lang);

    let pick = |text: Option<&str>| {
        text.map(one_line)
            .filter(|value| !value.trim().is_empty())
    };
    let conversation = pick(info.ai_title.as_deref())
        .or_else(|| pick(info.last_prompt.as_deref()))
        .or_else(|| pick(info.last_user.as_deref()))
        .map(|value| truncate(&value, TITLE_LIMIT))
        .unwrap_or_else(|| status.clone());

    let body = if !n.message.is_empty() {
        n.message.clone()
    } else if !n.tool_summary.is_empty() && !n.tool_name.is_empty() {
        format!("{}: {}", n.tool_name, n.tool_summary)
    } else if !n.last_assistant_message.is_empty() {
        n.last_assistant_message.clone()
    } else if let Some(assistant) = info.last_assistant.as_deref() {
        assistant.to_string()
    } else if !n.tool_name.is_empty() {
        n.tool_name.clone()
    } else {
        String::new()
    };

    Card {
        title: conversation,
        body: truncate(&body, BODY_LIMIT),
        subtitle: subtitle_for(n, &status),
        urgency,
        project: n.project.clone(),
    }
}

/// Read the latest conversation metadata and messages from a Claude Code
/// JSONL transcript. Reads only the tail, and drops the first (possibly
/// partial) line when the file is longer than the window.
fn read_transcript(path: &str) -> Option<TranscriptInfo> {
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

    let mut info = TranscriptInfo::default();
    for raw in lines.iter().rev() {
        let Ok(entry) = serde_json::from_str::<Value>(raw) else {
            continue;
        };
        match entry.get("type").and_then(|v| v.as_str()).unwrap_or("") {
            "ai-title" if info.ai_title.is_none() => {
                info.ai_title = entry
                    .get("aiTitle")
                    .and_then(|v| v.as_str())
                    .map(str::to_string);
            }
            "last-prompt" if info.last_prompt.is_none() => {
                info.last_prompt = entry
                    .get("lastPrompt")
                    .and_then(|v| v.as_str())
                    .map(str::to_string);
            }
            "assistant" if info.last_assistant.is_none() => {
                info.last_assistant = entry.get("message").and_then(message_text);
            }
            "user" if info.last_user.is_none() => {
                info.last_user = entry.get("message").and_then(message_text);
            }
            _ => {}
        }
        if info.ai_title.is_some()
            && info.last_prompt.is_some()
            && info.last_user.is_some()
            && info.last_assistant.is_some()
        {
            break;
        }
    }
    Some(info)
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
    fn no_title_falls_back_to_status() {
        let n = notice();
        let c = render(&n, Lang::Zh);
        assert_eq!(c.title, "回复完成");
        assert_eq!(c.subtitle, "回复完成");
    }

    #[test]
    fn long_body_is_truncated() {
        let mut n = notice();
        n.message = "x".repeat(20_000);
        let c = render(&n, Lang::Zh);
        assert!(c.body.chars().count() <= BODY_LIMIT + 1);
        assert!(c.body.ends_with('…'));
    }

    #[test]
    fn transcript_prefers_ai_title_then_last_prompt() {
        let dir = std::env::temp_dir().join(format!("claudepop-title-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("t.jsonl");
        let mut f = File::create(&path).unwrap();
        writeln!(f, "{}", r#"{"type":"user","message":{"content":"第一条"}}"#).unwrap();
        writeln!(
            f,
            "{}",
            r#"{"type":"assistant","message":{"content":[{"type":"text","text":"**完成**\n- 一\n- 二"}]}}"#
        )
        .unwrap();
        writeln!(f, "{}", r#"{"type":"last-prompt","lastPrompt":"最后一条用户输入"}"#).unwrap();
        writeln!(f, "{}", r#"{"type":"ai-title","aiTitle":"通知窗口优化"}"#).unwrap();
        drop(f);

        let info = read_transcript(path.to_str().unwrap()).unwrap();
        assert_eq!(info.ai_title.as_deref(), Some("通知窗口优化"));
        assert_eq!(info.last_prompt.as_deref(), Some("最后一条用户输入"));
        assert_eq!(info.last_user.as_deref(), Some("第一条"));
        assert_eq!(info.last_assistant.as_deref(), Some("**完成**\n- 一\n- 二"));

        let mut n = notice();
        n.transcript_path = path.to_str().unwrap().to_string();
        let c = render(&n, Lang::Zh);
        assert_eq!(c.title, "通知窗口优化");
        assert_eq!(c.body, "**完成**\n- 一\n- 二");
        assert_eq!(c.subtitle, "回复完成");

        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn missing_transcript_is_none() {
        assert!(read_transcript("").is_none());
        assert!(read_transcript(r"C:\nope\nope.jsonl").is_none());
    }

    #[test]
    fn partial_first_line_is_skipped_when_truncated() {
        let dir = std::env::temp_dir().join(format!("claudepop-part-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("t.jsonl");
        let mut f = File::create(&path).unwrap();
        // Pad past TAIL_BYTES so the first line of the window is mid-object.
        for _ in 0..1200 {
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

        let info = read_transcript(path.to_str().unwrap()).unwrap();
        assert_eq!(info.last_assistant.as_deref(), Some("最后一次"));
        let _ = std::fs::remove_dir_all(&dir);
    }
}
