import type { Dictionary } from "./types";

export const en: Dictionary = {
  meta: {
    title: "Claudepop — a desktop notification panel for Claude Code",
    description:
      "Move Claude Code notifications onto your desktop — from the terminal, the VS Code extension, and the desktop app. A quiet glance when work is done, an unmissable card when it needs you. Position, timing, and do-not-disturb rules stay in your hands.",
    ogAlt: "Claudepop desktop notification panel",
  },
  nav: {
    features: "Features",
    how: "How it works",
    install: "Install",
    faq: "FAQ",
    changelog: "Changelog",
    privacy: "Privacy",
    github: "GitHub",
    installCta: "Install",
    langLabel: "Switch language",
    skip: "Skip to content",
  },
  hero: {
    eyebrow: "Claude Code · desktop notification panel",
    titleLines: [
      { text: "Be there" },
      { text: "when Claude" },
      { text: "needs you.", accent: true },
    ],
    subtitle:
      "Whether Claude Code runs in a terminal, the VS Code extension or the desktop app, its notifications land on your desktop — a quiet glance when work is done, an unmissable card when it needs you. Position, timing, and do-not-disturb rules stay in your hands.",
    primaryCta: "Install in one line",
    secondaryCta: "View source on GitHub",
    meta: "v0.5.1 · Tested on Windows 11 & macOS · MIT · ~26 MB resident",
    platform:
      "Tested on Windows 11 and macOS (Apple Silicon). Windows 10 needs WebView2 and is untested. Linux is not implemented yet.",
    scroll: "See how it works",
  },
  stats: [
    { value: "4 ms", label: "hook to daemon" },
    { value: "26 MB", label: "idle resident memory" },
    { value: "6 s", label: "default info-card dwell" },
    { value: "4", label: "screen corners" },
  ],
  demo: {
    label: "Live demo",
    info: "Completion",
    action: "Needs you",
    cornerLabel: "Position",
    corners: {
      "top-left": "Top left",
      "top-right": "Top right",
      "bottom-left": "Bottom left",
      "bottom-right": "Bottom right",
    },
    play: "Play demo",
    pause: "Pause demo",
    reset: "Reset",
    dismiss: "Dismiss",
    expand: "Expand",
    collapse: "Collapse",
    project: "claudepop",
    branch: "master",
    terminalTitle: "claude — claudepop",
    terminalLines: [
      "$ claude",
      "Reading 12 files…",
      "Editing src-tauri/src/enrich.rs",
      "Running cargo test",
      "55 passed",
      "Waiting for your input…",
    ],
    infoTitle: "Refactor complete",
    infoBody: "3 null-pointer bugs fixed. All tests pass.",
    infoSub: "Replied · claudepop · 12:04",
    markdownTitle: "Tests passed",
    markdownLead: "Updated 3 files:",
    markdownBullets: [
      "pipe.rs — frame protocol",
      "rules.rs — dedupe rules",
      "panel.ts — card layout",
    ],
    markdownResult: "Tests: 55 passed.",
    markdownMore:
      "More detail: length-prefixed frames keep concurrent sessions safe; spool keeps events when the daemon is down.",
    actionTitle: "Permission needed: run command",
    actionBody: "Claude wants to run git push --force. Allow?",
    actionSub: "Waiting for confirmation · claudepop · 12:05",
    actionHint: "A reminder only — it never jumps or steals focus",
  },
  problem: {
    eyebrow: "Why not system toasts",
    title: "System notifications weren't designed for Claude Code.",
    subtitle:
      "Whether Claude runs in a terminal, VS Code or the desktop app, system toasts ring in the corner for five seconds. What you actually need is to know which task is waiting for you.",
    items: [
      {
        title: "You lose it when you switch away",
        body: "You're in a browser, a chat window, or another project — even another tab of VS Code. Claude finishes — or gets stuck on a permission prompt — and you never know.",
      },
      {
        title: "Five seconds and it's gone",
        body: "The system decides how long a toast stays. By the time you look back, the message is gone.",
      },
      {
        title: "Too many sessions, no context",
        body: "Several Claude Code sessions open — one in the terminal, one in VS Code. Which one is waiting? Which one just finished?",
      },
      {
        title: "The blocking one gets lost",
        body: "Completion toasts fly across the screen. The one actually blocking you is easy to miss.",
      },
    ],
  },
  comparison: {
    eyebrow: "Comparison",
    title: "Same event. Two very different outcomes.",
    subtitle: "System toasts aren't bad. They just don't know what you're doing.",
    system: "System toast",
    claudepop: "Claudepop",
    rows: [
      {
        label: "Position",
        system: "Fixed bottom-right",
        claudepop: "Follows the project window's screen; four corners plus top / bottom centre",
      },
      {
        label: "Duration",
        system: "~5 seconds, system-decided",
        claudepop: "Hover to pause; action cards stay until handled",
      },
      {
        label: "Style",
        system: "System template",
        claudepop: "Fully custom",
      },
      {
        label: "Focus assist",
        system: "Swallowed",
        claudepop: "Detects it, delivers after it ends",
      },
      {
        label: "Permission events",
        system: "One line",
        claudepop: "Centered card that stays until dismissed",
      },
      {
        label: "Multiple sessions",
        system: "No distinction",
        claudepop: "Deduped and labeled by project",
      },
      {
        label: "Body",
        system: "Plain text",
        claudepop: "Markdown, expandable",
      },
    ],
  },
  features: {
    eyebrow: "Features",
    title: "Quiet when it should be. Impossible to miss when it matters.",
    subtitle:
      "The goal isn't a louder notification. It's the right card, at the right moment, in the right place.",
    items: [
      {
        kicker: "01 / Priority",
        title: "Two levels, clearly separated",
        body: "Completions go to the corner for six seconds by default. Permission prompts go center stage until you handle them. Both timing and stack size are configurable.",
        visual: "cards",
      },
      {
        kicker: "02 / Titles",
        title: "Titles that say something",
        body: "Claudepop prefers Claude's generated conversation title or your last prompt over a generic “Replied” — so you know which task is which at a glance.",
        visual: "title",
      },
      {
        kicker: "03 / Body",
        title: "Long answers, fully readable",
        body: "Bodies render Markdown. Cards start collapsed; hit Expand to read the rest. The panel grows with the content and scrolls when it hits the screen edge.",
        visual: "markdown",
      },
      {
        kicker: "04 / Rules",
        title: "Rules before interruption",
        body: "Fullscreen apps, Focus Assist, quiet hours, the project being in the foreground, muted projects. Deferred notifications are delivered when conditions clear.",
        visual: "rules",
      },
      {
        kicker: "05 / Concurrency",
        title: "Many sessions, no cross-talk",
        body: "Length-prefixed frames and cross-surface dedupe. Open as many Claude Code sessions as you like — terminal, VS Code or both — you'll still know which one is waiting.",
        visual: "sessions",
      },
      {
        kicker: "06 / Position",
        title: "Where the window is, the card is",
        body: "Cards follow the project window's screen and can sit in any corner, top / bottom centre — or drag a card header to place the panel anywhere. The corner panel is one continuous surface with no transparent dead zones, and its opacity and font size are adjustable in Settings.",
        visual: "position",
      },
      {
        kicker: "07 / History",
        title: "Catch up on what you missed",
        body: "Step away without losing anything. Every card you were shown stays on this machine — the last 500 — searchable by title, body or project, and clearable in one click.",
        visual: "history",
      },
      {
        kicker: "08 / Per project",
        title: "One set of rules per project",
        body: "Mute the noisy ones. Keep the important ones on screen longer, play a sound, or send only their notifications to a specific Feishu / WeCom group. Matched by project name; anything left blank follows the global setting.",
        visual: "project",
      },
      {
        kicker: "09 / Updates",
        title: "Auto-checked, one-click update",
        body: "Checks GitHub Releases every 24 hours by default and flags new versions in the corner. One click in Settings downloads, replaces and restarts — no manual reinstall. On macOS the new version is announced and you rerun the install command.",
        visual: "update",
      },
    ],
  },
  how: {
    eyebrow: "How it works",
    title: "4 milliseconds, hook to daemon.",
    subtitle:
      "The Claude Code hook delivers events over a local pipe. The daemon dedupes, decides whether to interrupt, and paints the card. If the daemon isn't running, events spool first and get delivered when it returns.",
    steps: [
      {
        n: "01",
        label: "hook",
        title: "Catch the event",
        body: "Read JSON from stdin and deliver it to the local pipe within 4 ms. If the daemon is down, spool it and start the daemon.",
      },
      {
        n: "02",
        label: "pipe",
        title: "No crossed wires",
        body: "Length-prefixed frames instead of raw JSONL. Concurrent sessions can't glue two messages together.",
      },
      {
        n: "03",
        label: "rules",
        title: "Decide to interrupt",
        body: "Dedupe, quiet hours, fullscreen, foreground, muted projects. Defer what should wait; deliver it when conditions clear.",
      },
      {
        n: "04",
        label: "card",
        title: "Paint the card",
        body: "Corner panel or centered alert. The WebView is created on the first notification; idle cost is just a small daemon.",
      },
    ],
    footnote:
      "4 ms is hook-to-daemon delivery. The first notification also has to create a WebView, so end-to-end is longer.",
  },
  settings: {
    eyebrow: "Settings",
    title: "Tune the interruption to your taste.",
    subtitle: "Four groups, applied instantly. No restart.",
    tabs: ["Appearance", "Notifications", "Position & quiet", "System"],
    groups: [
      {
        title: "Notifications",
        rows: [
          { label: "Completion position", hint: "Bottom right", on: true },
          { label: "Center action cards", hint: "On", on: true },
          { label: "Info card dwell", hint: "6 s", on: true },
          { label: "Max visible cards", hint: "4", on: true },
        ],
      },
      {
        title: "Position & quiet",
        rows: [
          { label: "Panel corner", hint: "Bottom right", on: true },
          { label: "Respect fullscreen & Focus Assist", hint: "On", on: true },
          { label: "Quiet hours", hint: "22:00 – 07:00", on: true },
          { label: "Muted projects", hint: "2", on: false },
        ],
      },
      {
        title: "Appearance",
        rows: [
          { label: "Theme", hint: "System", on: true },
          { label: "Language", hint: "System", on: true },
          { label: "Panel opacity", hint: "100%", on: true },
          { label: "Font size", hint: "100%", on: true },
          { label: "Sound for action cards", hint: "On", on: true },
        ],
      },
      {
        title: "System",
        rows: [
          { label: "Launch at login", hint: "On", on: true },
          { label: "Version", hint: "v0.5.1", on: true },
        ],
      },
    ],
    note: "Illustration only. Every option in the real settings window takes effect immediately.",
  },
  install: {
    eyebrow: "Install",
    title: "One line to install.",
    subtitle:
      "The script downloads the latest Release, writes the Claude Code hooks, registers autostart, and starts the daemon. Restart your Claude Code session when it finishes.",
    steps: [
      { title: "Copy the command", body: "Open PowerShell." },
      {
        title: "Run it",
        body: "The script installs to %LOCALAPPDATA%\\Programs\\Claudepop.",
      },
      {
        title: "Restart Claude Code",
        body: "Hooks load only for new sessions.",
      },
    ],
    commandLabel: "PowerShell",
    copy: "Copy command",
    copied: "Copied",
    copyFailed: "Copy failed — select the command manually",
    note: "The script removes old claude-notify entries so one event doesn't fire twice.",
    pin: "Pin a version: append -Version v0.5.1 to the second command.",
    platformLabel: "Choose your platform",
    directLabel: "Only want the exe?",
    direct: "Download claudepop.exe",
    directNote: "This does not write hooks.",
    uninstallLabel: "Uninstall",
    uninstall: [
      "install.ps1 -Uninstall — removes hooks, autostart, and the install directory; keeps your config",
      "claudepop uninstall — removes hooks only",
    ],
    allReleases: "All releases",
  },
  installMac: {
    steps: [
      { title: "Copy the command", body: "Open Terminal." },
      {
        title: "Run it",
        body: "The script installs to ~/.local/bin/claudepop.",
      },
      {
        title: "Restart Claude Code",
        body: "Hooks load only for new sessions.",
      },
    ],
    commandLabel: "Terminal",
    directLabel: "Only want the file?",
    pin: "Pin a version: replace the final bash with bash -s -- --version v0.5.1.",
    direct: "Download claudepop-macos-universal.tar.gz",
    directNote: "This does not write hooks.",
    uninstall: [
      "install.sh --uninstall — removes hooks, autostart, and the install directory; keeps your config",
      "claudepop uninstall — removes hooks only",
    ],
  },
  faq: {
    eyebrow: "FAQ",
    title: "A few more questions.",
    subtitle:
      "Installation, platforms, privacy, and what to check when a notification doesn't show up.",
    moreTitle: "Still curious?",
    moreBody: "Ask on GitHub Issues, or see what others ran into.",
    moreCta: "Open GitHub Issues",
    items: [
      {
        q: "Do I need Node or Rust?",
        a: "No. The installer downloads a single executable, writes hooks, registers autostart, and starts the daemon.",
      },
      {
        q: "Does it work with the Claude Code extension in VS Code?",
        a: "Yes. Claudepop writes its hooks to the user-level ~/.claude/settings.json, which Claude Code reads across the terminal, IDE extensions such as VS Code, and the desktop app. Cloud sessions don't read local settings, so they're out.",
      },
      {
        q: "Does it support macOS or Linux?",
        a: `macOS yes. In Terminal, run: curl -fsSL https://raw.githubusercontent.com/lucoo01/claudepop/master/install.sh | bash. Linux is not implemented yet.`,
      },
      {
        q: "Is macOS different from Windows?",
        a: "In three ways. System Focus / Do Not Disturb is not detected, so use quiet hours and Pause. New versions are announced but not installed in-app: rerun the install command. And the first card takes about 3 seconds to appear after the daemon starts. Fullscreen apps are still respected and cards never steal focus.",
      },
      {
        q: "Does it work on Windows 10?",
        a: "It needs WebView2. Windows 11 is tested; Windows 10 is untested but should work with WebView2 installed.",
      },
      {
        q: "Does it upload my conversations?",
        a: "No. Hook input, transcript reads, and card rendering all happen locally. Claudepop has no network reporting.",
      },
      {
        q: "Notifications aren't showing. What now?",
        a: "Restart your Claude Code session (hooks load only for new sessions), then run claudepop status to check the daemon and hooks.",
      },
      {
        q: "How do I update?",
        a: "Claudepop checks GitHub Releases every 24 hours by default and shows a corner card when a new version is available. Open Settings → System → Software update and click Update now to download, replace and restart (there is no such button on macOS). You can also run the install command again; config.json is preserved either way.",
      },
      {
        q: "How do I uninstall?",
        a: "install.ps1 -Uninstall removes hooks, autostart, and the install directory. claudepop uninstall removes hooks only. Your config stays in %APPDATA%\\claudepop. On macOS, install.sh --uninstall does the same and your config stays in ~/Library/Application Support/claudepop.",
      },
      {
        q: "Will it duplicate system notifications?",
        a: "No. The installer removes old claude-notify entries so one event doesn't fire twice.",
      },
      {
        q: "Is it free?",
        a: "Yes. MIT licensed, source on GitHub.",
      },
    ],
  },
  footer: {
    tagline: "Make Claude's waiting visible.",
    product: "Product",
    resources: "Resources",
    other: "Other",
    trademark:
      "Claude is a trademark of Anthropic, PBC. Claudepop is an independent project and is not affiliated with or endorsed by Anthropic.",
    built: "Built with Rust + Tauri. MIT licensed.",
    backToTop: "Back to top",
  },
  changelogPage: {
    eyebrow: "Changelog",
    title: "Every change, in one place.",
    subtitle: "From the first public release to the latest. Full diffs live on GitHub.",
    back: "Back to home",
  },
  privacyPage: {
    eyebrow: "Privacy",
    title: "Your conversations stay on your machine.",
    subtitle:
      "Claudepop is a local tool. No account, no uploading of notification content.",
    back: "Back to home",
    sections: [
      {
        title: "The app",
        body: "Claudepop does not upload notification content or usage data. Hook input, transcript reads, dedupe, and card rendering all happen locally. Automatic update checks query version information from GitHub Releases; installing an update downloads the new executable from GitHub. If you configure a Feishu / WeCom group-bot webhook in Settings, notification content is sent to that bot — an opt-in feature that is off by default.",
      },
      {
        title: "This website",
        body: "This site loads no third-party analytics and sets no tracking cookies. Cloudflare may set necessary security cookies and record access logs (IP, User-Agent, request path) for security and operations.",
      },
      {
        title: "Third-party links",
        body: "This site links to GitHub. Once you follow those links, their privacy policy applies.",
      },
      {
        title: "Contact",
        body: "Open an issue on GitHub if you have questions.",
      },
    ],
  },
};
