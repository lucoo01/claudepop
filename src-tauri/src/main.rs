#![cfg_attr(windows, windows_subsystem = "windows")]
//! Claudepop — a Claude Code notification surface with its own renderer.
//!
//! One binary, several modes. The hook path (`hook`) is dispatched before any
//! Tauri machinery is touched, so it costs a process start and nothing else.

mod activation;
mod autostart;
mod config;
mod daemon;
mod enrich;
mod history;
mod hook_mode;
mod i18n;
mod install;
mod logging;
mod payload;
mod pipe;
mod platform;
mod rules;
mod spool;
mod tray;
mod update;
mod webhook;
mod win_style;
mod windows;

#[cfg(windows)]
mod console {
    //! Make output reach the terminal the user ran us from.
    //!
    //! The binary is a GUI-subsystem app (`windows_subsystem = "windows"`) so the
    //! hook path never flashes a console window. The cost: when the user runs
    //! `claudepop install` from a shell, Windows does not give us a console, so
    //! `println!` goes nowhere useful and the console keeps its legacy code page.
    //! Attaching to the parent console and switching it to UTF-8 fixes both.

    use std::ffi::c_void;

    #[link(name = "kernel32")]
    extern "system" {
        fn AttachConsole(pid: u32) -> i32;
        fn SetConsoleOutputCP(cp: u32) -> i32;
        fn SetConsoleCP(cp: u32) -> i32;
        fn GetConsoleOutputCP() -> u32;
        fn GetStdHandle(which: u32) -> *mut c_void;
        fn SetStdHandle(which: u32, handle: *mut c_void) -> i32;
        fn CreateFileW(
            name: *const u16,
            access: u32,
            share: u32,
            sa: *mut c_void,
            disposition: u32,
            flags: u32,
            template: *mut c_void,
        ) -> *mut c_void;
    }

    const ATTACH_PARENT_PROCESS: u32 = 0xFFFF_FFFF;
    const CP_UTF8: u32 = 65001;
    const STD_OUTPUT_HANDLE: u32 = 0xFFFF_FFF5; // -11
    const STD_ERROR_HANDLE: u32 = 0xFFFF_FFF4; // -12
    const GENERIC_WRITE: u32 = 0x4000_0000;
    const FILE_SHARE_READ: u32 = 1;
    const FILE_SHARE_WRITE: u32 = 2;
    const OPEN_EXISTING: u32 = 3;
    const INVALID_HANDLE: isize = -1;

    pub fn utf8_output() {
        // SAFETY: console/file APIs with static, well-formed arguments; the
        // returned handles are only compared, never dereferenced in Rust.
        unsafe {
            // Read the inherited stdout first. If the caller already gave us a
            // usable handle (a shell pipeline, PowerShell's `&` redirection),
            // keep it: replacing it with CONOUT$ would send our output to the
            // wrong destination and garble whatever the parent is capturing.
            let existing = GetStdHandle(STD_OUTPUT_HANDLE);
            let have_valid_stdout = !existing.is_null() && existing as isize != INVALID_HANDLE;

            if !have_valid_stdout {
                // Launched with no console at all (Explorer / detached): try
                // the parent's, and only then re-open stdout onto it.
                if AttachConsole(ATTACH_PARENT_PROCESS) == 0 {
                    return;
                }
                let conout: Vec<u16> = "CONOUT$\0".encode_utf16().collect();
                for which in [STD_OUTPUT_HANDLE, STD_ERROR_HANDLE] {
                    let h = CreateFileW(
                        conout.as_ptr(),
                        GENERIC_WRITE,
                        FILE_SHARE_READ | FILE_SHARE_WRITE,
                        std::ptr::null_mut(),
                        OPEN_EXISTING,
                        0,
                        std::ptr::null_mut(),
                    );
                    if h as isize != INVALID_HANDLE && !h.is_null() {
                        // SAFETY: forwarding a handle we just created.
                        SetStdHandle(which, h);
                    }
                }
            }

            // UTF-8 so Chinese output is readable. Setting the code page is
            // harmless when the destination is a pipe rather than a console.
            if GetConsoleOutputCP() != CP_UTF8 {
                SetConsoleOutputCP(CP_UTF8);
                SetConsoleCP(CP_UTF8);
            }
        }
    }
}

#[cfg(not(windows))]
mod console {
    pub fn utf8_output() {}
}

fn main() {
    console::utf8_output();

    let args: Vec<String> = std::env::args().skip(1).collect();
    let first = args.first().map(String::as_str);

    match first {
        // ---- hot path: must never initialize Tauri, must never fail ----
        Some("hook") => {
            let event = flag_value(&args, "--event");
            let print = args.iter().any(|a| a == "--print");
            let raw = hook_mode::read_stdin();
            let outcome = hook_mode::handle(event.as_deref(), &raw);
            if print {
                match outcome {
                    Some((delivered, id)) => {
                        eprintln!(
                            "claudepop: {} {}",
                            if delivered { "delivered" } else { "spooled" },
                            id
                        );
                    }
                    None => eprintln!("claudepop: ignored"),
                }
            }
            // A hook that returns non-zero can block Claude's tool call or
            // surface as an error. Always succeed.
            std::process::exit(0);
        }

        // ---- one-shot administrative commands ----
        Some("install") => exit_with(report(install::run_install())),
        Some("uninstall") => exit_with(report(install::run_uninstall())),
        Some("autostart") => exit_with(report(autostart::run(args.get(1).map(String::as_str)))),
        Some("status") => {
            let running = pipe::is_running();
            let spooled = spool::drain_preview();
            println!(
                "daemon: {}\nspooled: {}\nversion: {}",
                if running { "running" } else { "not running" },
                spooled,
                env!("CARGO_PKG_VERSION")
            );
            std::process::exit(0);
        }

        // ---- daemon / GUI ----
        Some("daemon") => run_daemon(),
        Some("demo") => run_demo(),
        Some("--settings") | Some("settings") => run_settings(),
        // Internal helper spawned by an update: replace the exe and restart.
        Some("apply-update") => update::apply_update_from_args(&args[1..]),
        Some("--help") | Some("-h") | None => {
            print_help();
            std::process::exit(0);
        }
        _ => run_daemon(),
    }
}

fn flag_value(args: &[String], flag: &str) -> Option<String> {
    let idx = args.iter().position(|a| a == flag)?;
    args.get(idx + 1).cloned()
}

fn report(result: anyhow::Result<String>) -> i32 {
    match result {
        Ok(msg) => {
            println!("{msg}");
            0
        }
        Err(e) => {
            eprintln!("claudepop: {e}");
            1
        }
    }
}

fn exit_with(code: i32) -> ! {
    std::process::exit(code)
}

fn print_help() {
    println!(
        "\
claudepop {ver}

USAGE:
  claudepop hook [--event <NAME>]   stdin → daemon (used by Claude Code hooks)
  claudepop                         start the daemon (tray + notifications)
  claudepop daemon                  same as above, explicit
  claudepop demo                    show sample cards to tune appearance
  claudepop --settings              open the settings window
  claudepop install                 add hooks to ~/.claude/settings.json
  claudepop uninstall               remove our hooks and old notifiers' hooks
  claudepop autostart on|off        start the daemon at login (used by install scripts)
  claudepop status                  is the daemon running, anything spooled
",
        ver = env!("CARGO_PKG_VERSION")
    );
}

/// A tray app: no Dock icon, no menu bar, and no window of ours may leave the
/// editor without its keyboard.
///
/// Called from every entry point, because `Builder::setup` keeps only the last
/// hook: a second `.setup(..)` silently replaces the first.
fn start_as_tray_app(app: &mut tauri::App) {
    // Without this the daemon takes the menu bar over the moment it starts.
    #[cfg(target_os = "macos")]
    app.set_activation_policy(tauri::ActivationPolicy::Accessory);
    activation::spawn_guard(app.handle().clone());
}

/// Evaluated once: on macOS a `cargo test` / plain `cargo build` embeds an
/// Info.plist per call, and a second one is a duplicate symbol.
fn context() -> tauri::Context<tauri::Wry> {
    tauri::generate_context!()
}

fn base_builder() -> tauri::Builder<tauri::Wry> {
    tauri::Builder::default()
        .manage(windows::Surfaces::default())
        .manage(daemon::Pending(std::sync::Mutex::new(Vec::new())))
        .manage(update::UpdateState::default())
        .invoke_handler(tauri::generate_handler![
            daemon::dismiss,
            daemon::restore_dedupe,
            daemon::alert_resize,
            daemon::panel_resize,
            daemon::panel_drag_begin,
            daemon::panel_drag_update,
            daemon::panel_drag_end,
            daemon::get_config,
            daemon::save_config,
            history::get_history,
            history::clear_history,
            daemon::flush_pending,
            daemon::frontend_ready,
            daemon::get_ui,
            daemon::reset_config,
            daemon::get_autostart,
            daemon::set_autostart,
            daemon::open_settings,
            daemon::test_webhook,
            update::check_update,
            update::get_update_status,
            update::install_update,
        ])
}

fn run_daemon() {
    // Single instance: the socket name is the lock. Starting a second daemon
    // would silently shadow the first one's pipe.
    if daemon::exit_if_already_running() {
        println!("claudepop: 守护进程已在运行。");
        std::process::exit(0);
    }

    crate::logline!("daemon starting, log at {}", logging::path_display());

    let builder = base_builder().setup(|app| {
        start_as_tray_app(app);
        tray::install(app.handle())?;
        if let Err(e) = daemon::run(app.handle().clone()) {
            crate::logline!("daemon failed to start: {e}");
        }
        Ok(())
    });

    if let Err(e) = builder.run(context()) {
        crate::logline!("fatal: {e}");
        std::process::exit(1);
    }
}

/// Show preview cards. Routes through the running daemon when there is one, and
/// otherwise starts a short-lived instance whose only job is the preview.
fn run_demo() {
    if daemon::exit_if_already_running() {
        // A daemon owns the socket: hand it the samples and exit immediately.
        daemon::forward_demo_to_daemon();
        std::process::exit(0);
    }

    let builder = base_builder().setup(|app| {
        start_as_tray_app(app);
        tray::install(app.handle())?;
        // Serve the pipe so the preview instance is complete, then show cards.
        if let Err(e) = daemon::run(app.handle().clone()) {
            eprintln!("claudepop: demo pipe failed: {e}");
        }
        daemon::demo_local(app.handle());
        Ok(())
    });

    if let Err(e) = builder.run(context()) {
        eprintln!("claudepop: fatal: {e}");
        std::process::exit(1);
    }
}

fn run_settings() {
    let builder = base_builder().setup(|app| {
        start_as_tray_app(app);
        tray::install(app.handle())?;
        windows::open_settings(app.handle())?;
        Ok(())
    });

    if let Err(e) = builder.run(context()) {
        eprintln!("claudepop: fatal: {e}");
        std::process::exit(1);
    }
}
