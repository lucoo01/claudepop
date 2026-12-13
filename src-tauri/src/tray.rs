//! Tray icon and menu.

use tauri::menu::{Menu, MenuItem, PredefinedMenuItem};
use tauri::tray::TrayIconBuilder;
use tauri::AppHandle;

pub fn install(app: &AppHandle) -> tauri::Result<()> {
    if app.tray_by_id("main").is_some() {
        return Ok(());
    }

    let open = MenuItem::with_id(app, "open_settings", "设置…", true, None::<&str>)?;
    let demo = MenuItem::with_id(app, "demo", "预览卡片", true, None::<&str>)?;
    let pause = MenuItem::with_id(app, "pause", "暂停通知 1 小时", true, None::<&str>)?;
    let resume = MenuItem::with_id(app, "resume", "恢复通知", true, None::<&str>)?;
    let flush = MenuItem::with_id(app, "flush", "显示待处理", true, None::<&str>)?;
    let quit = MenuItem::with_id(app, "quit", "退出", true, None::<&str>)?;
    let sep1 = PredefinedMenuItem::separator(app)?;
    let sep2 = PredefinedMenuItem::separator(app)?;

    let menu = Menu::with_items(
        app,
        &[&demo, &flush, &sep1, &open, &pause, &resume, &sep2, &quit],
    )?;

    TrayIconBuilder::with_id("main")
        .tooltip("Claudepop — Claude Code 通知")
        .icon(app.default_window_icon().cloned().ok_or_else(|| {
            tauri::Error::from(std::io::Error::new(
                std::io::ErrorKind::NotFound,
                "no window icon bundled",
            ))
        })?)
        .menu(&menu)
        .show_menu_on_left_click(true)
        .on_menu_event(|app, event| match event.id().as_ref() {
            "open_settings" => {
                let _ = crate::windows::open_settings(app);
            }
            "demo" => crate::daemon::demo_local(app),
            "flush" => {
                let n = crate::daemon::flush_pending(app.clone());
                eprintln!("claudepop: flushed {n} pending");
            }
            "pause" => {
                let mut cfg = crate::config::Config::load();
                let now = std::time::SystemTime::now()
                    .duration_since(std::time::UNIX_EPOCH)
                    .map(|d| d.as_millis() as u64)
                    .unwrap_or(0);
                cfg.paused_until_ms = now + 60 * 60 * 1000;
                let _ = cfg.save();
            }
            "resume" => {
                let mut cfg = crate::config::Config::load();
                cfg.paused_until_ms = 0;
                let _ = cfg.save();
            }
            "quit" => {
                app.exit(0);
            }
            _ => {}
        })
        .build(app)?;

    Ok(())
}
