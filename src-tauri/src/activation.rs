//! macOS: the daemon must never stay the active app.
//!
//! Windows keeps its cards out of focus with `WS_EX_NOACTIVATE` (see
//! `win_style.rs`). AppKit has no such switch for these windows, and macOS does
//! make the daemon the active app anyway: shortly after a card appears, and on
//! every click inside a card. An active app owns the keyboard, so the editor
//! the user is typing in goes deaf until they click back into it.
//!
//! Rather than chase each activation inside the window toolkit, a guard
//! notices that we are active and hands focus straight back to the app the
//! user was in. The one window allowed to keep focus is Settings.

/// How often the guard looks at who is active.
#[cfg(target_os = "macos")]
const POLL: std::time::Duration = std::time::Duration::from_millis(100);

/// Starts the guard. Does nothing on platforms whose windows cannot activate.
pub fn spawn_guard(_app: tauri::AppHandle) {
    #[cfg(target_os = "macos")]
    mac::spawn(_app);
}

#[cfg(target_os = "macos")]
mod mac {
    use std::ffi::{c_char, c_void, CStr};

    use tauri::{AppHandle, Manager};

    use super::POLL;

    #[link(name = "objc")]
    extern "C" {
        fn objc_getClass(name: *const c_char) -> *const c_void;
        fn sel_registerName(name: *const c_char) -> *const c_void;
        /// A trampoline whose real signature is whatever the selector takes,
        /// which is why every wrapper below casts it to its own type.
        fn objc_msgSend();
    }

    /// `NSApplicationActivateIgnoringOtherApps`: without it macOS may refuse
    /// to switch apps and leave us active.
    const ACTIVATE_IGNORES_OTHER_APPS: usize = 1 << 1;

    fn class(name: &CStr) -> *const c_void {
        // SAFETY: reads a static, well-formed C string.
        unsafe { objc_getClass(name.as_ptr()) }
    }

    /// # Safety
    /// `receiver` must be a live object (or class) that answers `selector`
    /// with no arguments and returns an object.
    unsafe fn object_method(receiver: *const c_void, selector: &CStr) -> *mut c_void {
        let send: unsafe extern "C" fn(*const c_void, *const c_void) -> *mut c_void =
            std::mem::transmute(objc_msgSend as unsafe extern "C" fn());
        send(receiver, sel_registerName(selector.as_ptr()))
    }

    /// pid of the app the user is in, or `None` if the system has no answer.
    fn frontmost_pid() -> Option<i32> {
        let (workspace, frontmost, pid) = (
            c"NSWorkspace",
            c"frontmostApplication",
            c"processIdentifier",
        );
        // SAFETY: NSWorkspace always exists; frontmostApplication may be nil,
        // and messaging nil returns nil / 0 rather than crashing.
        unsafe {
            let workspace = object_method(class(workspace), c"sharedWorkspace");
            let app = object_method(workspace, frontmost);
            if app.is_null() {
                return None;
            }
            let send: unsafe extern "C" fn(*const c_void, *const c_void) -> i32 =
                std::mem::transmute(objc_msgSend as unsafe extern "C" fn());
            Some(send(app, sel_registerName(pid.as_ptr())))
        }
    }

    /// Brings the app with this pid back to the front. False if it is gone.
    fn activate(pid: i32) -> bool {
        let (running, activate) = (c"NSRunningApplication", c"activateWithOptions:");
        // SAFETY: same trampoline rules; `runningApplicationWithProcessIdentifier:`
        // returns nil for an unknown pid, and nil answers false.
        unsafe {
            let class = class(running);
            let find: unsafe extern "C" fn(*const c_void, *const c_void, i32) -> *mut c_void =
                std::mem::transmute(objc_msgSend as unsafe extern "C" fn());
            let app = find(class, sel_registerName(c"runningApplicationWithProcessIdentifier:".as_ptr()), pid);
            let send: unsafe extern "C" fn(*const c_void, *const c_void, usize) -> u8 =
                std::mem::transmute(objc_msgSend as unsafe extern "C" fn());
            send(
                app,
                sel_registerName(activate.as_ptr()),
                ACTIVATE_IGNORES_OTHER_APPS,
            ) != 0
        }
    }

    pub fn spawn(app: AppHandle) {
        std::thread::spawn(move || {
            let me = std::process::id() as i32;
            // The app the user was last seen in. Cleared when giving focus back
            // stops working, so the guard cannot spin on a lost cause.
            let mut previous: Option<i32> = None;
            let mut attempts = 0u8;
            loop {
                std::thread::sleep(POLL);
                let Some(front) = frontmost_pid() else { continue };
                if front != me {
                    previous = Some(front);
                    attempts = 0;
                    continue;
                }
                // Active, as it should be: the user is working in our window.
                if app.get_webview_window("settings").is_some() {
                    continue;
                }
                attempts += 1;
                match previous {
                    Some(pid) if attempts <= 3 => {
                        if activate(pid) {
                            crate::logline!("gave focus back to pid {pid}");
                        }
                    }
                    _ => previous = None,
                }
            }
        });
    }

    #[cfg(test)]
    mod tests {
        use super::{activate, frontmost_pid};

        #[test]
        fn reads_the_frontmost_app_without_touching_it() {
            // Something is always frontmost on a machine that runs tests.
            let front = frontmost_pid().expect("a frontmost app");
            assert!(front > 0);
            // A pid that cannot exist yields no application, so nothing happens.
            assert!(!activate(i32::MAX));
        }
    }
}
