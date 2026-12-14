//! Platform facts the rules engine needs.
//!
//! One trait, one implementation per OS. V1 implements Windows; macOS and Linux
//! return the permissive defaults so the daemon still behaves sensibly there
//! once they are built, without pretending to detect anything.

pub trait Platform: Send + Sync {
    /// Fullscreen app, presentation mode, or shell busy → do not interrupt.
    fn shell_suppressed(&self) -> bool;
    /// Focus assist / do-not-disturb / quiet time.
    fn focus_assist(&self) -> bool;
    /// Seconds since the last user input.
    fn idle_secs(&self) -> u64;
    /// Bring the editor for `cwd` to the front.
    fn focus_project(&self, cwd: &str) -> bool;
    /// Whether `cwd`'s editor window is currently foreground.
    fn is_project_foreground(&self, cwd: &str) -> bool;
    /// Minutes since local midnight, when the platform can tell.
    fn local_minutes(&self) -> Option<u32>;
    /// A short non-blocking system sound, used for action cards.
    fn beep(&self);
}

#[cfg(windows)]
mod windows;
#[cfg(windows)]
pub use windows::WindowsPlatform as Current;

#[cfg(target_os = "macos")]
mod other;
#[cfg(target_os = "macos")]
pub use other::UnsupportedPlatform as Current;

#[cfg(all(not(windows), not(target_os = "macos")))]
mod other;
#[cfg(all(not(windows), not(target_os = "macos")))]
pub use other::UnsupportedPlatform as Current;

pub fn current() -> &'static dyn Platform {
    &Current
}

#[cfg(not(windows))]
mod other {
    use super::Platform;

    /// Placeholder for platforms whose integration slice has not landed.
    /// Returning the permissive answers keeps the daemon functional: cards
    /// still appear, we simply never claim to know the shell state.
    pub struct UnsupportedPlatform;

    impl Platform for UnsupportedPlatform {
        fn shell_suppressed(&self) -> bool {
            false
        }
        fn focus_assist(&self) -> bool {
            false
        }
        fn idle_secs(&self) -> u64 {
            u64::MAX / 2
        }
        fn focus_project(&self, _cwd: &str) -> bool {
            false
        }
        fn is_project_foreground(&self, _cwd: &str) -> bool {
            false
        }
        fn local_minutes(&self) -> Option<u32> {
            None
        }
        fn beep(&self) {}
    }
}
