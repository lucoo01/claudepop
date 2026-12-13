//! Durable hand-off when the daemon is not listening.
//!
//! The hook must never fail and must never block, so a failed pipe delivery
//! writes the notice to a spool file and leaves. The daemon drains the spool on
//! startup (before it starts accepting), so a notification raised while the
//! daemon was down or restarting still appears.

use std::fs;
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use crate::payload::Notice;

/// Spool directories are capped so a daemon that stays down for days cannot
/// grow without bound.
const MAX_SPOOL_FILES: usize = 200;
/// Notices older than this are dropped on drain: they are stale by then.
const MAX_AGE_SECS: u64 = 60 * 60 * 6;

pub fn spool_dir() -> Option<PathBuf> {
    dirs::data_local_dir().map(|p| p.join("claudepop").join("spool"))
}

fn now_secs() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

/// Persist a notice. Best effort: a failure here is swallowed by the caller,
/// because there is nothing left to do and the hook must exit cleanly.
pub fn stash(notice: &Notice) -> io::Result<()> {
    let dir = spool_dir()
        .ok_or_else(|| io::Error::new(io::ErrorKind::NotFound, "no data dir"))?;
    fs::create_dir_all(&dir)?;
    prune(&dir);

    // Sortable, collision-free name: timestamp then the notice id.
    let name = format!(
        "{:013}-{}.bin",
        now_secs(),
        sanitize(&notice.id)
    );
    let bytes = serde_json::to_vec(notice)
        .map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e))?;

    // Write then rename so a reader never sees a half-written file.
    let tmp = dir.join(format!(".{name}.tmp"));
    let final_path = dir.join(name);
    {
        let mut f = fs::File::create(&tmp)?;
        f.write_all(&bytes)?;
        f.sync_all()?;
    }
    fs::rename(&tmp, &final_path)
}

fn sanitize(id: &str) -> String {
    id.chars()
        .map(|c| if c.is_ascii_alphanumeric() || c == '-' { c } else { '_' })
        .take(40)
        .collect()
}

/// Drop the oldest spool files once the directory is over the cap.
fn prune(dir: &Path) {
    let Ok(entries) = fs::read_dir(dir) else {
        return;
    };
    let mut files: Vec<PathBuf> = entries
        .filter_map(|e| e.ok())
        .map(|e| e.path())
        .filter(|p| {
            p.extension().map(|e| e == "bin").unwrap_or(false)
        })
        .collect();
    if files.len() <= MAX_SPOOL_FILES {
        return;
    }
    files.sort();
    let excess = files.len() - MAX_SPOOL_FILES;
    for p in files.into_iter().take(excess) {
        let _ = fs::remove_file(p);
    }
}

/// How many notices are waiting. Used by `claudepop status`; does not consume.
pub fn drain_preview() -> usize {
    let Some(dir) = spool_dir() else {
        return 0;
    };
    fs::read_dir(dir)
        .map(|entries| {
            entries
                .filter_map(|e| e.ok())
                .filter(|e| {
                    e.path().extension().map(|x| x == "bin").unwrap_or(false)
                })
                .count()
        })
        .unwrap_or(0)
}

/// Take every spooled notice, oldest first. Files are removed as they are read
/// so a crash mid-drain cannot replay them twice.
pub fn drain() -> Vec<Notice> {
    let Some(dir) = spool_dir() else {
        return Vec::new();
    };
    let Ok(entries) = fs::read_dir(&dir) else {
        return Vec::new();
    };
    let mut files: Vec<PathBuf> = entries
        .filter_map(|e| e.ok())
        .map(|e| e.path())
        .filter(|p| p.extension().map(|e| e == "bin").unwrap_or(false))
        .collect();
    files.sort();

    let cutoff = now_secs().saturating_sub(MAX_AGE_SECS);
    let mut out = Vec::new();
    for path in files {
        let bytes = match fs::read(&path) {
            Ok(b) => b,
            Err(_) => {
                let _ = fs::remove_file(&path);
                continue;
            }
        };
        let _ = fs::remove_file(&path);

        // The leading number in the filename is the enqueue time.
        let fresh = path
            .file_stem()
            .and_then(|s| s.to_str())
            .and_then(|s| s.split('-').next())
            .and_then(|s| s.parse::<u64>().ok())
            .map(|t| t >= cutoff)
            .unwrap_or(true);
        if !fresh {
            continue;
        }

        if let Ok(n) = serde_json::from_slice::<Notice>(&bytes) {
            out.push(n);
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sanitize_keeps_only_safe_characters() {
        assert_eq!(sanitize("a/b\\c:d*e"), "a_b_c_d_e");
        assert_eq!(sanitize("01JABC-def"), "01JABC-def");
    }

    #[test]
    fn sanitize_truncates() {
        assert_eq!(sanitize(&"x".repeat(100)).len(), 40);
    }
}
