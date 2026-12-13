//! No-activate window styling.
//!
//! `focusable(false)` on the builder is documented but its Windows mapping to
//! `WS_EX_NOACTIVATE` is not, so we set the extended styles ourselves. This is
//! the difference between a notification that appears beside your work and one
//! that steals your keystrokes.

#[cfg(windows)]
mod imp {
    use std::ffi::c_void;

    #[link(name = "user32")]
    extern "system" {
        fn GetWindowLongW(hwnd: *mut c_void, index: i32) -> i32;
        fn SetWindowLongW(hwnd: *mut c_void, index: i32, value: i32) -> i32;
    }

    const GWL_EXSTYLE: i32 = -20;
    const WS_EX_NOACTIVATE: i32 = 0x0800_0000;
    const WS_EX_TOOLWINDOW: i32 = 0x0000_0080;

    /// Add no-activate + tool-window styles. Tool-window keeps the surface out
    /// of Alt+Tab so it never appears as a stray app.
    pub fn make_no_activate(hwnd: *mut c_void) {
        if hwnd.is_null() {
            return;
        }
        // SAFETY: hwnd comes from Tauri's own window handle; the get/set pair is
        // atomic with respect to our single-threaded call site.
        unsafe {
            let current = GetWindowLongW(hwnd, GWL_EXSTYLE);
            let wanted = current | WS_EX_NOACTIVATE | WS_EX_TOOLWINDOW;
            if wanted != current {
                SetWindowLongW(hwnd, GWL_EXSTYLE, wanted);
            }
        }
    }
}

#[cfg(windows)]
pub use imp::make_no_activate;

/// No-op off Windows: other platforms get their titlebar/activation treatment
/// in their own P1 slices.
#[cfg(not(windows))]
pub fn make_no_activate(_hwnd: *mut std::ffi::c_void) {}
