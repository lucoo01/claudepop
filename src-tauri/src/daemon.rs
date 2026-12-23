//! Daemon: wires the pipe, rules, enrichment and windows together.
//!
//! Message flow:
//!   parse frame → enrich into a Card → run rules → emit to the right window
//!
//! The daemon owns no timers for card expiry: the frontend does, and reports
//! back via `dismiss`. That keeps the daemon from accumulating a timer per card
//! and keeps dismissal logic where the animation lives.

use std::sync::atomic::Ordering;
use std::sync::Mutex;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use serde::{Deserialize, Serialize};
use tauri::{AppHandle, Emitter, Manager};

use crate::config::Config;
use crate::enrich::Card;
use crate::i18n::{self, Lang};
use crate::payload::Notice;
use crate::platform;
use crate::rules::{self, Decision, Env, Urgency};
use crate::{pipe, spool, webhook, windows};

/// What the frontend receives for one card.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CardView {
    pub id: String,
    /// Session+kind key used by the daemon's replace-on-duplicate logic.
    pub dedupe_key: String,
    pub title: String,
    pub body: String,
    pub subtitle: String,
    pub urgency: String,
    pub project: String,
    pub cwd: String,
    pub ttl_ms: u64,
    pub actions: Vec<Action>,
    /// What clicking the card does: `focus` (default) or `settings`.
    pub click_action: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Action {
    pub id: String,
    pub label: String,
}

fn now_ms() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis() as u64)
        .unwrap_or(0)
}

fn build_env(config: &Config, notice: &Notice) -> Env {
    let plat = platform::current();
    let respect = config.respect_shell_state;
    Env {
        suppressed_by_shell: respect && plat.shell_suppressed(),
        focus_assist: respect && plat.focus_assist(),
        project_foreground: plat.is_project_foreground(&notice.cwd),
        idle_secs: plat.idle_secs(),
        muted_project: config.is_muted(&notice.project),
        paused_until_ms: config.paused_until_ms,
        quiet_hours: config.in_quiet_hours(plat.local_minutes()),
        info_center: config.info_position == "center",
        action_center: config.action_center,
        foreground_delay_ms: config.foreground_delay_ms,
        now_ms: now_ms(),
    }
}

fn to_view(notice: &Notice, card: Card, config: &Config, lang: Lang) -> CardView {
    let strings = i18n::strings(lang);
    let actions = match card.urgency {
        Urgency::Action => vec![
            Action {
                id: "focus".to_string(),
                label: strings.action_focus.to_string(),
            },
            Action {
                id: "dismiss".to_string(),
                label: strings.action_dismiss.to_string(),
            },
        ],
        // Corner info cards are clickable as a whole and ignore actions. When
        // an info card is centred, this gives it a visible dismiss button.
        Urgency::Info => vec![Action {
            id: "dismiss".to_string(),
            label: strings.action_dismiss.to_string(),
        }],
    };
    let ttl_ms = match card.urgency {
        Urgency::Info => config.info_ttl_ms,
        // Action cards stay until the user acts. The centred alert already
        // ignores TTL; the corner panel must too (0 = no timer).
        Urgency::Action => 0,
    };
    CardView {
        id: notice.id.clone(),
        dedupe_key: rules::dedupe_key(notice),
        title: card.title,
        body: card.body,
        subtitle: card.subtitle,
        urgency: card.urgency.as_str().to_string(),
        project: card.project,
        cwd: notice.cwd.clone(),
        ttl_ms,
        actions,
        click_action: "focus".to_string(),
    }
}

/// Corner card announcing a newer release. Clicking it opens Settings, where
/// the update can be installed with one button. Returns false when suppressed
/// by do-not-disturb rules so the caller retries later.
pub fn show_update_available(app: &AppHandle, info: &crate::update::UpdateInfo) -> bool {
    let config = Config::load();
    let plat = platform::current();
    if now_ms() < config.paused_until_ms
        || config.in_quiet_hours(plat.local_minutes())
        || (config.respect_shell_state && (plat.shell_suppressed() || plat.focus_assist()))
    {
        return false;
    }
    let lang = Lang::from_config(&config);
    let s = i18n::strings(lang);
    let body = s
        .update_body
        .replace("{latest}", &info.latest)
        .replace("{current}", &info.current);
    let card = CardView {
        id: format!("update-{}-{}", info.latest, now_ms()),
        dedupe_key: format!("update:{}", info.latest),
        title: s.update_title.to_string(),
        body,
        subtitle: s.update_subtitle.to_string(),
        urgency: "info".to_string(),
        project: "Claudepop".to_string(),
        cwd: String::new(),
        ttl_ms: 12_000,
        actions: vec![Action {
            id: "dismiss".to_string(),
            label: s.action_dismiss.to_string(),
        }],
        click_action: "settings".to_string(),
    };
    show(app, windows::Surface::Panel, card);
    true
}

/// Queue of notices deferred by the rules engine, shown when the shell quiets.
/// The key is the same session+kind used for on-screen dedupe, so a session
/// that prompts repeatedly during quiet hours keeps only the newest card.
pub struct Pending(pub Mutex<Vec<(String, CardView)>>);

/// Handle one notice end to end. No reply is produced: the hook has already
/// exited by the time a card is rendered (see `pipe::serve`).
pub fn handle_notice(app: &AppHandle, notice: Notice) {
    let config = Config::load();
    let lang = Lang::from_config(&config);
    let env = build_env(&config, &notice);
    let decision = rules::decide(&notice, &env);
    app.state::<windows::Surfaces>()
        .last_activity_ms
        .store(now_ms(), Ordering::Relaxed);
    crate::logline!(
        "notice event={} nt={} project={} urgency={:?} -> {:?} (fg={} idle={}s suppressed={})",
        notice.event,
        notice.notification_type,
        notice.project,
        rules::urgency_of(&notice),
        decision,
        env.project_foreground,
        env.idle_secs,
        env.suppressed_by_shell || env.focus_assist
    );

    match decision {
        Decision::Drop => {}
        Decision::Defer => {
            let card = to_view(
                &notice,
                crate::enrich::render(&notice, lang),
                &config,
                lang,
            );
            let key = rules::dedupe_key(&notice);
            let pending = app.state::<Pending>();
            let mut q = pending.0.lock().unwrap_or_else(|p| p.into_inner());
            if let Some(existing) = q.iter_mut().find(|(k, _)| *k == key) {
                existing.1 = card;
            } else if q.len() < 50 {
                // Bound the queue: a week of fullscreen must not eat memory.
                q.push((key, card));
            }
        }
        decision => {
            let card = to_view(
                &notice,
                crate::enrich::render(&notice, lang),
                &config,
                lang,
            );
            let surface = match decision {
                Decision::ShowCenter => windows::Surface::Alert,
                _ => windows::Surface::Panel,
            };

            // Same session + same kind already on screen: update that card in
            // place instead of growing the stack. Otherwise a session that
            // prompts twice shows two near-identical cards.
            let key = rules::dedupe_key(&notice);
            let previous = {
                let state = app.state::<windows::Surfaces>();
                let mut keys = state.keys.lock().unwrap_or_else(|p| p.into_inner());
                keys.insert(key, (card.id.clone(), surface))
            };

            match previous {
                // Update the window the card already lives in, even if the
                // config changed which surface this kind uses. Otherwise the
                // old card would stay on the other surface until dismissed.
                Some((old_id, old_surface)) => replace(app, old_surface, &old_id, card),
                None => {
                    // Beep only for a new card, not for an in-place update.
                    if card.urgency == "action" && config.sound {
                        platform::current().beep();
                    }
                    forward_webhooks(&config, &card);
                    show(app, surface, card);
                }
            }
        }
    }
}

/// Emit a card that replaces an existing one on the same surface. The window
/// count does not change, so the panel is not resized.
fn replace(app: &AppHandle, surface: windows::Surface, old_id: &str, card: CardView) {
    let label = match surface {
        windows::Surface::Panel => "panel",
        windows::Surface::Alert => "alert",
    };
    let _ = app.emit_to(label, "replace", serde_json::json!({
        "id": old_id,
        "card": card,
    }));
    // If this key was dismissed a moment ago and the window is already hidden,
    // a bare emit would update an invisible window. Make sure it is shown.
    windows::show_ready(app, surface);
}

/// Mirror a newly shown card to the configured Feishu / WeCom bots.
///
/// Only called for cards that actually appear: dropped, deferred, muted or
/// paused notices are never forwarded. Demo cards are skipped so `claudepop
/// demo` cannot post into a real group.
fn forward_webhooks(config: &Config, card: &CardView) {
    if card.id.starts_with("demo-") {
        return;
    }
    webhook::forward(
        config,
        &webhook::Summary {
            project: card.project.clone(),
            cwd: card.cwd.clone(),
            title: card.title.clone(),
            body: card.body.clone(),
        },
    );
}

/// Deliver a card to a surface that is known to be ready.
fn show(app: &AppHandle, surface: windows::Surface, card: CardView) {
    let id = card.id.clone();
    let label = surface_label(surface);

    // `reveal` creates the webview on first use, but a fresh webview has not
    // run its script yet, so an emit right now would be dropped. Queue instead
    // and let `frontend_ready` replay it.
    let ready = match windows::reveal(app, surface) {
        Ok(ready) => ready,
        Err(e) => {
            crate::logline!("reveal failed for {id} on {label}: {e}");
            return;
        }
    };

    if !ready {
        crate::logline!("queueing {id} for {label} (webview not ready yet)");
        let state = app.state::<windows::Surfaces>();
        let mut q = state.backlog.lock().unwrap_or_else(|p| p.into_inner());
        if let Ok(json) = serde_json::to_string(&card) {
            q.push((label.to_string(), json));
        }
        return;
    }

    crate::logline!("show {id} on {label} title={:?}", card.title);
    emit_card(app, surface, card);
    // The window may have been hidden by a previous dismissal; show it again
    // through the retrying path so a swallowed `show` cannot strand the card.
    windows::show_ready(app, surface);
}

/// Lay out the surface and push one card to it. Assumes the webview is ready.
fn emit_card(app: &AppHandle, surface: windows::Surface, card: CardView) {
    match surface {
        windows::Surface::Panel => {
            // Size only: the frontend reports the final geometry once it has
            // rendered the card (see `panel_resize`).
            let _ = app.emit_to("panel", "card", &card);
        }
        windows::Surface::Alert => {
            if let Err(e) = windows::layout_alert(app) {
                crate::logline!("alert layout failed: {e}");
            }
            let _ = app.emit_to("alert", "card", &card);
        }
    }
}

fn surface_label(surface: windows::Surface) -> &'static str {
    windows::surface_label(surface)
}

/// Serve the pipe. Caller must have already guaranteed single instance.
pub fn run(app: AppHandle) -> anyhow::Result<()> {
    let drained = spool::drain();
    crate::logline!("draining {} spooled notices", drained.len());
    for notice in drained {
        handle_notice(&app, notice);
    }

    let app_for_pipe = app.clone();
    std::thread::spawn(move || {
        crate::logline!("pipe server starting");
        let result = pipe::serve::<Notice, _>(|notice| handle_notice(&app_for_pipe, notice));
        match result {
            Ok(()) => crate::logline!("pipe server exited cleanly"),
            Err(e) => crate::logline!("pipe server stopped: {e}"),
        }
    });

    spawn_maintenance(app.clone());
    crate::update::spawn_auto_checker(app.clone());

    Ok(())
}

/// Once a minute: flush deferred cards when the shell is quiet again, and tear
/// down hidden WebViews after the configured idle period.
fn spawn_maintenance(app: AppHandle) {
    std::thread::spawn(move || loop {
        std::thread::sleep(Duration::from_secs(60));

        let config = Config::load();
        let now = now_ms();
        let plat = platform::current();
        let quiet = config.in_quiet_hours(plat.local_minutes());
        let suppressed =
            config.respect_shell_state && (plat.shell_suppressed() || plat.focus_assist());
        let paused = now < config.paused_until_ms;

        // The user asked not to be interrupted; keep cards queued.
        if !quiet && !suppressed && !paused {
            let _ = flush_pending(app.clone());
        }

        if config.idle_teardown_minutes > 0 {
            let state = app.state::<windows::Surfaces>();
            let last = state.last_activity_ms.load(Ordering::Relaxed);
            let idle_ms = now.saturating_sub(last);
            if idle_ms >= config.idle_teardown_minutes.saturating_mul(60_000) {
                teardown_idle_windows(&app);
            }
        }
    });
}

fn teardown_idle_windows(app: &AppHandle) {
    // A window can be hidden while still holding queued cards (created but its
    // frontend has not called `frontend_ready` yet). Closing it would drop
    // them, so wait until there is nothing in flight.
    {
        let state = app.state::<windows::Surfaces>();
        let backlog = state.backlog.lock().unwrap_or_else(|p| p.into_inner());
        if !backlog.is_empty() {
            return;
        }
    }

    let mut closed = 0;
    for label in ["panel", "alert"] {
        if let Some(window) = app.get_webview_window(label) {
            // Never close a surface that is currently showing a card.
            if !window.is_visible().unwrap_or(true) {
                if window.close().is_ok() {
                    closed += 1;
                }
            }
        }
    }

    if closed > 0 {
        let state = app.state::<windows::Surfaces>();
        *state.panel_count.lock().unwrap_or_else(|p| p.into_inner()) = 0;
        state.keys.lock().unwrap_or_else(|p| p.into_inner()).clear();
        state.last_activity_ms.store(now_ms(), Ordering::Relaxed);
        crate::logline!("idle teardown closed {closed} hidden webview(s)");
    }
}

/// Deliver a card to whatever daemon is already running, via the pipe.
///
/// Used by `demo` and `--settings` when a daemon owns the socket: they must not
/// start a second instance (two pipes would silently drop notifications, since
/// only one can bind the name).
fn forward_to_running(notice: &Notice) -> bool {
    matches!(pipe::send(notice, std::time::Duration::from_millis(500)), Ok(()))
}

/// Exit when another daemon already owns the socket. Prints nothing: this is
/// the normal path when the user double-clicks the binary twice.
pub fn exit_if_already_running() -> bool {
    pipe::is_running()
}

/// Frontend commands.
///
/// The panel's geometry is owned by the frontend, because only the frontend
/// knows how many cards are actually rendered (it evicts, folds and expires
/// them). Rust just applies the requested height and hides the surface at zero.
/// Tracking a separate counter in Rust invited drift; this removes it.
#[tauri::command]
pub fn alert_resize(app: AppHandle, height: f64) -> bool {
    windows::resize_alert(&app, height.clamp(120.0, 720.0)).is_ok()
}

#[tauri::command]
pub fn panel_resize(app: AppHandle, visible: usize, overflow: bool, height: f64) -> bool {
    if visible == 0 && !overflow {
        windows::conceal(&app, windows::Surface::Panel);
        return true;
    }
    if let Err(e) = windows::layout_panel(&app, visible, overflow, height) {
        crate::logline!("panel_resize({visible}, {overflow}, {height}) failed: {e}");
        return false;
    }
    true
}

#[tauri::command]
pub fn panel_drag_begin(app: AppHandle) -> bool {
    windows::panel_drag_begin(&app)
}

#[tauri::command]
pub fn panel_drag_update(app: AppHandle) -> bool {
    windows::panel_drag_update(&app)
}

#[tauri::command]
pub fn panel_drag_end(app: AppHandle) -> bool {
    windows::panel_drag_end(&app)
}

/// Re-register the session+kind mapping for a card promoted back from the
/// folded list. Eviction removed it; without restoring it, a later notice for
/// the same session+kind would add a duplicate instead of replacing the card.
#[tauri::command]
pub fn restore_dedupe(app: AppHandle, key: String, id: String) -> bool {
    let state = app.state::<windows::Surfaces>();
    // Only the corner panel promotes folded cards, so the surface is Panel.
    state
        .keys
        .lock()
        .unwrap_or_else(|p| p.into_inner())
        .insert(key, (id, windows::Surface::Panel));
    true
}

/// Drop a card's dedupe entry so the next notice with the same session+kind is
/// shown fresh rather than replacing a card that no longer exists.
#[tauri::command]
pub fn dismiss(app: AppHandle, id: String, surface: String) -> bool {
    {
        let state = app.state::<windows::Surfaces>();
        let mut keys = state.keys.lock().unwrap_or_else(|p| p.into_inner());
        keys.retain(|_, (card_id, _)| card_id != &id);
    }

    // The alert holds at most one card, so it owns its own lifetime; the panel
    // is resized by `panel_resize` from the frontend.
    if surface == "alert" {
        windows::conceal(&app, windows::Surface::Alert);
    } else {
        let state = app.state::<windows::Surfaces>();
        let mut c = state.panel_count.lock().unwrap_or_else(|p| p.into_inner());
        *c = c.saturating_sub(1);
    }
    true
}

/// Bring the editor for a card's directory to the front.
#[tauri::command]
pub fn focus_project(app: AppHandle, cwd: String) -> bool {
    let ok = platform::current().focus_project(&cwd);
    if !ok {
        eprintln!("claudepop: could not focus {cwd}");
    }
    // The user asked for this window, so it may take focus now.
    if let Some(w) = app.get_webview_window("panel") {
        let _ = w.set_focusable(true);
    }
    ok
}

#[tauri::command]
pub fn get_config() -> Config {
    Config::load()
}

/// Open the settings window from a card or tray action.
#[tauri::command]
pub fn open_settings(app: AppHandle) -> bool {
    crate::windows::open_settings(&app).is_ok()
}

/// Called by each surface once its listeners are attached. This is the moment
/// the webview can safely receive events: it shows the window and replays any
/// cards that arrived during startup.
#[tauri::command]
pub fn frontend_ready(app: AppHandle, view: String) -> usize {
    let surface = if view == "alert" {
        windows::Surface::Alert
    } else {
        windows::Surface::Panel
    };
    let label = surface_label(surface);

    // Anything queued while this surface was not ready goes out now, in order.
    // The lock is released before emitting: `emit_card` touches the same state
    // (panel_count), so holding it here would deadlock.
    let queued: Vec<String> = {
        let state = app.state::<windows::Surfaces>();
        let mut backlog = state.backlog.lock().unwrap_or_else(|p| p.into_inner());
        let mut mine = Vec::new();
        backlog.retain(|(l, json)| {
            if l == label {
                mine.push(json.clone());
                false
            } else {
                true
            }
        });
        mine
    };

    let count = queued.len();
    for json in queued {
        if let Ok(card) = serde_json::from_str::<CardView>(&json) {
            emit_card(&app, surface, card);
        }
    }

    if let Some(w) = app.get_webview_window(label) {
        let _ = w.show();
    }
    // `show` right after webview init can be swallowed; retry via the window
    // module, which owns the reliable show path.
    windows::show_ready(&app, surface);
    crate::logline!("frontend_ready {label}, replayed {count}");
    count
}

/// Small, window-friendly view of the config. Emitted on every save so all
/// three webviews can apply theme/language without re-reading the file.
#[derive(Debug, Clone, Serialize)]
pub struct UiState {
    pub theme: String,
    pub lang: String,
    pub max_visible: usize,
    pub panel_opacity: f64,
    pub font_scale: f64,
    pub version: String,
}

fn ui_state(config: &Config) -> UiState {
    UiState {
        theme: config.theme.clone(),
        lang: Lang::from_config(config).code().to_string(),
        max_visible: config.max_visible,
        panel_opacity: config.panel_opacity,
        font_scale: config.font_scale,
        version: env!("CARGO_PKG_VERSION").to_string(),
    }
}

/// Save, then fan the change out to the tray, settings title and all views.
pub(crate) fn apply_config(app: &AppHandle, config: &Config) -> Result<(), String> {
    let old_lang = Lang::from_config(&Config::load());
    config.save().map_err(|e| e.to_string())?;
    // Rebuilding the tray menu is only needed when the language changed; doing
    // it on every save would also rebuild it while a menu event is running.
    if old_lang != Lang::from_config(config) {
        let _ = crate::tray::refresh(app);
    }
    let _ = app.emit("config-changed", ui_state(config));
    if let Some(window) = app.get_webview_window("settings") {
        let _ = window.set_title(i18n::strings(Lang::from_config(config)).settings_title);
    }
    Ok(())
}

#[tauri::command]
pub fn get_ui() -> UiState {
    ui_state(&Config::load())
}

/// Persist settings edited in the settings window.
#[tauri::command]
pub fn save_config(app: AppHandle, config: Config) -> Result<(), String> {
    apply_config(&app, &config)
}

#[tauri::command]
pub fn reset_config(app: AppHandle) -> Result<Config, String> {
    let config = Config::default();
    apply_config(&app, &config)?;
    Ok(config)
}

#[tauri::command]
pub fn get_autostart() -> bool {
    crate::autostart::is_enabled()
}

#[tauri::command]
pub fn set_autostart(enabled: bool) -> Result<(), String> {
    crate::autostart::set_enabled(enabled)
}

/// Send one test message to the configured bot, so the settings page can tell
/// the user whether a pasted URL works before a real notification fires.
#[tauri::command]
pub async fn test_webhook(kind: String) -> Result<(), String> {
    let kind = webhook::BotKind::from_key(&kind)
        .ok_or_else(|| format!("unknown webhook kind: {kind}"))?;
    let config = Config::load();
    let lang = Lang::from_config(&config);
    let strings = i18n::strings(lang);
    let url = match kind {
        webhook::BotKind::Feishu => config.feishu_webhook.clone(),
        webhook::BotKind::WeCom => config.wecom_webhook.clone(),
    };
    if url.trim().is_empty() {
        return Err(strings.webhook_not_configured.to_string());
    }
    let summary = webhook::Summary {
        project: "Claudepop".to_string(),
        cwd: String::new(),
        title: strings.webhook_test_title.to_string(),
        body: strings.webhook_test_body.to_string(),
    };
    tauri::async_runtime::spawn_blocking(move || webhook::send(kind, &url, &summary))
        .await
        .map_err(|e| format!("webhook test task failed: {e}"))?
}

/// Emit whatever was deferred, e.g. when the shell leaves fullscreen.
#[tauri::command]
pub fn flush_pending(app: AppHandle) -> usize {
    let pending = app.state::<Pending>();
    let items = {
        let mut q = pending.0.lock().unwrap_or_else(|p| p.into_inner());
        std::mem::take(&mut *q)
    };
    let config = Config::load();
    let mut shown = 0;
    for (key, card) in items {
        // The project may have been muted while the card was queued.
        if config.is_muted(&card.project) {
            continue;
        }
        let surface = if card.urgency == "action" {
            windows::Surface::Alert
        } else {
            windows::Surface::Panel
        };
        // Participate in the same dedupe map as live notices, so a newer
        // notice for this session+kind replaces the flushed card.
        let previous = {
            let state = app.state::<windows::Surfaces>();
            let mut keys = state.keys.lock().unwrap_or_else(|p| p.into_inner());
            keys.insert(key, (card.id.clone(), surface))
        };
        match previous {
            Some((old_id, old_surface)) => replace(&app, old_surface, &old_id, card),
            None => {
                forward_webhooks(&config, &card);
                show(&app, surface, card)
            }
        }
        shown += 1;
    }
    shown
}

fn demo_samples(lang: Lang) -> [(Urgency, &'static str, &'static str, &'static str); 2] {
    let s = i18n::strings(lang);
    [
        (Urgency::Info, s.demo_info_title, s.demo_info_body, "Stop"),
        (
            Urgency::Action,
            s.demo_action_title,
            s.demo_action_body,
            "Notification",
        ),
    ]
}

/// Send the preview samples to the daemon that already owns the socket.
pub fn forward_demo_to_daemon() {
    let config = Config::load();
    let lang = Lang::from_config(&config);
    for (i, (urgency, _title, body, event)) in demo_samples(lang).iter().enumerate() {
        let notice = demo_notice(i as u64, urgency, body, event);
        if !forward_to_running(&notice) {
            eprintln!("claudepop: 转发预览失败，守护进程可能正在退出");
            return;
        }
    }
    eprintln!("claudepop: 已把预览卡片交给正在运行的守护进程");
}

/// Render the preview cards in this process (no daemon was running).
pub fn demo_local(app: &AppHandle) {
    let config = Config::load();
    let lang = Lang::from_config(&config);
    for (i, (urgency, title, body, event)) in demo_samples(lang).iter().enumerate() {
        let notice = demo_notice(i as u64, urgency, body, event);
        let card = to_view(
            &notice,
            crate::enrich::Card {
                title: (*title).into(),
                body: (*body).into(),
                subtitle: "default".into(),
                urgency: *urgency,
                project: "claudepop".into(),
            },
            &config,
            lang,
        );
        let surface = match urgency {
            Urgency::Action => windows::Surface::Alert,
            Urgency::Info => windows::Surface::Panel,
        };
        show(app, surface, card);
    }
}

fn demo_notice(seq: u64, urgency: &Urgency, body: &str, event: &str) -> Notice {
    Notice {
        v: 1,
        kind: "notify".into(),
        id: format!("demo-{}-{}", seq, now_ms()),
        event: event.to_string(),
        session_id: format!("demo-{seq}"),
        cwd: r"C:\app\claudepop".into(),
        project: "claudepop".into(),
        transcript_path: String::new(),
        permission_mode: "default".into(),
        agent_type: String::new(),
        message: body.to_string(),
        notification_type: if *urgency == Urgency::Action {
            "permission_prompt".into()
        } else {
            String::new()
        },
        last_assistant_message: String::new(),
        tool_name: String::new(),
        tool_summary: String::new(),
    }
}
