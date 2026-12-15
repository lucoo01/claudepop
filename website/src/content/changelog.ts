import type { Lang, ReleaseItem } from "./types";

const REPO = "https://github.com/lucoo01/claudepop";

export const releases: Record<Lang, ReleaseItem[]> = {
  zh: [
    {
      version: "v0.2.1",
      date: "2026-12-14",
      title: "对话标题、Markdown 正文与展开卡片",
      body: "通知卡不再只显示一句状态。它能显示这次对话在做什么，长回答也能展开读完。",
      bullets: [
        "标题优先显示 Claude 生成的对话标题或最后一条 prompt。",
        "正文支持 Markdown，长内容可展开，卡片高度自适应。",
        "卡片宽度调整为 420px；面板超出屏幕时滚动。",
        "新增「展开 / 收起」文案与键盘可达性处理。",
      ],
      href: `${REPO}/releases/tag/v0.2.1`,
      compare: `${REPO}/compare/v0.2.0...v0.2.1`,
    },
    {
      version: "v0.2.0",
      date: "2026-12-14",
      title: "国际化、主题与设置页重做",
      body: "界面开始说两种语言，设置页按真实使用场景重新分组。",
      bullets: [
        "界面支持中文 / English，主题支持跟随系统 / 浅色 / 深色。",
        "设置页按外观 / 通知 / 位置与勿扰 / 系统四组重做。",
        "通知去重、跨 surface 替换与 UI 细节打磨。",
      ],
      href: `${REPO}/releases/tag/v0.2.0`,
      compare: `${REPO}/compare/v0.1.0...v0.2.0`,
    },
    {
      version: "v0.1.0",
      date: "2026-12-14",
      title: "首个公开版本",
      body: "自绘通知卡片、角落面板与居中告警第一次一起出现。",
      bullets: [
        "自绘通知卡片、角落面板、居中告警。",
        "MIT 许可、一键安装脚本、自动 Release。",
        "长度前缀帧、spool 补发与跨 surface 去重。",
      ],
      href: `${REPO}/releases/tag/v0.1.0`,
    },
  ],
  en: [
    {
      version: "v0.2.1",
      date: "2026-12-14",
      title: "Conversation titles, Markdown bodies, expandable cards",
      body: "Cards no longer show just a status line. They show what the conversation is about — and long answers can be read in full.",
      bullets: [
        "Titles prefer Claude's generated conversation title or your last prompt.",
        "Markdown bodies, expandable content, and cards that grow with the text.",
        "Card width is now 420px; the panel scrolls when it reaches the screen edge.",
        "Added Expand / Collapse strings and keyboard handling.",
      ],
      href: `${REPO}/releases/tag/v0.2.1`,
      compare: `${REPO}/compare/v0.2.0...v0.2.1`,
    },
    {
      version: "v0.2.0",
      date: "2026-12-14",
      title: "Internationalization, themes, and a new settings window",
      body: "The UI learned two languages, and settings were regrouped around real usage.",
      bullets: [
        "Chinese / English UI; theme follows the system, light, or dark.",
        "Settings rebuilt around appearance, notifications, position & quiet, and system.",
        "Dedupe, cross-surface replacement, and UI polish.",
      ],
      href: `${REPO}/releases/tag/v0.2.0`,
      compare: `${REPO}/compare/v0.1.0...v0.2.0`,
    },
    {
      version: "v0.1.0",
      date: "2026-12-14",
      title: "First public release",
      body: "Custom notification cards, the corner panel, and the centered alert arrived together.",
      bullets: [
        "Custom cards, corner panel, centered alert.",
        "MIT license, one-line installer, automated releases.",
        "Length-prefixed frames, spool delivery, cross-surface dedupe.",
      ],
      href: `${REPO}/releases/tag/v0.1.0`,
    },
  ],
};
