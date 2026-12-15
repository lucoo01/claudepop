//! Window composition.
//!
//! Two windows, both created at runtime (tauri.conf.json declares none):
//!
//!   * `panel`  — a single continuous strip in a screen corner. Cards are
//!                stacked with **zero gap**, so the window rectangle is exactly
//!                the painted area and there are no transparent dead zones to
//!                swallow clicks. This is why no `ignore_cursor_events` and no
//!                global mouse hook are needed.
//!   * `alert`  — one centred card for events that block Claude.
//!
//! Both are no-activate: they never take focus from the editor.

use std::sync::Mutex;

use tauri::{
    AppHandle, Manager, PhysicalPosition, PhysicalSize, WebviewUrl, WebviewWindowBuilder,
};

use crate::config::Config;
use crate::i18n::{self, Lang};

/// Logical size of one card, in CSS pixels. The webview renders at this size;
/// the window is grown to fit the stack.
pub const CARD_WIDTH: f64 = 520.0;
pub const CARD_HEIGHT: f64 = 96.0;
/// Overflow row ("+N 更多") height.
pub const OVERFLOW_HEIGHT: f64 = 36.0;
/// Gap from the screen edge.
pub const EDGE_MARGIN: f64 = 24.0;

/// Which stack a notice belongs to.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Surface {
    Panel,
    Alert,
}

/// Window label for a surface. Shared with the daemon so both agree.
pub fn surface_label(surface: Surface) -> &'static str {
    match surface {
        Surface::Panel => "panel",
        Surface::Alert => "alert",
    }
}

/// Tauri state: what each surface is currently showing.
pub struct Surfaces {
    pub panel_count: Mutex<usize>,
    /// Epoch-millis of the last notice, for idle WebView teardown.
    pub last_activity_ms: std::sync::atomic::AtomicU64,
    /// dedupe key → (card id, surface) currently representing it. The surface
    /// is stored so a replacement updates the window the card already lives in,
    /// even if the config moved that kind of card to the other surface.
    pub keys: Mutex<std::collections::HashMap<String, (String, Surface)>>,
    /// Cards emitted before the webview registered its listener. Emitting into
    /// a webview that has not run its first script yet silently drops the
    /// event, so the first notice after a (re)create would vanish.
    pub backlog: Mutex<Vec<(String, String)>>, // (surface label, JSON payload)
}

impl Default for Surfaces {
    fn default() -> Self {
        Self {
            panel_count: Mutex::new(0),
            last_activity_ms: std::sync::atomic::AtomicU64::new(0),
            keys: Mutex::new(std::collections::HashMap::new()),
            backlog: Mutex::new(Vec::new()),
        }
    }
}

/// URL for a view, carrying the values the frontend needs before its first
/// paint. `get_ui`/`config-changed` supply the authoritative values later.
fn ui_url(view: &str) -> String {
    let config = Config::load();
    let lang = Lang::from_config(&config);
    format!(
        "index.html?view={view}&theme={}&lang={}&max_visible={}",
        config.theme,
        lang.code(),
        config.max_visible
    )
}

fn base_builder<'a>(
    app: &'a AppHandle,
    label: &'a str,
    url: &str,
) -> tauri::Result<WebviewWindowBuilder<'a, tauri::Wry, AppHandle>> {
    let mut b = WebviewWindowBuilder::new(app, label, WebviewUrl::App(url.into()))
        .title("Claudepop")
        .decorations(false)
        .transparent(true)
        .shadow(false)
        .always_on_top(true)
        .skip_taskbar(true)
        .resizable(false)
        .focused(false)
        .visible(false)
        // Never take focus: click-to-focus is opt-in per action button.
        .focusable(false)
        .inner_size(CARD_WIDTH, CARD_HEIGHT);

    // WS_EX_NOREDIRECTIONBITMAP removes the pre-WebView2 white flash that a
    // transparent window otherwise shows for a frame.
    #[cfg(windows)]
    {
        b = b.no_redirection_bitmap(true);
    }

    Ok(b)
}

fn ensure_panel(app: &AppHandle) -> tauri::Result<()> {
    if app.get_webview_window("panel").is_some() {
        return Ok(());
    }
    let url = ui_url("panel");
    let win = base_builder(app, "panel", &url)?.build()?;
    win.set_ignore_cursor_events(false)?;
    apply_no_activate(&win);
    // The window is created visible(false); it is shown once the frontend says
    // it is ready, so the first emitted card is never lost.
    Ok(())
}

fn ensure_alert(app: &AppHandle) -> tauri::Result<()> {
    if app.get_webview_window("alert").is_some() {
        return Ok(());
    }
    let url = ui_url("alert");
    let win = base_builder(app, "alert", &url)?.build()?;
    win.set_ignore_cursor_events(false)?;
    apply_no_activate(&win);
    Ok(())
}

/// Belt and braces on top of `focusable(false)`: set the extended styles
/// directly so the surface cannot take focus or show up in Alt+Tab.
fn apply_no_activate(win: &tauri::WebviewWindow) {
    #[cfg(windows)]
    {
        if let Ok(handle) = win.hwnd() {
            crate::win_style::make_no_activate(handle.0 as *mut std::ffi::c_void);
        }
    }
    #[cfg(not(windows))]
    {
        let _ = win;
    }
}

/// Grow or shrink the panel to hold `visible` cards plus the optional overflow
/// row. The configured corner decides which edge stays anchored.
pub fn layout_panel(
    app: &AppHandle,
    visible: usize,
    overflow: bool,
    measured_height: f64,
) -> tauri::Result<()> {
    let Some(win) = app.get_webview_window("panel") else {
        return Ok(());
    };
    let scale = win.scale_factor().unwrap_or(1.0);
    let width_px = (CARD_WIDTH * scale).round() as u32;
    // The frontend measures the real card stack (cards can be expanded). Fall
    // back to the fixed row math if it did not provide a height.
    let fallback = visible as f64 * CARD_HEIGHT
        + if overflow { OVERFLOW_HEIGHT } else { 0.0 };
    let mut height = if measured_height > 0.0 {
        measured_height
    } else {
        fallback
    };

    if let Some(monitor) = win.current_monitor().ok().flatten() {
        // Work area excludes the taskbar, so a bottom-corner panel sits above it.
        let work = monitor.work_area();
        let screen = work.size;
        let origin = work.position;
        let margin = (EDGE_MARGIN * scale).round() as i32;
        // Never grow taller than the screen; the frontend scrolls the stack.
        let max_height = (screen.height as f64 / scale - 2.0 * EDGE_MARGIN).max(CARD_HEIGHT);
        height = height.min(max_height);
        let height_px = (height * scale).round() as u32;
        win.set_size(PhysicalSize::new(width_px, height_px))?;

        let corner = Config::load().panel_corner;
        let right = corner.ends_with("right");
        let bottom = corner.starts_with("bottom");
        let x = if right {
            origin.x + screen.width as i32 - width_px as i32 - margin
        } else {
            origin.x + margin
        };
        let y = if bottom {
            origin.y + screen.height as i32 - height_px as i32 - margin
        } else {
            origin.y + margin
        };
        win.set_position(PhysicalPosition::new(x, y))?;
    } else {
        let height_px = (height * scale).round() as u32;
        win.set_size(PhysicalSize::new(width_px, height_px))?;
    }
    Ok(())
}

/// Centre the alert card on its monitor.
pub fn layout_alert(app: &AppHandle) -> tauri::Result<()> {
    resize_alert(app, CARD_HEIGHT * 1.6)
}

/// Grow the alert window to the card's measured height and keep it centred.
/// The frontend measures after rendering, so long bodies and action buttons
/// are never clipped.
pub fn resize_alert(app: &AppHandle, height: f64) -> tauri::Result<()> {
    let Some(win) = app.get_webview_window("alert") else {
        return Ok(());
    };
    let scale = win.scale_factor().unwrap_or(1.0);
    let width_px = (CARD_WIDTH * scale).round() as u32;
    let height_px = (height * scale).round() as u32;
    win.set_size(PhysicalSize::new(width_px, height_px))?;

    if let Some(monitor) = win.current_monitor().ok().flatten() {
        let work = monitor.work_area();
        let screen = work.size;
        let origin = work.position;
        let x = origin.x + (screen.width as i32 - width_px as i32) / 2;
        let y = origin.y + (screen.height as i32 - height_px as i32) / 2;
        win.set_position(PhysicalPosition::new(x, y))?;
    }
    Ok(())
}

/// Show a surface without activating it.
///
/// If the webview for this surface does not exist yet, it is created and left
/// hidden: `reveal` returns `Ok(false)`, and the caller must queue its payload
/// until `frontend_ready` fires.
pub fn reveal(app: &AppHandle, surface: Surface) -> tauri::Result<bool> {
    let label = surface_label(surface);
    let existed = app.get_webview_window(label).is_some();
    match surface {
        Surface::Panel => ensure_panel(app)?,
        Surface::Alert => ensure_alert(app)?,
    }
    if existed {
        if let Some(w) = app.get_webview_window(label) {
            w.show()?;
        }
    }
    Ok(existed)
}

/// Show + position a surface that is already created.
///
/// `show()` immediately after building the window can be lost: the webview has
/// not attached to the HWND yet, so the window is shown then re-hidden by the
/// ongoing initialization. Retrying on later event-loop turns (rather than
/// once) makes it reliable, and costs nothing when the first call works.
pub fn show_ready(app: &AppHandle, surface: Surface) {
    let label = surface_label(surface).to_string();
    // Common case: already visible, so do not spawn a retry thread.
    if let Some(w) = app.get_webview_window(&label) {
        if w.is_visible().unwrap_or(false) {
            return;
        }
    }
    let app = app.clone();
    // A short bounded retry: 6 attempts over ~600 ms is far longer than webview
    // init ever takes, and stops as soon as the window is actually visible.
    // Geometry is NOT touched here — the frontend owns it via `panel_resize`.
    std::thread::spawn(move || {
        for attempt in 0..6 {
            std::thread::sleep(std::time::Duration::from_millis(100));
            let Some(w) = app.get_webview_window(&label) else {
                return;
            };
            let shown = w.show().is_ok() && w.is_visible().unwrap_or(false);
            if shown {
                return;
            }
            if attempt == 5 {
                crate::logline!("{label}: show still not visible after 6 attempts");
            }
        }
    });
}

/// The settings window is a normal, focusable window — it is only opened by an
/// explicit user action.
pub fn open_settings(app: &AppHandle) -> tauri::Result<()> {
    if let Some(w) = app.get_webview_window("settings") {
        w.show()?;
        let _ = w.set_focus();
        return Ok(());
    }
    let url = ui_url("settings");
    let config = Config::load();
    WebviewWindowBuilder::new(app, "settings", WebviewUrl::App(url.into()))
        .title(i18n::strings(Lang::from_config(&config)).settings_title)
        .inner_size(760.0, 720.0)
        .min_inner_size(560.0, 480.0)
        .resizable(true)
        .build()?;
    Ok(())
}

/// Hide a surface once its stack is empty.
pub fn conceal(app: &AppHandle, surface: Surface) {
    if let Some(w) = app.get_webview_window(surface_label(surface)) {
        let _ = w.hide();
    }
}
