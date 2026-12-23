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

/// A custom drag in progress: cursor position and window origin at begin.
#[derive(Debug, Clone, Copy)]
pub struct DragAnchor {
    pub cursor: (f64, f64),
    pub origin: (i32, i32),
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
    /// Active panel drag anchor, set while the user drags the panel.
    pub drag: Mutex<Option<DragAnchor>>,
}

impl Default for Surfaces {
    fn default() -> Self {
        Self {
            panel_count: Mutex::new(0),
            last_activity_ms: std::sync::atomic::AtomicU64::new(0),
            keys: Mutex::new(std::collections::HashMap::new()),
            backlog: Mutex::new(Vec::new()),
            drag: Mutex::new(None),
        }
    }
}

/// URL for a view, carrying the values the frontend needs before its first
/// paint. `get_ui`/`config-changed` supply the authoritative values later.
fn ui_url(view: &str) -> String {
    let config = Config::load();
    let lang = Lang::from_config(&config);
    format!(
        "index.html?view={view}&theme={}&lang={}&max_visible={}&opacity={}&font_scale={}",
        config.theme,
        lang.code(),
        config.max_visible,
        config.panel_opacity,
        config.font_scale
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

/// Keep a panel top-left inside the given work area.
fn clamp_to_work_area(
    x: i32,
    y: i32,
    width_px: u32,
    height_px: u32,
    work: &tauri::PhysicalRect<i32, u32>,
) -> (i32, i32) {
    let min_x = work.position.x;
    let min_y = work.position.y;
    let max_x = min_x + work.size.width as i32 - width_px as i32;
    let max_y = min_y + work.size.height as i32 - height_px as i32;
    (
        x.clamp(min_x, max_x.max(min_x)),
        y.clamp(min_y, max_y.max(min_y)),
    )
}

/// Grow or shrink the panel to hold `visible` cards plus the optional overflow
/// row. A dragged position (saved, or live while dragging) wins over the
/// configured corner.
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

    let config = Config::load();
    // Mid-drag layout (e.g. a new card arrives) must follow the pointer rather
    // than snap back to the last saved position.
    let drag_pos = {
        let state = app.state::<Surfaces>();
        let anchor = *state.drag.lock().unwrap_or_else(|p| p.into_inner());
        anchor.and_then(|a| {
            win.cursor_position().ok().map(|c| {
                (
                    a.origin.0 + (c.x - a.cursor.0).round() as i32,
                    a.origin.1 + (c.y - a.cursor.1).round() as i32,
                )
            })
        })
    };
    let custom = drag_pos.or(config.panel_pos.map(|p| (p[0], p[1])));

    if let Some(monitor) = win.current_monitor().ok().flatten() {
        // Work area excludes the taskbar, so a bottom-corner panel sits above it.
        let work = monitor.work_area();
        let screen = work.size;
        let origin = work.position;
        let margin = (EDGE_MARGIN * scale).round() as i32;
        // Never grow taller than the screen; the frontend scrolls the stack.
        let max_height = (screen.height as f64 / scale - 2.0 * EDGE_MARGIN).max(CARD_HEIGHT);
        height = height.min(max_height);
        // Round the height UP (plus one pixel of slack): rounding down even a
        // fraction leaves the content taller than the window, which makes the
        // stack show a scrollbar that then squeezes the cards into wrapping.
        let height_px = ((height * scale).ceil() as u32).saturating_add(1);
        win.set_size(PhysicalSize::new(width_px, height_px))?;

        let (x, y) = if let Some((cx, cy)) = custom {
            // Clamp against the monitor the saved point belongs to, so a panel
            // dragged to a secondary screen is not measured on the primary one.
            let target = app
                .monitor_from_point(cx as f64, cy as f64)
                .ok()
                .flatten()
                .unwrap_or(monitor);
            clamp_to_work_area(cx, cy, width_px, height_px, target.work_area())
        } else {
            let corner = config.panel_corner;
            let right = corner.ends_with("right");
            let left = corner.ends_with("left");
            let bottom = corner.starts_with("bottom");
            let x = if right {
                origin.x + screen.width as i32 - width_px as i32 - margin
            } else if left {
                origin.x + margin
            } else {
                origin.x + (screen.width as i32 - width_px as i32) / 2
            };
            let y = if bottom {
                origin.y + screen.height as i32 - height_px as i32 - margin
            } else {
                origin.y + margin
            };
            (x, y)
        };
        win.set_position(PhysicalPosition::new(x, y))?;
    } else {
        let height_px = ((height * scale).ceil() as u32).saturating_add(1);
        win.set_size(PhysicalSize::new(width_px, height_px))?;
    }
    Ok(())
}

/// Start a panel drag: remember the cursor and window origin.
pub fn panel_drag_begin(app: &AppHandle) -> bool {
    let Some(win) = app.get_webview_window("panel") else {
        return false;
    };
    let (Ok(cursor), Ok(pos)) = (win.cursor_position(), win.outer_position()) else {
        return false;
    };
    let state = app.state::<Surfaces>();
    *state.drag.lock().unwrap_or_else(|p| p.into_inner()) = Some(DragAnchor {
        cursor: (cursor.x, cursor.y),
        origin: (pos.x, pos.y),
    });
    true
}

/// Move the panel so the grabbed point follows the cursor.
pub fn panel_drag_update(app: &AppHandle) -> bool {
    let Some(win) = app.get_webview_window("panel") else {
        return false;
    };
    let anchor = {
        let state = app.state::<Surfaces>();
        let mut drag = state.drag.lock().unwrap_or_else(|p| p.into_inner());
        if drag.is_none() {
            // A move arrived before begin: anchor at the current moment so the
            // pair (cursor, origin) is always consistent.
            let (Ok(cursor), Ok(pos)) = (win.cursor_position(), win.outer_position()) else {
                return false;
            };
            *drag = Some(DragAnchor {
                cursor: (cursor.x, cursor.y),
                origin: (pos.x, pos.y),
            });
            return true;
        }
        *drag
    };
    let Some(anchor) = anchor else {
        return false;
    };
    let Ok(cursor) = win.cursor_position() else {
        return false;
    };
    let x = anchor.origin.0 + (cursor.x - anchor.cursor.0).round() as i32;
    let y = anchor.origin.1 + (cursor.y - anchor.cursor.1).round() as i32;
    win.set_position(PhysicalPosition::new(x, y)).is_ok()
}

/// Finish a drag and persist the panel position.
pub fn panel_drag_end(app: &AppHandle) -> bool {
    let anchor = {
        let state = app.state::<Surfaces>();
        let mut drag = state.drag.lock().unwrap_or_else(|p| p.into_inner());
        drag.take()
    };
    if anchor.is_none() {
        return false;
    }
    let Some(win) = app.get_webview_window("panel") else {
        return false;
    };
    let (Ok(pos), Ok(size)) = (win.outer_position(), win.outer_size()) else {
        return false;
    };
    let (x, y) = match win.current_monitor().ok().flatten() {
        Some(monitor) => clamp_to_work_area(pos.x, pos.y, size.width, size.height, monitor.work_area()),
        None => (pos.x, pos.y),
    };
    let _ = win.set_position(PhysicalPosition::new(x, y));
    let mut config = Config::load();
    config.panel_pos = Some([x, y]);
    if let Err(e) = config.save() {
        crate::logline!("saving panel position failed: {e}");
        return false;
    }
    true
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
    let w = WebviewWindowBuilder::new(app, "settings", WebviewUrl::App(url.into()))
        .title(i18n::strings(Lang::from_config(&config)).settings_title)
        .inner_size(760.0, 720.0)
        .min_inner_size(560.0, 480.0)
        .resizable(true)
        .build()?;
    // The focus guard hands focus back to the previous app whenever we become
    // active; ask for the settings window explicitly so it wins that race.
    let _ = w.set_focus();
    Ok(())
}

/// Hide a surface once its stack is empty.
pub fn conceal(app: &AppHandle, surface: Surface) {
    if let Some(w) = app.get_webview_window(surface_label(surface)) {
        let _ = w.hide();
    }
}
