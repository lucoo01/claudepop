//! Forward shown notifications to Feishu / WeCom group bots.
//!
//! Webhook URLs are secrets: they live only in the local config and are never
//! logged. Sends run on their own threads so a slow or unreachable bot endpoint
//! can never stall the notification pipe.

use std::io::Read;
use std::time::Duration;

use serde_json::{json, Value};

use crate::config::{Config, ProjectRule};

/// WeCom caps a markdown message at 4096 bytes; keep a margin.
const WECOM_MAX_BYTES: usize = 3800;
/// Feishu accepts far more, but a notification has no reason to be huge.
const FEISHU_MAX_CHARS: usize = 3500;
/// Bot replies are tiny; never read more than this.
const RESPONSE_MAX_BYTES: u64 = 8 * 1024;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BotKind {
    Feishu,
    WeCom,
}

impl BotKind {
    pub fn key(self) -> &'static str {
        match self {
            Self::Feishu => "feishu",
            Self::WeCom => "wecom",
        }
    }

    pub fn from_key(key: &str) -> Option<Self> {
        match key {
            "feishu" => Some(Self::Feishu),
            "wecom" => Some(Self::WeCom),
            _ => None,
        }
    }
}

/// The parts of a card worth sending out. Owned so it can move into a thread.
#[derive(Debug, Clone, Default)]
pub struct Summary {
    pub project: String,
    pub cwd: String,
    pub title: String,
    pub body: String,
}

impl Summary {
    /// Project name, falling back to the last path segment and then the app
    /// name, so a message is never headed by an empty string.
    fn project(&self) -> String {
        if !self.project.trim().is_empty() {
            return self.project.trim().to_string();
        }
        let trimmed = self.cwd.trim().trim_end_matches(['\\', '/']);
        let leaf = trimmed
            .rsplit(['\\', '/'])
            .find(|part| !part.is_empty())
            .unwrap_or("");
        if leaf.is_empty() {
            "Claudepop".to_string()
        } else {
            leaf.to_string()
        }
    }
}

/// Keep `max` characters, ending with an ellipsis when something was cut.
fn truncate_chars(s: &str, max: usize) -> String {
    if s.chars().count() <= max {
        return s.to_string();
    }
    let mut out: String = s.chars().take(max.saturating_sub(1)).collect();
    out.push('…');
    out
}

/// Keep `max` bytes on a UTF-8 char boundary, ending with an ellipsis.
/// Chinese text is three bytes per character, so a byte budget is the only
/// safe limit for WeCom.
fn truncate_bytes(s: &str, max: usize) -> String {
    if s.len() <= max {
        return s.to_string();
    }
    let mut end = max.saturating_sub('…'.len_utf8());
    while end > 0 && !s.is_char_boundary(end) {
        end -= 1;
    }
    let mut out = s[..end].to_string();
    out.push('…');
    out
}

/// Feishu text message.
pub fn feishu_text(summary: &Summary) -> String {
    let head = format!("Claudepop · {}\n{}\n\n", summary.project(), summary.title.trim());
    let tail = format!("\n\n{}", summary.cwd.trim());
    let budget = FEISHU_MAX_CHARS.saturating_sub(head.chars().count() + tail.chars().count());
    let body = truncate_chars(summary.body.trim(), budget);
    truncate_chars(&format!("{head}{body}{tail}"), FEISHU_MAX_CHARS)
}

pub fn feishu_payload(summary: &Summary) -> Value {
    json!({ "msg_type": "text", "content": { "text": feishu_text(summary) } })
}

/// WeCom markdown message.
pub fn wecom_content(summary: &Summary) -> String {
    let head = format!(
        "**Claudepop** · {}\n### {}\n",
        summary.project(),
        summary.title.trim()
    );
    let tail = format!("\n> {}", summary.cwd.trim());
    let budget = WECOM_MAX_BYTES.saturating_sub(head.len() + tail.len());
    let body = truncate_bytes(summary.body.trim(), budget);
    truncate_bytes(&format!("{head}{body}{tail}"), WECOM_MAX_BYTES)
}

pub fn wecom_payload(summary: &Summary) -> Value {
    json!({ "msgtype": "markdown", "markdown": { "content": wecom_content(summary) } })
}

fn agent() -> ureq::Agent {
    let ua = format!("Claudepop/{}", env!("CARGO_PKG_VERSION"));
    ureq::AgentBuilder::new()
        .user_agent(&ua)
        .timeout_connect(Duration::from_secs(5))
        .timeout_read(Duration::from_secs(8))
        .timeout_write(Duration::from_secs(8))
        .build()
}

fn read_body(response: ureq::Response) -> String {
    let mut text = String::new();
    let _ = response
        .into_reader()
        .take(RESPONSE_MAX_BYTES)
        .read_to_string(&mut text);
    text
}

/// The API's own error message, when the reply is JSON.
fn api_message(text: &str) -> Option<String> {
    let value: Value = serde_json::from_str(text).ok()?;
    value
        .get("msg")
        .or_else(|| value.get("errmsg"))
        .and_then(Value::as_str)
        .filter(|m| !m.is_empty())
        .map(str::to_string)
}

/// POST one message. Never includes the URL in an error: it is a secret.
pub fn send(kind: BotKind, url: &str, summary: &Summary) -> Result<(), String> {
    let payload = match kind {
        BotKind::Feishu => feishu_payload(summary),
        BotKind::WeCom => wecom_payload(summary),
    };
    let body = serde_json::to_string(&payload).map_err(|e| format!("序列化失败：{e}"))?;
    let response = agent()
        .post(url)
        .set("Content-Type", "application/json")
        .send_string(&body)
        .map_err(|e| match e {
            ureq::Error::Status(code, response) => {
                let text = read_body(response);
                match api_message(&text) {
                    Some(msg) => format!("HTTP {code}：{msg}"),
                    None => format!("HTTP {code}"),
                }
            }
            ureq::Error::Transport(t) => format!("网络错误：{}", t.kind()),
        })?;

    let text = read_body(response);
    // Both APIs report most failures with HTTP 200 and a non-zero code.
    if let Ok(value) = serde_json::from_str::<Value>(&text) {
        let key = match kind {
            BotKind::Feishu => "code",
            BotKind::WeCom => "errcode",
        };
        let code = value.get(key).and_then(Value::as_i64).unwrap_or(0);
        if code != 0 {
            let msg = api_message(&text).unwrap_or_default();
            return Err(format!("机器人返回错误 {code}：{msg}"));
        }
    }
    Ok(())
}

fn push_target(out: &mut Vec<(BotKind, String)>, kind: BotKind, url: &str) {
    let url = url.trim();
    if !url.is_empty() {
        out.push((kind, url.to_string()));
    }
}

/// Which bots should receive a card. A project rule can narrow or redirect:
/// `default` uses the global webhooks, `off` sends nothing, `feishu` / `wecom`
/// keep only that bot, and `custom` uses the rule's own URL.
pub fn targets_for(config: &Config, rule: Option<&ProjectRule>) -> Vec<(BotKind, String)> {
    let route = rule.map(|r| r.webhook_route.as_str()).unwrap_or("default");
    let mut targets = Vec::new();
    match route {
        "off" => {}
        "feishu" => push_target(&mut targets, BotKind::Feishu, &config.feishu_webhook),
        "wecom" => push_target(&mut targets, BotKind::WeCom, &config.wecom_webhook),
        "custom" => {
            let (kind, url) = rule
                .map(|r| {
                    let kind = if r.webhook_kind == "wecom" {
                        BotKind::WeCom
                    } else {
                        BotKind::Feishu
                    };
                    (kind, r.webhook_url.as_str())
                })
                .unwrap_or((BotKind::Feishu, ""));
            push_target(&mut targets, kind, url);
        }
        _ => {
            push_target(&mut targets, BotKind::Feishu, &config.feishu_webhook);
            push_target(&mut targets, BotKind::WeCom, &config.wecom_webhook);
        }
    }
    targets
}

/// Fire-and-forget: one thread per target so a slow bot never blocks the pipe.
pub fn forward_to(targets: Vec<(BotKind, String)>, summary: &Summary) {
    for (kind, url) in targets {
        let summary = summary.clone();
        std::thread::spawn(move || match send(kind, &url, &summary) {
            Ok(()) => crate::logline!("webhook {} sent", kind.key()),
            Err(e) => crate::logline!("webhook {} failed: {e}", kind.key()),
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample() -> Summary {
        Summary {
            project: "claudepop".into(),
            cwd: r"C:\app\claudepop".into(),
            title: "回复完成".into(),
            body: "更新了 3 个文件：\n- pipe.rs\n- rules.rs".into(),
        }
    }

    #[test]
    fn feishu_payload_has_text_message_shape() {
        let v = feishu_payload(&sample());
        assert_eq!(v["msg_type"], "text");
        let text = v["content"]["text"].as_str().unwrap();
        assert!(text.contains("claudepop"));
        assert!(text.contains("回复完成"));
        assert!(text.contains("更新了 3 个文件"));
        assert!(text.contains(r"C:\app\claudepop"));
    }

    #[test]
    fn wecom_payload_has_markdown_message_shape() {
        let v = wecom_payload(&sample());
        assert_eq!(v["msgtype"], "markdown");
        let content = v["markdown"]["content"].as_str().unwrap();
        assert!(content.contains("**Claudepop** · claudepop"));
        assert!(content.contains("### 回复完成"));
        assert!(content.contains("> C:\\app\\claudepop"));
    }

    #[test]
    fn long_bodies_are_truncated_within_the_byte_budget() {
        let mut s = sample();
        s.body = "这是一段很长的正文。".repeat(2000);
        let content = wecom_content(&s);
        assert!(content.len() <= WECOM_MAX_BYTES, "{} bytes", content.len());
        assert!(content.ends_with("C:\\app\\claudepop"), "path survives");
        assert!(content.contains('…'));

        let text = feishu_text(&s);
        assert!(text.chars().count() <= FEISHU_MAX_CHARS);
        assert!(text.ends_with(r"C:\app\claudepop"), "path survives");
    }

    #[test]
    fn truncation_respects_char_boundaries() {
        // 8 bytes: the ellipsis takes 3, leaving 5, and only one 3-byte
        // character fits before the next boundary.
        let cut = truncate_bytes("中文中文中文", 8);
        assert_eq!(cut, "中…");
        assert!(cut.len() <= 8);
        assert_eq!(truncate_chars("abcdef", 4), "abc…");
        assert_eq!(truncate_chars("abc", 4), "abc");
    }

    #[test]
    fn empty_fields_fall_back_to_the_path_leaf() {
        let s = Summary {
            cwd: r"C:\work\my-project\".into(),
            ..Default::default()
        };
        assert_eq!(s.project(), "my-project");
        assert_eq!(Summary::default().project(), "Claudepop");
        // Building payloads from empty fields must not panic.
        let _ = feishu_payload(&Summary::default());
        let _ = wecom_payload(&Summary::default());
    }

    #[test]
    fn bot_kind_round_trips() {
        assert_eq!(BotKind::from_key("feishu"), Some(BotKind::Feishu));
        assert_eq!(BotKind::from_key("wecom"), Some(BotKind::WeCom));
        assert_eq!(BotKind::from_key("other"), None);
        assert_eq!(BotKind::Feishu.key(), "feishu");
    }

    #[test]
    fn project_routing_selects_targets() {
        let config = Config {
            feishu_webhook: "https://feishu.example/hook".into(),
            wecom_webhook: "https://wecom.example/hook".into(),
            ..Config::default()
        };
        // No rule: both configured bots.
        assert_eq!(targets_for(&config, None).len(), 2);
        // Off: nothing, even with global webhooks set.
        let off = ProjectRule {
            webhook_route: "off".into(),
            ..Default::default()
        };
        assert!(targets_for(&config, Some(&off)).is_empty());
        // Narrow to one bot.
        let feishu = ProjectRule {
            webhook_route: "feishu".into(),
            ..Default::default()
        };
        assert_eq!(
            targets_for(&config, Some(&feishu)),
            vec![(BotKind::Feishu, "https://feishu.example/hook".to_string())]
        );
        // Custom URL with its own platform.
        let custom = ProjectRule {
            webhook_route: "custom".into(),
            webhook_kind: "wecom".into(),
            webhook_url: " https://other.example/hook ".into(),
            ..Default::default()
        };
        assert_eq!(
            targets_for(&config, Some(&custom)),
            vec![(BotKind::WeCom, "https://other.example/hook".to_string())]
        );
    }

    /// One-shot HTTP server: returns the URL to POST to and the raw request it
    /// received. Only loopback is used, so tests stay offline.
    fn mock_server(
        status: &'static str,
        body: &'static str,
    ) -> (String, std::thread::JoinHandle<String>) {
        use std::io::{Read, Write};
        let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let addr = listener.local_addr().unwrap();
        let handle = std::thread::spawn(move || {
            let (mut stream, _) = listener.accept().unwrap();
            stream
                .set_read_timeout(Some(Duration::from_secs(5)))
                .unwrap();
            let mut data = Vec::new();
            let mut buf = [0u8; 4096];
            loop {
                let n = stream.read(&mut buf).unwrap_or(0);
                if n == 0 {
                    break;
                }
                data.extend_from_slice(&buf[..n]);
                let text = String::from_utf8_lossy(&data);
                if let Some(head_end) = text.find("\r\n\r\n") {
                    let length = text[..head_end]
                        .lines()
                        .find_map(|line| {
                            let (name, value) = line.split_once(':')?;
                            name.eq_ignore_ascii_case("content-length")
                                .then(|| value.trim().parse::<usize>().ok())
                                .flatten()
                        })
                        .unwrap_or(0);
                    if data.len() >= head_end + 4 + length {
                        break;
                    }
                }
            }
            let response = format!(
                "HTTP/1.1 {status}\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
                body.len()
            );
            stream.write_all(response.as_bytes()).unwrap();
            String::from_utf8_lossy(&data).to_string()
        });
        (format!("http://{addr}/hook"), handle)
    }

    #[test]
    fn send_posts_the_payload() {
        let (url, server) = mock_server("200 OK", r#"{"code":0}"#);
        send(BotKind::Feishu, &url, &sample()).unwrap();
        let request = server.join().unwrap();
        assert!(request.starts_with("POST /hook"), "{request}");
        assert!(request.contains("msg_type"));
        assert!(request.contains("回复完成"));
    }

    #[test]
    fn api_error_code_is_reported_without_the_url() {
        let (url, server) = mock_server("200 OK", r#"{"code":19001,"msg":"invalid param"}"#);
        let err = send(BotKind::Feishu, &url, &sample()).unwrap_err();
        server.join().unwrap();
        assert!(err.contains("19001"), "{err}");
        assert!(err.contains("invalid param"), "{err}");
        assert!(!err.contains("127.0.0.1"), "URL must not leak: {err}");
    }

    #[test]
    fn http_error_status_is_reported() {
        let (url, server) = mock_server("400 Bad Request", r#"{"errcode":93000,"errmsg":"bad webhook"}"#);
        let err = send(BotKind::WeCom, &url, &sample()).unwrap_err();
        server.join().unwrap();
        assert!(err.contains("400"), "{err}");
        assert!(err.contains("bad webhook"), "{err}");
    }

    #[test]
    fn transport_errors_do_not_leak_the_url() {
        // Nothing listens on port 1, so the connection is refused.
        let err = send(BotKind::WeCom, "http://127.0.0.1:1/hook", &sample()).unwrap_err();
        assert!(!err.contains("127.0.0.1"), "{err}");
        assert!(!err.contains("/hook"), "{err}");
    }
}
