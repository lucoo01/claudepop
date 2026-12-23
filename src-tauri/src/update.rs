//! Self-update from GitHub Releases.
//!
//! Checking uses the unauthenticated `/releases/latest` endpoint and works
//! everywhere. Installing is Windows-only: macOS ships one bare binary whose
//! path the hooks depend on, so replacing it in place is out of scope and the
//! user reruns the install script instead. On Windows, installing downloads
//! the new `claudepop.exe` to a temp file, then launches *that new
//! binary* as a detached helper (`apply-update <target> <parent-pid>`). The
//! helper waits for the old daemon to exit, copies itself over the target exe
//! and starts the daemon again. Using the new exe as the helper means the old
//! exe is not locked while it is being replaced.

use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::Mutex;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use serde::{Deserialize, Serialize};
use tauri::{AppHandle, Emitter, Manager};

use crate::config::Config;

const REPO: &str = "lucoo01/claudepop";
const CURRENT: &str = env!("CARGO_PKG_VERSION");
const CHECK_INTERVAL_MS: u64 = 24 * 60 * 60 * 1000;
const MIN_DOWNLOAD_BYTES: u64 = 100 * 1024;
/// Shown if the install command is invoked where it cannot work (the button is
/// hidden there, see `UiState::installable`).
const INSTALL_UNSUPPORTED: &str = "当前平台不支持应用内更新，请重新运行安装命令。";

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UpdateInfo {
    pub current: String,
    pub latest: String,
    pub available: bool,
    pub notes: String,
    pub published_at: String,
    /// Asset URL. Prefers the API endpoint because it starts on api.github.com;
    /// github.com may be unreachable on some networks.
    #[serde(default)]
    pub download_url: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct UpdateProgress {
    pub stage: String,
    pub downloaded: u64,
    pub total: u64,
    pub message: String,
}

#[derive(Default)]
pub struct UpdateState {
    pub cached: Mutex<Option<UpdateInfo>>,
    pub last_check_ms: AtomicU64,
    pub installing: AtomicBool,
    pub notified: Mutex<String>,
}

fn now_ms() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis() as u64)
        .unwrap_or(0)
}

#[derive(Deserialize)]
struct GhAsset {
    name: String,
    url: String,
    #[serde(default)]
    browser_download_url: String,
}

#[derive(Deserialize)]
struct GhRelease {
    tag_name: String,
    #[serde(default)]
    body: Option<String>,
    #[serde(default)]
    published_at: Option<String>,
    #[serde(default)]
    assets: Vec<GhAsset>,
}

fn agent() -> Result<ureq::Agent, String> {
    let ua = format!("Claudepop/{CURRENT}");
    let connector = ureq::native_tls::TlsConnector::new()
        .map_err(|e| format!("初始化 TLS 失败：{e}"))?;
    Ok(ureq::AgentBuilder::new()
        .tls_connector(std::sync::Arc::new(connector))
        .user_agent(&ua)
        .timeout_connect(Duration::from_secs(10))
        .timeout_read(Duration::from_secs(60))
        .build())
}

fn parse_version(value: &str) -> Option<(u64, u64, u64)> {
    let clean = value.trim().trim_start_matches(['v', 'V']);
    let core = clean.split(['-', '+']).next()?;
    let mut parts = core.split('.');
    let major = parts.next()?.parse().ok()?;
    let minor = parts.next().unwrap_or("0").parse().ok()?;
    let patch = parts.next().unwrap_or("0").parse().ok()?;
    Some((major, minor, patch))
}

fn is_newer(latest: &str, current: &str) -> bool {
    match (parse_version(latest), parse_version(current)) {
        (Some(l), Some(c)) => l > c,
        _ => false,
    }
}

fn check_latest_inner() -> Result<UpdateInfo, String> {
    let url = format!("https://api.github.com/repos/{REPO}/releases/latest");
    let resp = agent()?
        .get(&url)
        .set("Accept", "application/vnd.github+json")
        .call()
        .map_err(|e| format!("无法连接 GitHub：{e}"))?;
    let mut text = String::new();
    resp.into_reader()
        .take(2 * 1024 * 1024)
        .read_to_string(&mut text)
        .map_err(|e| format!("读取版本信息失败：{e}"))?;
    let release: GhRelease =
        serde_json::from_str(&text).map_err(|e| format!("解析版本信息失败：{e}"))?;
    let latest = release.tag_name.trim_start_matches(['v', 'V']).to_string();
    let download_url = release
        .assets
        .iter()
        .find(|a| a.name.eq_ignore_ascii_case("claudepop.exe"))
        .map(|a| {
            if a.url.is_empty() {
                a.browser_download_url.clone()
            } else {
                a.url.clone()
            }
        })
        .unwrap_or_default();
    Ok(UpdateInfo {
        current: CURRENT.to_string(),
        available: is_newer(&latest, CURRENT),
        latest,
        notes: release.body.unwrap_or_default(),
        published_at: release.published_at.unwrap_or_default(),
        download_url,
    })
}

fn emit_progress(app: &AppHandle, stage: &str, downloaded: u64, total: u64, message: &str) {
    let _ = app.emit(
        "update-progress",
        UpdateProgress {
            stage: stage.to_string(),
            downloaded,
            total,
            message: message.to_string(),
        },
    );
}

#[tauri::command]
pub async fn check_update(app: AppHandle) -> Result<UpdateInfo, String> {
    let info = tauri::async_runtime::spawn_blocking(check_latest_inner)
        .await
        .map_err(|e| format!("检查更新失败：{e}"))??;
    let state = app.state::<UpdateState>();
    *state.cached.lock().unwrap_or_else(|p| p.into_inner()) = Some(info.clone());
    state.last_check_ms.store(now_ms(), Ordering::Relaxed);
    Ok(info)
}

#[tauri::command]
pub fn get_update_status(app: AppHandle) -> Option<UpdateInfo> {
    let state = app.state::<UpdateState>();
    let cached = state
        .cached
        .lock()
        .unwrap_or_else(|p| p.into_inner())
        .clone();
    cached
}

fn probe_writable(dir: &Path) -> Result<(), String> {
    let probe = dir.join(format!(".claudepop-update-probe-{}", std::process::id()));
    match std::fs::write(&probe, b"") {
        Ok(_) => {
            let _ = std::fs::remove_file(&probe);
            Ok(())
        }
        Err(e) => Err(format!("程序目录不可写，无法自动更新：{e}")),
    }
}

#[tauri::command]
pub fn install_update(app: AppHandle) -> Result<(), String> {
    let state = app.state::<UpdateState>();
    if state.installing.swap(true, Ordering::SeqCst) {
        return Err("更新正在进行中".into());
    }
    if !cfg!(windows) {
        return Err(INSTALL_UNSUPPORTED.into());
    }
    let failure = |app: &AppHandle, message: String| -> Result<(), String> {
        let state = app.state::<UpdateState>();
        state.installing.store(false, Ordering::SeqCst);
        Err(message)
    };
    let target = match std::env::current_exe() {
        Ok(path) => path,
        Err(e) => {
            let msg = format!("无法定位当前程序：{e}");
            return failure(&app, msg);
        }
    };
    let dir = target.parent().unwrap_or_else(|| Path::new("."));
    if let Err(e) = probe_writable(dir) {
        return failure(&app, e);
    }
    let cached = state
        .cached
        .lock()
        .unwrap_or_else(|p| p.into_inner())
        .clone();
    std::thread::spawn(move || {
        if let Err(e) = run_install(&app, target, cached) {
            let state = app.state::<UpdateState>();
            state.installing.store(false, Ordering::SeqCst);
            emit_progress(&app, "error", 0, 0, &e);
            crate::logline!("update failed: {e}");
        }
    });
    Ok(())
}

fn run_install(app: &AppHandle, target: PathBuf, cached: Option<UpdateInfo>) -> Result<(), String> {
    let info = match cached {
        Some(i) if i.available => i,
        _ => check_latest_inner()?,
    };
    if !info.available {
        return Err("当前已是最新版本".into());
    }
    let tmp = std::env::temp_dir().join(format!("claudepop-update-{}.exe", info.latest));
    download(&info, &tmp, app)?;

    let pid = std::process::id().to_string();
    let mut cmd = std::process::Command::new(&tmp);
    cmd.args([
        "apply-update",
        &target.to_string_lossy(),
        &pid,
    ]);
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        cmd.creation_flags(CREATE_NO_WINDOW);
    }
    cmd.spawn()
        .map_err(|e| format!("启动更新程序失败：{e}"))?;

    emit_progress(app, "installing", 0, 0, "");
    std::thread::sleep(Duration::from_millis(400));
    app.exit(0);
    Ok(())
}

fn download(info: &UpdateInfo, dest: &Path, app: &AppHandle) -> Result<(), String> {
    let url = if !info.download_url.is_empty() {
        info.download_url.clone()
    } else {
        format!(
            "https://github.com/{REPO}/releases/download/v{}/claudepop.exe",
            info.latest.trim_start_matches(['v', 'V'])
        )
    };
    let resp = agent()?
        .get(&url)
        .set("Accept", "application/octet-stream")
        .call()
        .map_err(|e| format!("下载更新失败：{e}"))?;
    let total = resp
        .header("Content-Length")
        .and_then(|v| v.parse::<u64>().ok())
        .unwrap_or(0);
    let mut reader = resp.into_reader();
    let mut file = std::fs::File::create(dest)
        .map_err(|e| format!("无法创建临时更新文件：{e}"))?;
    let mut downloaded: u64 = 0;
    let mut buf = [0u8; 64 * 1024];
    let mut last_emit = Instant::now();
    emit_progress(app, "downloading", 0, total, "");
    let result = (|| -> Result<(), String> {
        loop {
            let n = reader
                .read(&mut buf)
                .map_err(|e| format!("下载中断：{e}"))?;
            if n == 0 {
                break;
            }
            file.write_all(&buf[..n])
                .map_err(|e| format!("写入更新文件失败：{e}"))?;
            downloaded += n as u64;
            if last_emit.elapsed() >= Duration::from_millis(150) {
                emit_progress(app, "downloading", downloaded, total, "");
                last_emit = Instant::now();
            }
        }
        file.flush()
            .map_err(|e| format!("写入更新文件失败：{e}"))?;
        Ok(())
    })();
    drop(file);
    if let Err(e) = result {
        let _ = std::fs::remove_file(dest);
        return Err(e);
    }
    if downloaded < MIN_DOWNLOAD_BYTES || !starts_with_pe_header(dest) {
        let _ = std::fs::remove_file(dest);
        return Err("下载的文件异常，已取消更新".into());
    }
    emit_progress(app, "downloading", downloaded, total, "");
    Ok(())
}

fn starts_with_pe_header(path: &Path) -> bool {
    let mut head = [0u8; 2];
    std::fs::File::open(path)
        .and_then(|mut f| f.read_exact(&mut head))
        .map(|_| &head == b"MZ")
        .unwrap_or(false)
}

/// Helper mode: replace the old executable and restart the daemon.
/// argv after `apply-update`: `<target-exe> <parent-pid>`.
pub fn apply_update_from_args(args: &[String]) -> ! {
    let target = args.first().cloned().unwrap_or_default();
    let pid = args
        .get(1)
        .and_then(|s| s.parse::<u32>().ok())
        .unwrap_or(0);
    if target.is_empty() {
        std::process::exit(1);
    }
    if pid != 0 {
        wait_for_pid_exit(pid, Duration::from_secs(60));
    }
    let me = match std::env::current_exe() {
        Ok(p) => p,
        Err(_) => std::process::exit(1),
    };
    let target = PathBuf::from(&target);
    let ok = replace_exe_with_retry(&me, &target, Duration::from_secs(60)).is_ok();
    if ok {
        spawn_daemon(&target);
        std::process::exit(0);
    }
    // Could not replace the exe: restart the old copy so notifications do not
    // silently stop until the user notices.
    if target.is_file() {
        spawn_daemon(&target);
    }
    std::process::exit(1);
}

/// Copy to a sibling temp file, then rename it over the target. Renaming
/// avoids truncating the working exe if the copy fails partway through.
fn replace_exe_with_retry(src: &Path, target: &Path, timeout: Duration) -> std::io::Result<()> {
    let staged = target.with_extension("exe.new");
    std::fs::copy(src, &staged)?;
    let deadline = Instant::now() + timeout;
    loop {
        match std::fs::rename(&staged, target) {
            Ok(()) => return Ok(()),
            Err(e) if Instant::now() < deadline => {
                let _ = e;
                std::thread::sleep(Duration::from_millis(150));
            }
            Err(e) => {
                let _ = std::fs::remove_file(&staged);
                return Err(e);
            }
        }
    }
}

fn spawn_daemon(exe: &Path) {
    let mut cmd = std::process::Command::new(exe);
    cmd.arg("daemon");
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        cmd.creation_flags(CREATE_NO_WINDOW);
    }
    let _ = cmd.spawn();
}

#[cfg(windows)]
fn wait_for_pid_exit(pid: u32, timeout: Duration) -> bool {
    #[link(name = "kernel32")]
    extern "system" {
        fn OpenProcess(access: u32, inherit: i32, pid: u32) -> *mut std::ffi::c_void;
        fn WaitForSingleObject(handle: *mut std::ffi::c_void, ms: u32) -> u32;
        fn CloseHandle(handle: *mut std::ffi::c_void) -> i32;
    }
    const SYNCHRONIZE: u32 = 0x0010_0000;
    // SAFETY: 打开同一用户进程的同步句柄；失败说明进程已退出。
    let handle = unsafe { OpenProcess(SYNCHRONIZE, 0, pid) };
    if handle.is_null() {
        return true;
    }
    let result = unsafe { WaitForSingleObject(handle, timeout.as_millis() as u32) };
    unsafe { CloseHandle(handle) };
    result == 0
}

#[cfg(not(windows))]
fn wait_for_pid_exit(_pid: u32, _timeout: Duration) -> bool {
    std::thread::sleep(Duration::from_millis(500));
    true
}

/// Background checker started with the daemon. First check runs shortly after
/// startup, then every 24 hours (a failed check retries on the next hourly tick).
pub fn spawn_auto_checker(app: AppHandle) {
    std::thread::spawn(move || {
        std::thread::sleep(Duration::from_secs(10));
        loop {
            run_auto_check(&app);
            std::thread::sleep(Duration::from_secs(3600));
        }
    });
}

fn run_auto_check(app: &AppHandle) {
    let config = Config::load();
    if !config.auto_update_check {
        return;
    }
    let state = app.state::<UpdateState>();
    if state.installing.load(Ordering::Relaxed) {
        return;
    }
    let last = state.last_check_ms.load(Ordering::Relaxed);
    let now = now_ms();
    if last != 0 && now.saturating_sub(last) < CHECK_INTERVAL_MS {
        return;
    }
    match check_latest_inner() {
        Ok(info) => {
            *state.cached.lock().unwrap_or_else(|p| p.into_inner()) = Some(info.clone());
            crate::logline!(
                "update check: current={} latest={} available={}",
                info.current,
                info.latest,
                info.available
            );
            if info.available {
                let fresh = {
                    let notified = state.notified.lock().unwrap_or_else(|p| p.into_inner());
                    *notified != info.latest
                };
                if fresh {
                    if crate::daemon::show_update_available(app, &info) {
                        *state.notified.lock().unwrap_or_else(|p| p.into_inner()) =
                            info.latest.clone();
                    } else {
                        // Suppressed by do-not-disturb / pause: do not update
                        // last_check_ms so the next hourly tick retries the card.
                        return;
                    }
                }
            }
            state.last_check_ms.store(now, Ordering::Relaxed);
        }
        Err(e) => crate::logline!("update check failed: {e}"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn version_comparison_handles_prefix_and_parts() {
        assert!(is_newer("0.2.4", "0.2.3"));
        assert!(is_newer("v0.3.0", "0.2.9"));
        assert!(is_newer("1.0", "0.9.9"));
        assert!(!is_newer("0.2.3", "0.2.3"));
        assert!(!is_newer("0.2.2", "0.2.3"));
        assert!(!is_newer("garbage", "0.2.3"));
    }

    #[test]
    fn version_parsing_strips_metadata() {
        assert_eq!(parse_version("v1.2.3-beta.1"), Some((1, 2, 3)));
        assert_eq!(parse_version("0.2"), Some((0, 2, 0)));
    }
}
