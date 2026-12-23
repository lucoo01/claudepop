//! macOS implementation of the platform facts.
//!
//! Same contract as `windows.rs`: each function is a thin, direct system call,
//! best-effort, and permissive on failure. Nothing here needs a permission
//! prompt, which rules out two tempting sources: window titles need Screen
//! Recording, and the Do Not Disturb database needs Full Disk Access. So we
//! cannot tell which project is frontmost or whether Focus is on, and we say
//! so (`false`) instead of asking the user for access.

use std::ffi::c_void;

use super::Platform;

pub struct MacPlatform;

type CFRef = *const c_void;

#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq)]
struct Rect {
    x: f64,
    y: f64,
    width: f64,
    height: f64,
}

#[link(name = "CoreFoundation", kind = "framework")]
extern "C" {
    static kCGWindowBounds: CFRef;
    static kCGWindowLayer: CFRef;
    fn CFArrayGetCount(array: CFRef) -> isize;
    fn CFArrayGetValueAtIndex(array: CFRef, index: isize) -> CFRef;
    fn CFDictionaryGetValue(dictionary: CFRef, key: CFRef) -> CFRef;
    fn CFNumberGetValue(number: CFRef, the_type: isize, value: *mut c_void) -> u8;
    fn CFRelease(cf: CFRef);
}

#[link(name = "CoreGraphics", kind = "framework")]
extern "C" {
    fn CGWindowListCopyWindowInfo(option: u32, relative_to: u32) -> CFRef;
    fn CGRectMakeWithDictionaryRepresentation(dictionary: CFRef, rect: *mut Rect) -> u8;
    fn CGGetActiveDisplayList(
        max: u32,
        displays: *mut u32,
        count: *mut u32,
    ) -> i32;
    fn CGDisplayBounds(display: u32) -> Rect;
    fn CGEventSourceSecondsSinceLastEventType(state: i32, event_type: u32) -> f64;
}

#[link(name = "AudioToolbox", kind = "framework")]
extern "C" {
    fn AudioServicesPlaySystemSound(sound: u32);
}

/// `kCGWindowListOptionOnScreenOnly | kCGWindowListExcludeDesktopElements`:
/// only windows in the current Space, and never the desktop picture itself.
const ON_SCREEN_ONLY: u32 = 1 | (1 << 4);
/// `kCGNullWindowID`: no window to list relative to.
const EVERY_WINDOW: u32 = 0;
/// `kCFNumberSInt64Type`.
const SINT64: isize = 4;
/// Ordinary application windows live on layer 0; overlays (Spotlight, our own
/// cards) sit above it.
const APP_LAYER: i64 = 0;
/// `kCGEventSourceStateHIDSystemState`, `kCGAnyInputEventType`.
const HID_SYSTEM_STATE: i32 = 1;
const ANY_INPUT_EVENT: u32 = u32::MAX;
/// `kSystemSoundID_UserPreferredAlert`: the same sound `NSSound.beep()` plays.
const USER_PREFERRED_ALERT: u32 = 1;

/// True when a window covers a display completely. Two points of slack absorb
/// the rounding differences between points and pixels on scaled displays.
fn covers(window: Rect, display: Rect) -> bool {
    const SLACK: f64 = 2.0;
    window.x <= display.x + SLACK
        && window.y <= display.y + SLACK
        && window.x + window.width >= display.x + display.width - SLACK
        && window.y + window.height >= display.y + display.height - SLACK
}

/// Layer and bounds of one entry in a `CGWindowListCopyWindowInfo` array.
///
/// # Safety
/// `index` must be inside `list`, and `list` must come from that call.
unsafe fn window_info(list: CFRef, index: isize) -> Option<(i64, Rect)> {
    let window = CFArrayGetValueAtIndex(list, index);
    let layer = CFDictionaryGetValue(window, kCGWindowLayer);
    if layer.is_null() {
        return None;
    }
    let mut layer_value: i64 = 0;
    if CFNumberGetValue(layer, SINT64, (&mut layer_value as *mut i64).cast()) == 0 {
        return None;
    }
    let bounds = CFDictionaryGetValue(window, kCGWindowBounds);
    let mut rect = Rect { x: 0.0, y: 0.0, width: 0.0, height: 0.0 };
    if CGRectMakeWithDictionaryRepresentation(bounds, &mut rect) == 0 {
        return None;
    }
    Some((layer_value, rect))
}

/// Does any application window cover a display? A pure walk over the facts,
/// so the decision is unit-testable without a window server.
fn any_fullscreen(
    len: usize,
    mut info: impl FnMut(usize) -> Option<(i64, Rect)>,
    displays: &[Rect],
) -> bool {
    (0..len).any(|i| {
        info(i)
            .filter(|(layer, _)| *layer == APP_LAYER)
            .is_some_and(|(_, rect)| displays.iter().any(|d| covers(rect, *d)))
    })
}

fn active_displays() -> Vec<Rect> {
    let mut ids = [0u32; 16];
    let mut count = 0u32;
    // SAFETY: the array outlives the call and `count` is a valid stack slot.
    if unsafe { CGGetActiveDisplayList(ids.len() as u32, ids.as_mut_ptr(), &mut count) } != 0 {
        return Vec::new();
    }
    // SAFETY: every id returned by CGGetActiveDisplayList is valid.
    ids[..(count as usize).min(ids.len())]
        .iter()
        .map(|&id| unsafe { CGDisplayBounds(id) })
        .collect()
}

impl Platform for MacPlatform {
    fn shell_suppressed(&self) -> bool {
        // A full-screen app owns its own Space, so "on screen" means "on the
        // Space the user is looking at"; there its window is exactly one display.
        let displays = active_displays();
        if displays.is_empty() {
            return false;
        }
        // SAFETY: CoreFoundation calls with values taken from the same array.
        // SAFETY: CoreFoundation calls on the array returned by the call that
        // provides it; every index is below the count taken from that array.
        let found = unsafe {
            let list = CGWindowListCopyWindowInfo(ON_SCREEN_ONLY, EVERY_WINDOW);
            if list.is_null() {
                return false;
            }
            let found = any_fullscreen(CFArrayGetCount(list) as usize, |i| window_info(list, i as isize), &displays);
            CFRelease(list);
            found
        };
        found
    }

    /// Always false: Focus / Do Not Disturb has no public API on macOS and its
    /// database is protected. Quiet hours and Pause cover the need instead.
    fn focus_assist(&self) -> bool {
        false
    }

    fn idle_secs(&self) -> u64 {
        // SAFETY: pure query, no pointers.
        unsafe { CGEventSourceSecondsSinceLastEventType(HID_SYSTEM_STATE, ANY_INPUT_EVENT) }
            .max(0.0) as u64
    }

    fn local_minutes(&self) -> Option<u32> {
        let now = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .ok()?
            .as_secs() as libc::time_t;
        let mut tm: libc::tm = unsafe { std::mem::zeroed() };
        // SAFETY: localtime_r only writes into the struct we pass, and loads
        // the user's time zone itself on first use.
        if unsafe { libc::localtime_r(&now, &mut tm) }.is_null() {
            return None;
        }
        let (hour, minute) = (tm.tm_hour, tm.tm_min);
        if !(0..24).contains(&hour) || !(0..60).contains(&minute) {
            return None;
        }
        Some(hour as u32 * 60 + minute as u32)
    }

    fn beep(&self) {
        // SAFETY: no pointers, best-effort system sound.
        unsafe {
            AudioServicesPlaySystemSound(USER_PREFERRED_ALERT);
        }
    }

    /// Always false: matching a project means reading a window title, which
    /// macOS only exposes with Screen Recording access. Guessing wrong here
    /// would drop a card the user wanted, so we never claim a match.
    fn is_project_foreground(&self, _cwd: &str) -> bool {
        false
    }
}

#[cfg(test)]
mod tests {
    use super::{any_fullscreen, covers, Rect};
    use super::Platform;

    fn rect(x: f64, y: f64, width: f64, height: f64) -> Rect {
        Rect { x, y, width, height }
    }

    const SCREEN: Rect = Rect { x: 0.0, y: 0.0, width: 1440.0, height: 900.0 };

    #[test]
    fn only_a_window_covering_the_whole_display_counts() {
        assert!(covers(SCREEN, SCREEN));
        // Retina coordinates are still points, but allow a point of rounding.
        assert!(covers(rect(-1.0, -1.0, 1442.0, 902.0), SCREEN));
        // A zoomed window leaves the menu bar visible: not full screen.
        assert!(!covers(rect(0.0, 25.0, 1440.0, 875.0), SCREEN));
        assert!(!covers(rect(0.0, 0.0, 1000.0, 900.0), SCREEN));
    }

    #[test]
    fn overlays_and_other_displays_are_ignored() {
        let layer = |l: i64| Some((l, SCREEN));
        assert!(any_fullscreen(1, |_| layer(0), &[SCREEN]));
        // Our own cards, Spotlight: above the app layer.
        assert!(!any_fullscreen(1, |_| layer(5), &[SCREEN]));
        // Full screen on a display that is no longer attached.
        assert!(!any_fullscreen(1, |_| layer(0), &[rect(1440.0, 0.0, 1920.0, 1080.0)]));
        assert!(!any_fullscreen(0, |_| unreachable!(), &[SCREEN]));
        // A window whose layer or bounds cannot be read is skipped, not guessed.
        assert!(!any_fullscreen(2, |_| None, &[SCREEN]));
        assert!(any_fullscreen(2, |i| if i == 0 { None } else { layer(0) }, &[SCREEN]));
    }

    #[test]
    fn queries_never_panic_and_stay_in_range() {
        let platform = super::MacPlatform;
        assert!(matches!(platform.local_minutes(), Some(m) if m < 24 * 60));
        // Quiet hours are local time, so this must agree with what the shell
        // thinks "now" is, in the user's own time zone.
        let date = std::process::Command::new("/bin/date")
            .arg("+%H %M")
            .output()
            .unwrap();
        let text = String::from_utf8_lossy(&date.stdout);
        let mut parts = text.split_whitespace().map(|p| p.parse::<u32>().unwrap());
        let (hour, minute) = (parts.next().unwrap(), parts.next().unwrap());
        let shell_minutes = hour * 60 + minute;
        let ours = platform.local_minutes().unwrap();
        let same_or_rolled_over = ours == shell_minutes || ours == (shell_minutes + 1) % (24 * 60);
        assert!(same_or_rolled_over, "we say {ours}, date says {shell_minutes}");
        assert!(!platform.focus_assist());
        assert!(!platform.is_project_foreground("/tmp"));
        let _ = platform.shell_suppressed();
    }
}
