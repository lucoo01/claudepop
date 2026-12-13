//! Minimal file logger.
//!
//! The binary is built as a GUI-subsystem app so the hook never flashes a
//! console. The cost is that stderr goes nowhere when it is launched from a
//! terminal, so anything worth keeping must be written to a file.

use std::fs::{self, OpenOptions};
use std::io::Write;
use std::path::PathBuf;
use std::sync::Mutex;

static LOG: Mutex<Option<PathBuf>> = Mutex::new(None);

fn log_path() -> Option<PathBuf> {
    dirs::data_local_dir().map(|p| p.join("claudepop").join("logs").join("daemon.log"))
}

/// Rotate at 1 MiB so a long-running daemon cannot fill the disk.
const MAX_BYTES: u64 = 1024 * 1024;

fn prepare() -> Option<PathBuf> {
    let path = log_path()?;
    if let Some(dir) = path.parent() {
        fs::create_dir_all(dir).ok()?;
    }
    if let Ok(meta) = fs::metadata(&path) {
        if meta.len() > MAX_BYTES {
            let old = path.with_extension("log.1");
            let _ = fs::rename(&path, old);
        }
    }
    Some(path)
}

/// Append one line. Never panics and never fails the caller: logging must not
/// be able to take the daemon down.
pub fn write(msg: &str) {
    let mut guard = match LOG.lock() {
        Ok(g) => g,
        Err(p) => p.into_inner(),
    };
    if guard.is_none() {
        *guard = prepare();
    }
    let Some(path) = guard.as_ref() else {
        return;
    };
    if let Ok(mut f) = OpenOptions::new().create(true).append(true).open(path) {
        let ts = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_secs())
            .unwrap_or(0);
        let _ = writeln!(f, "[{ts}] {msg}");
    }
}

#[macro_export]
macro_rules! logline {
    ($($arg:tt)*) => {
        $crate::logging::write(&format!($($arg)*))
    };
}

pub fn path_display() -> String {
    log_path().map(|p| p.display().to_string()).unwrap_or_default()
}
