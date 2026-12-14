//! Windows implementation of the platform facts.
//!
//! Each function is a thin, direct Win32 call. They are all best-effort: if a
//! query fails we return the *permissive* answer so notifications still work,
//! except where the safe answer is clearly "don't interrupt".

use std::ffi::c_void;

use super::Platform;

pub struct WindowsPlatform;

#[repr(C)]
struct LastInputInfo {
    cb_size: u32,
    dw_time: u32,
}

/// `SHQueryUserNotificationState` result codes we care about.
const QUNS_BUSY: i32 = 2;
const QUNS_RUNNING_D3D_FULL_SCREEN: i32 = 3;
const QUNS_PRESENTATION_MODE: i32 = 4;
const QUNS_ACCEPTS_NOTIFICATIONS: i32 = 5;
const QUNS_QUIET_TIME: i32 = 6;

#[link(name = "shell32")]
extern "system" {
    fn SHQueryUserNotificationState(state: *mut i32) -> i32;
}

#[link(name = "user32")]
extern "system" {
    fn GetLastInputInfo(info: *mut LastInputInfo) -> i32;
    fn GetForegroundWindow() -> *mut c_void;
    fn GetWindowThreadProcessId(hwnd: *mut c_void, pid: *mut u32) -> u32;
    fn IsWindowVisible(hwnd: *mut c_void) -> i32;
    fn GetWindowTextW(hwnd: *mut c_void, buf: *mut u16, max: i32) -> i32;
    fn GetWindowRect(hwnd: *mut c_void, rect: *mut Rect) -> i32;
    fn GetSystemMetrics(index: i32) -> i32;
    fn SetForegroundWindow(hwnd: *mut c_void) -> i32;
    fn ShowWindow(hwnd: *mut c_void, cmd: i32) -> i32;
    fn IsIconic(hwnd: *mut c_void) -> i32;
    fn EnumWindows(
        cb: extern "system" fn(*mut c_void, isize) -> i32,
        lparam: isize,
    ) -> i32;
    fn GetClassNameW(hwnd: *mut c_void, buf: *mut u16, max: i32) -> i32;
    fn MessageBeep(utype: u32) -> i32;
}

#[link(name = "kernel32")]
extern "system" {
    fn GetTickCount64() -> u64;
    fn GetLocalTime(time: *mut SystemTime);
}

#[repr(C)]
#[derive(Default)]
struct SystemTime {
    year: u16,
    month: u16,
    day_of_week: u16,
    day: u16,
    hour: u16,
    minute: u16,
    second: u16,
    milliseconds: u16,
}

/// `MB_ICONASTERISK`: the neutral system notification sound.
const MB_ICONASTERISK: u32 = 0x0000_0040;

#[repr(C)]
#[derive(Default)]
struct Rect {
    left: i32,
    top: i32,
    right: i32,
    bottom: i32,
}

const SM_CXSCREEN: i32 = 0;
const SM_CYSCREEN: i32 = 1;
const SW_RESTORE: i32 = 9;

fn query_notification_state() -> i32 {
    let mut state: i32 = QUNS_ACCEPTS_NOTIFICATIONS;
    // SAFETY: out-param is a valid stack slot.
    let hr = unsafe { SHQueryUserNotificationState(&mut state) };
    if hr < 0 {
        QUNS_ACCEPTS_NOTIFICATIONS
    } else {
        state
    }
}

impl Platform for WindowsPlatform {
    fn shell_suppressed(&self) -> bool {
        matches!(
            query_notification_state(),
            QUNS_BUSY | QUNS_RUNNING_D3D_FULL_SCREEN | QUNS_PRESENTATION_MODE
        )
    }

    fn focus_assist(&self) -> bool {
        // Quiet time is focus assist; NOT_PRESENT means the session is locked
        // or the screen is off, where a popup is pointless but harmless.
        matches!(query_notification_state(), QUNS_QUIET_TIME)
    }

    fn idle_secs(&self) -> u64 {
        let mut info = LastInputInfo {
            cb_size: std::mem::size_of::<LastInputInfo>() as u32,
            dw_time: 0,
        };
        // SAFETY: cb_size is set correctly, which GetLastInputInfo requires.
        let ok = unsafe { GetLastInputInfo(&mut info) };
        if ok == 0 {
            return u64::MAX / 2; // unknown → treat as "long idle", show it
        }
        let now = unsafe { GetTickCount64() } as u32;
        // Both values are 32-bit millisecond tick counts; subtraction wraps
        // correctly even across the 49-day rollover.
        let elapsed_ms = now.wrapping_sub(info.dw_time);
        (elapsed_ms / 1000) as u64
    }

    fn local_minutes(&self) -> Option<u32> {
        let mut now = SystemTime::default();
        // SAFETY: out-param is a valid stack slot.
        unsafe { GetLocalTime(&mut now) };
        if now.hour > 23 || now.minute > 59 {
            return None;
        }
        Some(now.hour as u32 * 60 + now.minute as u32)
    }

    fn beep(&self) {
        // SAFETY: no pointers, best-effort system sound.
        unsafe {
            MessageBeep(MB_ICONASTERISK);
        }
    }

    fn is_project_foreground(&self, cwd: &str) -> bool {
        if foreground_pid().is_none() {
            return false;
        }
        // A VS Code window's title contains the workspace folder name. Matching
        // on the pid alone is not enough (the extension host pid differs), so we
        // accept either a title match or a window whose class is VS Code.
        let Some((title, class)) = foreground_window_text() else {
            return false;
        };
        if !class.starts_with("Chrome_WidgetWin_1") {
            return false;
        }
        let want = project_leaf(cwd);
        if want.is_empty() {
            return false;
        }
        let lower_title = title.to_lowercase();
        // VS Code titles look like "file.ts - project - Visual Studio Code".
        lower_title.contains(&want.to_lowercase())
            || lower_title.contains("visual studio code")
                && lower_title.contains(&want.to_lowercase())
    }

    fn focus_project(&self, cwd: &str) -> bool {
        if cwd.is_empty() {
            return false;
        }
        // Prefer an existing window for this project: launching `code -r` for a
        // window that is already open would spawn a slow hand-off and can steal
        // focus from a window the user moved away from deliberately.
        if let Some(hwnd) = find_vscode_window(cwd) {
            unsafe {
                if IsIconic(hwnd) != 0 {
                    ShowWindow(hwnd, SW_RESTORE);
                }
                if SetForegroundWindow(hwnd) != 0 {
                    return true;
                }
            }
        }
        // Fall back to asking the CLI to open it.
        launch_code(cwd)
    }
}

fn project_leaf(cwd: &str) -> &str {
    cwd.trim_end_matches(['\\', '/'])
        .rsplit(['\\', '/'])
        .next()
        .unwrap_or("")
}

fn foreground_pid() -> Option<u32> {
    let hwnd = unsafe { GetForegroundWindow() };
    if hwnd.is_null() {
        return None;
    }
    let mut pid: u32 = 0;
    unsafe {
        GetWindowThreadProcessId(hwnd, &mut pid);
    }
    if pid == 0 {
        None
    } else {
        Some(pid)
    }
}

fn wide_to_string(buf: &[u16]) -> String {
    let end = buf.iter().position(|&c| c == 0).unwrap_or(buf.len());
    String::from_utf16_lossy(&buf[..end])
}

fn foreground_window_text() -> Option<(String, String)> {
    let hwnd = unsafe { GetForegroundWindow() };
    if hwnd.is_null() {
        return None;
    }
    let mut title_buf = [0u16; 512];
    let mut class_buf = [0u16; 256];
    unsafe {
        GetWindowTextW(hwnd, title_buf.as_mut_ptr(), title_buf.len() as i32);
        GetClassNameW(hwnd, class_buf.as_mut_ptr(), class_buf.len() as i32);
    }
    Some((wide_to_string(&title_buf), wide_to_string(&class_buf)))
}

/// Callback context for `EnumWindows`. Windows requires a plain fn pointer, so
/// the search key travels through the `lparam` scratch slot.
struct SearchKey<'a> {
    needle: &'a str,
    found: *mut c_void,
}

extern "system" fn enum_proc(hwnd: *mut c_void, lparam: isize) -> i32 {
    // SAFETY: lparam is the &mut SearchKey we passed in the same call.
    let key = unsafe { &mut *(lparam as *mut SearchKey) };
    if unsafe { IsWindowVisible(hwnd) } == 0 {
        return 1; // continue
    }
    let mut class_buf = [0u16; 256];
    unsafe {
        GetClassNameW(hwnd, class_buf.as_mut_ptr(), class_buf.len() as i32);
    }
    let class = wide_to_string(&class_buf);
    if !class.starts_with("Chrome_WidgetWin_1") {
        return 1;
    }
    let mut title_buf = [0u16; 512];
    unsafe {
        GetWindowTextW(hwnd, title_buf.as_mut_ptr(), title_buf.len() as i32);
    }
    let title = wide_to_string(&title_buf).to_lowercase();
    if title.contains(key.needle) {
        key.found = hwnd;
        return 0; // stop
    }
    1
}

fn find_vscode_window(cwd: &str) -> Option<*mut c_void> {
    let leaf = project_leaf(cwd).to_lowercase();
    if leaf.is_empty() {
        return None;
    }
    let mut key = SearchKey {
        needle: &leaf,
        found: std::ptr::null_mut(),
    };
    // SAFETY: the callback only touches memory reachable from `key`, which
    // outlives this call because EnumWindows is synchronous.
    unsafe {
        EnumWindows(enum_proc, &mut key as *mut SearchKey as isize);
    }
    if key.found.is_null() {
        None
    } else {
        Some(key.found)
    }
}

/// Launch `code -r <cwd>` without a console window.
fn launch_code(cwd: &str) -> bool {
    let mut cmd = std::process::Command::new("cmd");
    cmd.args(["/C", "code", "-r", cwd]);
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        cmd.creation_flags(CREATE_NO_WINDOW);
    }
    cmd.spawn().is_ok()
}

/// The primary screen size, used to sanity-check fullscreen detection if needed.
#[allow(dead_code)]
pub fn primary_screen() -> (i32, i32) {
    unsafe { (GetSystemMetrics(SM_CXSCREEN), GetSystemMetrics(SM_CYSCREEN)) }
}

/// Kept for callers that want to test whether a rect covers the whole screen.
#[allow(dead_code)]
fn covers_screen(hwnd: *mut c_void) -> bool {
    let mut rect = Rect::default();
    if unsafe { GetWindowRect(hwnd, &mut rect) } == 0 {
        return false;
    }
    let (sw, sh) = primary_screen();
    rect.left <= 0 && rect.top <= 0 && rect.right >= sw && rect.bottom >= sh
}
