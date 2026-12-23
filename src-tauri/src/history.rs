//! Short local history of the cards that were actually shown.
//!
//! File-backed on purpose: the settings window can run as its own process
//! (`claudepop --settings`) with no daemon in memory, so readers must see what
//! the daemon wrote. Writes are read-modify-write under a process-local lock and
//! land atomically (tmp + rename); two processes writing at once is a
//! last-writer-wins race that at worst costs one history entry.

use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Mutex;

use serde::{Deserialize, Serialize};

use crate::daemon::CardView;

/// Newest entries kept on disk.
pub const MAX_ENTRIES: usize = 500;

static LOCK: Mutex<()> = Mutex::new(());

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HistoryEntry {
    pub at_ms: u64,
    /// `panel` or `alert`.
    pub surface: String,
    pub card: CardView,
}

pub fn history_path() -> PathBuf {
    dirs::data_local_dir()
        .unwrap_or_else(std::env::temp_dir)
        .join("claudepop")
        .join("history.jsonl")
}

/// Newest first. One JSON object per line, so a damaged line costs only that
/// entry instead of the whole file.
fn load_from(path: &Path) -> Vec<HistoryEntry> {
    let Ok(raw) = fs::read_to_string(path) else {
        return Vec::new();
    };
    raw.lines()
        .filter_map(|line| serde_json::from_str::<HistoryEntry>(line).ok())
        .take(MAX_ENTRIES)
        .collect()
}

fn write_to(path: &Path, entries: &[HistoryEntry]) -> std::io::Result<()> {
    if let Some(dir) = path.parent() {
        fs::create_dir_all(dir)?;
    }
    let mut body = String::new();
    for entry in entries {
        if let Ok(line) = serde_json::to_string(entry) {
            body.push_str(&line);
            body.push('\n');
        }
    }
    let tmp = path.with_extension("jsonl.tmp");
    fs::write(&tmp, body)?;
    fs::rename(&tmp, path)
}

/// Append one card the user actually saw, keeping the newest `MAX_ENTRIES`.
/// Demo cards are skipped so previews never pollute the history.
pub fn record(surface: &str, card: &CardView) {
    if card.id.starts_with("demo-") {
        return;
    }
    let entry = HistoryEntry {
        at_ms: crate::daemon::now_ms(),
        surface: surface.to_string(),
        card: card.clone(),
    };
    let _guard = LOCK.lock().unwrap_or_else(|p| p.into_inner());
    let path = history_path();
    let mut entries = load_from(&path);
    entries.insert(0, entry);
    entries.truncate(MAX_ENTRIES);
    if let Err(e) = write_to(&path, &entries) {
        crate::logline!("history write failed: {e}");
    }
}

#[tauri::command]
pub fn get_history() -> Vec<HistoryEntry> {
    load_from(&history_path())
}

#[tauri::command]
pub fn clear_history() -> bool {
    let _guard = LOCK.lock().unwrap_or_else(|p| p.into_inner());
    match fs::remove_file(history_path()) {
        Ok(()) => true,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => true,
        Err(e) => {
            crate::logline!("history clear failed: {e}");
            false
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn card(id: &str) -> CardView {
        CardView {
            id: id.to_string(),
            dedupe_key: id.to_string(),
            title: "标题".to_string(),
            body: "正文".to_string(),
            subtitle: String::new(),
            urgency: "info".to_string(),
            project: "claudepop".to_string(),
            cwd: r"C:\app\claudepop".to_string(),
            ttl_ms: 6000,
            actions: Vec::new(),
        }
    }

    fn temp(name: &str) -> PathBuf {
        std::env::temp_dir().join(format!(
            "claudepop-history-{}-{name}.jsonl",
            std::process::id()
        ))
    }

    #[test]
    fn newest_first_and_capped() {
        let path = temp("cap");
        let _ = fs::remove_file(&path);
        let mut entries = Vec::new();
        for i in 0..(MAX_ENTRIES + 3) {
            entries.insert(
                0,
                HistoryEntry {
                    at_ms: i as u64,
                    surface: "panel".to_string(),
                    card: card(&format!("id{i}")),
                },
            );
            entries.truncate(MAX_ENTRIES);
        }
        write_to(&path, &entries).unwrap();

        let loaded = load_from(&path);
        assert_eq!(loaded.len(), MAX_ENTRIES);
        assert_eq!(loaded[0].card.id, format!("id{}", MAX_ENTRIES + 2));
        assert_eq!(loaded[MAX_ENTRIES - 1].card.id, "id3");
        let _ = fs::remove_file(&path);
    }

    #[test]
    fn corrupt_lines_are_skipped() {
        let path = temp("corrupt");
        let good = HistoryEntry {
            at_ms: 1,
            surface: "alert".to_string(),
            card: card("ok"),
        };
        let raw = format!(
            "{{not json}}\n{}\n",
            serde_json::to_string(&good).unwrap()
        );
        fs::write(&path, raw).unwrap();

        let loaded = load_from(&path);
        assert_eq!(loaded.len(), 1);
        assert_eq!(loaded[0].card.id, "ok");
        let _ = fs::remove_file(&path);
    }

    #[test]
    fn missing_file_loads_empty() {
        let path = temp("missing");
        let _ = fs::remove_file(&path);
        assert!(load_from(&path).is_empty());
    }
}
