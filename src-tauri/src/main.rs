#![cfg_attr(windows, windows_subsystem = "windows")]
//! Claudepop — a Claude Code notification surface with its own renderer.
//!
//! One binary, several modes. The hook path (`hook`) is dispatched before any
//! Tauri machinery is touched, so it costs a process start and nothing else.

mod config;
mod daemon;
mod enrich;
mod hook_mode;
mod install;
mod logging;
mod payload;
mod pipe;
mod platform;
mod rules;
mod spool;
mod tray;
mod win_style;
mod windows;

fn main() {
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
  claudepop status                  is the daemon running, anything spooled
",
        ver = env!("CARGO_PKG_VERSION")
    );
}

fn base_builder() -> tauri::Builder<tauri::Wry> {
    tauri::Builder::default()
        .manage(windows::Surfaces::default())
        .manage(daemon::Pending(std::sync::Mutex::new(Vec::new())))
        .invoke_handler(tauri::generate_handler![
            daemon::dismiss,
            daemon::panel_resize,
            daemon::focus_project,
            daemon::get_config,
            daemon::save_config,
            daemon::flush_pending,
            daemon::frontend_ready,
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
        tray::install(app.handle())?;
        if let Err(e) = daemon::run(app.handle().clone()) {
            crate::logline!("daemon failed to start: {e}");
        }
        Ok(())
    });

    if let Err(e) = builder.run(tauri::generate_context!()) {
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
        tray::install(app.handle())?;
        // Serve the pipe so the preview instance is complete, then show cards.
        if let Err(e) = daemon::run(app.handle().clone()) {
            eprintln!("claudepop: demo pipe failed: {e}");
        }
        daemon::demo_local(app.handle());
        Ok(())
    });

    if let Err(e) = builder.run(tauri::generate_context!()) {
        eprintln!("claudepop: fatal: {e}");
        std::process::exit(1);
    }
}

fn run_settings() {
    let builder = base_builder().setup(|app| {
        tray::install(app.handle())?;
        windows::open_settings(app.handle())?;
        Ok(())
    });

    if let Err(e) = builder.run(tauri::generate_context!()) {
        eprintln!("claudepop: fatal: {e}");
        std::process::exit(1);
    }
}
