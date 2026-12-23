//! Tray icon and menu.

use tauri::menu::{Menu, MenuItem, PredefinedMenuItem};
use tauri::tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent};
use tauri::AppHandle;

use crate::config::Config;
use crate::i18n::{self, Lang};

fn menu_for(app: &AppHandle, lang: Lang) -> tauri::Result<Menu<tauri::Wry>> {
    let s = i18n::strings(lang);
    let open = MenuItem::with_id(app, "open_settings", s.tray_settings, true, None::<&str>)?;
    let pause = MenuItem::with_id(app, "pause", s.tray_pause, true, None::<&str>)?;
    let resume = MenuItem::with_id(app, "resume", s.tray_resume, true, None::<&str>)?;
    let flush = MenuItem::with_id(app, "flush", s.tray_flush, true, None::<&str>)?;
    let quit = MenuItem::with_id(app, "quit", s.tray_quit, true, None::<&str>)?;
    let sep1 = PredefinedMenuItem::separator(app)?;
    let sep2 = PredefinedMenuItem::separator(app)?;

    Menu::with_items(
        app,
        &[&flush, &sep1, &open, &pause, &resume, &sep2, &quit],
    )
}

pub fn install(app: &AppHandle) -> tauri::Result<()> {
    if app.tray_by_id("main").is_some() {
        return Ok(());
    }

    let lang = Lang::from_config(&Config::load());
    let menu = menu_for(app, lang)?;

    TrayIconBuilder::with_id("main")
        .tooltip(i18n::strings(lang).tray_tooltip)
        .icon(app.default_window_icon().cloned().ok_or_else(|| {
            tauri::Error::from(std::io::Error::new(
                std::io::ErrorKind::NotFound,
                "no window icon bundled",
            ))
        })?)
        .menu(&menu)
        // Left click opens Settings; the menu belongs to right click.
        .show_menu_on_left_click(false)
        .on_tray_icon_event(|tray, event| {
            if let TrayIconEvent::Click {
                button: MouseButton::Left,
                button_state: MouseButtonState::Up,
                ..
            } = event
            {
                let _ = crate::windows::open_settings(tray.app_handle());
            }
        })
        .on_menu_event(|app, event| match event.id().as_ref() {
            "open_settings" => {
                let _ = crate::windows::open_settings(app);
            }
            "flush" => {
                let n = crate::daemon::flush_pending(app.clone());
                eprintln!("claudepop: flushed {n} pending");
            }
            "pause" => {
                let mut cfg = Config::load();
                let now = std::time::SystemTime::now()
                    .duration_since(std::time::UNIX_EPOCH)
                    .map(|d| d.as_millis() as u64)
                    .unwrap_or(0);
                cfg.paused_until_ms = now + 60 * 60 * 1000;
                let _ = crate::daemon::apply_config(app, &cfg);
            }
            "resume" => {
                let mut cfg = Config::load();
                cfg.paused_until_ms = 0;
                let _ = crate::daemon::apply_config(app, &cfg);
            }
            "quit" => {
                app.exit(0);
            }
            _ => {}
        })
        .build(app)?;

    Ok(())
}

/// Rebuild the menu after a language change. The tray IDs stay the same, so
/// handlers keep working.
pub fn refresh(app: &AppHandle) -> tauri::Result<()> {
    let Some(tray) = app.tray_by_id("main") else {
        return Ok(());
    };
    let lang = Lang::from_config(&Config::load());
    tray.set_menu(Some(menu_for(app, lang)?))?;
    tray.set_tooltip(Some(i18n::strings(lang).tray_tooltip))?;
    Ok(())
}
