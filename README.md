<div align="center">

<img src="src-tauri/icons/icon.svg" width="88" height="88" alt="Claudepop icon" />

# Claudepop

**Desktop notifications for Claude Code.**

Claude finished? A card in the corner. Claude is blocked on you? An alert in the middle of the screen.

[Website](https://claudepop.codx.cc) · [Download](https://github.com/lucoo01/claudepop/releases/latest) · [中文文档](README.zh-CN.md)

[![Release](https://img.shields.io/github/v/release/lucoo01/claudepop?label=release)](https://github.com/lucoo01/claudepop/releases)
[![Platform](https://img.shields.io/badge/platform-Windows%2011%20%7C%20macOS-0078D6)](#requirements)
[![License](https://img.shields.io/badge/license-MIT-blue.svg)](LICENSE)

</div>

---

## Why Claudepop

Claude Code runs in a terminal, in IDE extensions such as the VS Code extension, or in the desktop app — usually in the background while you work somewhere else. That creates a few familiar problems:

- **You lose contact when you switch away.** Claude finishes, or stops at a permission prompt, and nothing tells you.
- **System toasts are not built for this.** They sit in a fixed corner, vanish after a few seconds, and flatten every event into one sentence.
- **Multiple sessions blur together.** Which window is waiting on you?
- **Everything is equally loud.** Completion spam drowns out the one notification that actually blocks you.

Claudepop keeps a small daemon running, receives events from Claude Code hooks, and draws its own cards: quiet corner cards for completions, a centred alert that waits for you when Claude is blocked.

It works wherever Claude Code runs: the hooks live in the user-level `~/.claude/settings.json`, which Claude Code reads in the terminal, IDE extensions such as VS Code, and the desktop app. Cloud sessions don't read local settings, so they don't apply.

## Features

- **Two levels of urgency.** Completion notices stack in a corner panel; blocking notices (permission, waiting for input, option choice) stay centred until dismissed.
- **Readable cards.** Status icon, project pill and full path, conversation title, Markdown body with expand / collapse; the surface has an inner outline and a soft gradient.
- **Multi-session aware.** Dedupe per session and event kind, across both surfaces.
- **Do not disturb, done properly.** Respects fullscreen apps, Focus Assist on Windows, quiet hours, muted projects and a global pause. Deferred notices are delivered once conditions clear.
- **Yours to place.** Any corner, top / bottom centre, or drag the panel anywhere. Opacity and text size are adjustable.
- **Never steals focus.** Both windows are non-activating, and notifications are reminders only: clicking one never opens, closes or rearranges your editor windows.
- **Syncs where you are.** Optional Feishu / WeCom group-bot webhooks mirror every shown notification into a chat.
- **A searchable history.** Every card you were shown is kept locally (last 500), searchable and clearable from Settings.
- **Project rules.** Per-project overrides for mute, duration, sound and which bot receives the notification.
- **Bilingual UI** (Chinese / English), light / dark / system themes, and built-in update checks.
- **Tiny footprint.** About 26 MB resident when idle; WebViews are created on the first notice and can be reclaimed after idle.

## Install

### One-liner (recommended)

Windows (PowerShell):

```powershell
iwr https://raw.githubusercontent.com/lucoo01/claudepop/master/install.ps1 -OutFile "$env:TEMP\claudepop-install.ps1"
powershell -ExecutionPolicy Bypass -File "$env:TEMP\claudepop-install.ps1"
```

The script downloads the latest release, installs it to `%LOCALAPPDATA%\Programs\Claudepop`, wires the Claude Code hooks, registers autostart and starts the daemon. Useful flags: `-Version v0.5.1` pins a release, `-NoAutostart` skips the startup entry.

macOS (Terminal):

```bash
curl -fsSL https://raw.githubusercontent.com/lucoo01/claudepop/master/install.sh | bash
```

The script downloads the latest release (one binary for Apple Silicon and Intel), installs it to `~/.local/bin/claudepop`, wires the hooks, registers a LaunchAgent and starts the daemon. Useful flags: `--version v0.5.1` pins a release, `--no-autostart` skips the startup entry.

**Restart your Claude Code session afterwards** - hooks are loaded per session.

### Manual

Download `claudepop.exe` (Windows) or `claudepop-macos-universal.tar.gz` (macOS) from [Releases](https://github.com/lucoo01/claudepop/releases/latest), then run `claudepop install` once to register the hooks.

### Requirements

- Windows 11 (WebView2 is included). Windows 10 works with the WebView2 runtime installed.
- macOS on Apple Silicon, tested on macOS 27. The same release file also contains an Intel build, which is produced by CI and has not been tested on hardware.
- Linux: the interface exists but is not implemented yet.

### What is different on macOS

- **System Focus / Do Not Disturb is not detected.** macOS keeps that state private, so use Claudepop's own quiet hours and Pause instead. Fullscreen apps are still respected.
- **The "already watching this project" rule does not apply.** Matching a window to a project needs Screen Recording access, so completion cards always show.
- **No in-app update.** You are told when a new version is out; upgrade by running the install command again.
- **The first card takes about 3 seconds** to appear after the daemon starts, while the WebView launches.

## Usage

| Command | What it does |
| --- | --- |
| `claudepop` | Start the background daemon |
| `claudepop --settings` | Open the settings window |
| `claudepop demo` | Preview sample cards |
| `claudepop status` | Daemon status and queued notices |
| `claudepop install` | Register Claude Code hooks only |
| `claudepop uninstall` | Remove hooks and legacy notifiers |
| `claudepop autostart on\|off` | Start the daemon at login (used by the install scripts) |

Tray menu: Settings · Pause 1 hour · Resume · Show pending · Quit.

## How notifications behave

| Level | Trigger | Default |
| --- | --- | --- |
| Info | `Stop`, `SubagentStop` | Corner panel, 6 s, hover pauses, up to 4 stacked |
| Action | Permission prompts, idle waits, elicitation, agent needs input | Centred card until dismissed |

Every card shows the project, the conversation title and a Markdown body. Position, duration, maximum visible cards, sound and external sync live in Settings.

### Feishu / WeCom sync

Settings → Notifications → External sync. Paste a Feishu or WeCom group-bot webhook URL; leave it empty to disable. Each field has a **Test** button. Messages include the project, title, body and working directory. Notices suppressed by mute, pause or quiet hours are not sent.

## How it works

```
Claude Code hook (stdin JSON)
  └─ claudepop.exe hook ── length-prefixed frames ──▶ \\.\pipe\claudepop-v1
        │ can't connect → spool + start a detached daemon
        ▼
  daemon (Tauri 2, tray)
    ├─ pipe.rs     frame protocol (many sessions, no interleaving)
    ├─ spool.rs    notices survive a daemon restart
    ├─ rules.rs    dedupe / DND / fullscreen / foreground / mute
    ├─ enrich.rs   last assistant message, transcript tail as fallback
    ├─ webhook.rs  optional Feishu / WeCom forwarding
    └─ windows     corner panel + centred alert
```

Three design choices worth knowing:

1. **Length-prefixed frames, not JSONL.** Concurrent hooks from several sessions would interleave raw lines; frames cannot.
2. **One continuous corner panel, zero gap between cards.** The window rectangle is exactly the painted area, so there are no transparent dead zones that swallow clicks - no global mouse hook needed.
3. **Hooks use exec form**, not a shell. That saves the 200–600 ms cold start a PowerShell wrapper would add.

## Configuration

All settings live in `%APPDATA%\claudepop\config.json`, or change them from the settings window. Autostart is the `HKCU\Software\Microsoft\Windows\CurrentVersion\Run\Claudepop` registry value. On macOS the settings are `~/Library/Application Support/claudepop/config.json` and autostart is the `~/Library/LaunchAgents/com.lucoo01.claudepop.plist` file.

Logs: `%LOCALAPPDATA%\claudepop\logs\daemon.log` (rotated at 1 MiB). The binary is a GUI-subsystem app, so this file is where to look when something misbehaves. On macOS: `~/Library/Application Support/claudepop/logs/daemon.log`.

## Build from source

Requirements: Rust 1.77+, Node 18+, and on Windows MSVC + Windows SDK + WebView2, on macOS Xcode Command Line Tools.

```bash
npm install
npm run tauri:build   # → src-tauri/target/release/claudepop.exe, or …/release/claudepop on macOS
```

On macOS, `./install.sh` installs that local build; add `--target universal-apple-darwin` to the build command to produce the Intel + Apple Silicon file that the release ships.

Run the tests (frame protocol concurrency, rules engine, i18n, quiet hours, transcript parsing, settings merge, webhook payloads, version comparison):

```bash
cd src-tauri && cargo test
```

## Privacy

Everything runs locally: hook parsing, transcript reads, dedupe and rendering. The only outbound traffic is update checks against GitHub Releases (and downloads when you update), plus the optional Feishu / WeCom webhooks you configure yourself. More: [privacy policy](https://claudepop.codx.cc/en/privacy/).

## License

[MIT](LICENSE) © lucoo01

Claude is a trademark of Anthropic, PBC. Claudepop is an independent project, not affiliated with or endorsed by Anthropic.
