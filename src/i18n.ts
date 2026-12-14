/** Frontend strings. The Rust side has its own table for card titles/actions. */

export type Lang = "zh" | "en";

const zh = {
  // shared
  close: "关闭",
  closeAria: "关闭通知",
  cardAria: "{title}。{body}",
  alertHint: "点击按钮处理",
  expand: "展开",
  collapse: "收起",
  clearOlder: "清除 {n} 条较早通知",
  clearOlderTitle: "这些通知已被更新的通知挤出，点击全部关闭",

  // settings — header
  settingsTitle: "Claudepop 设置",
  settingsSubtitle: "通知行为、外观与勿扰规则。修改后立即生效，无需重启。",
  loading: "加载中…",
  loadFailed: "无法读取配置：{error}",
  saved: "已保存",
  saveFailed: "保存失败：{error}",
  pausedUntil: "通知已暂停至 {time}",

  // appearance
  sectionAppearance: "外观",
  tabAppearance: "外观",
  appearanceDesc: "主题与界面语言",
  themeLabel: "主题",
  themeHint: "跟随系统，或手动锁定浅色 / 深色",
  themeSystem: "跟随系统",
  themeLight: "浅色",
  themeDark: "深色",
  localeLabel: "语言",
  localeHint: "界面语言；卡片标题也会随之切换",
  localeSystem: "跟随系统",
  localeZh: "中文",
  localeEn: "English",

  // notifications
  sectionNotifications: "通知",
  tabNotifications: "通知",
  notificationsDesc: "卡片位置、时长与提示音",
  infoPositionLabel: "完成通知位置",
  infoPositionHint: "info 级卡片（回复完成）出现的位置",
  infoCorner: "屏幕角落",
  infoCenter: "屏幕中央",
  actionCenterLabel: "需要你处理时居中显示",
  actionCenterHint: "关闭后，授权 / 等待输入等操作卡也走角落面板",
  infoTtlLabel: "完成卡片停留时长（秒）",
  infoTtlHint: "悬停会暂停计时",
  maxVisibleLabel: "角落最多显示条数",
  maxVisibleHint: "超过后自动挤掉最旧的",
  soundLabel: "操作类通知播放提示音",
  soundHint: "仅“需要你处理”的卡片发声",
  foregroundDelayLabel: "项目已在前台时的延迟（毫秒）",
  foregroundDelayHint: "你正盯着这个项目时不立即打扰",
  idleTeardownLabel: "闲置后回收界面（分钟，0 = 不回收）",
  idleTeardownHint: "长时间无通知时销毁 WebView，降低内存占用",

  // position & do not disturb
  sectionPosition: "位置与勿扰",
  tabPosition: "位置与勿扰",
  positionDesc: "角落、勿扰时段与静音项目",
  panelCornerLabel: "角落面板位置",
  panelCornerHint: "完成通知走角落时生效",
  cornerBottomRight: "右下",
  cornerTopRight: "右上",
  cornerBottomLeft: "左下",
  cornerTopLeft: "左上",
  respectShellLabel: "尊重全屏与勿扰",
  respectShellHint: "全屏应用、演示模式、专注助手开启时不弹窗，改为稍后补发",
  quietHoursLabel: "勿扰时段",
  quietHoursHint: "该时段内通知暂时保留，结束后自动补发",
  quietStart: "开始",
  quietEnd: "结束",
  mutedLabel: "静音项目",
  mutedHint: "这些项目不会弹通知",
  mutedEmpty: "还没有静音项目",
  mutePlaceholder: "项目目录名，例如 claudepop",
  muteAdd: "添加",
  muteRemove: "移除",

  // system
  sectionSystem: "系统",
  tabSystem: "系统",
  systemDesc: "开机自启、恢复默认与关于",
  autostartLabel: "开机自启",
  autostartHint: "登录 Windows 后自动启动守护进程",
  autostartFailed: "自启设置失败：{error}",
  resetLabel: "恢复默认设置",
  resetHint: "只重置 config.json，不卸载 hooks 或开机自启",
  resetButton: "恢复默认",
  resetConfirmText: "确定恢复所有设置为默认值？当前配置会被覆盖。",
  resetConfirmYes: "确定恢复",
  resetCancel: "取消",
  aboutLabel: "关于",
  aboutVersion: "版本 {version}",
  aboutRepo: "github.com/lucoo01/claudepop",
  aboutLicense: "MIT License",
} as const;

type Key = keyof typeof zh;

const en: Record<Key, string> = {
  close: "Close",
  closeAria: "Dismiss notification",
  cardAria: "{title}. {body}",
  alertHint: "Use the buttons to continue",
  expand: "Expand",
  collapse: "Collapse",
  clearOlder: "Clear {n} older notification(s)",
  clearOlderTitle: "These were pushed out by newer notifications; click to clear all",

  settingsTitle: "Claudepop Settings",
  settingsSubtitle: "Notification behaviour, appearance and do-not-disturb rules. Changes apply immediately.",
  loading: "Loading…",
  loadFailed: "Could not read config: {error}",
  saved: "Saved",
  saveFailed: "Save failed: {error}",
  pausedUntil: "Notifications paused until {time}",

  sectionAppearance: "Appearance",
  tabAppearance: "Appearance",
  appearanceDesc: "Theme and interface language",
  themeLabel: "Theme",
  themeHint: "Follow the system, or lock light / dark",
  themeSystem: "System",
  themeLight: "Light",
  themeDark: "Dark",
  localeLabel: "Language",
  localeHint: "UI language; card titles switch with it",
  localeSystem: "System",
  localeZh: "中文",
  localeEn: "English",

  sectionNotifications: "Notifications",
  tabNotifications: "Alerts",
  notificationsDesc: "Card position, timing and sound",
  infoPositionLabel: "Completion card position",
  infoPositionHint: "Where info cards (reply finished) appear",
  infoCorner: "Screen corner",
  infoCenter: "Screen centre",
  actionCenterLabel: "Centre action cards",
  actionCenterHint: "When off, permission / input cards use the corner panel too",
  infoTtlLabel: "Completion card duration (seconds)",
  infoTtlHint: "Hovering pauses the timer",
  maxVisibleLabel: "Maximum corner cards",
  maxVisibleHint: "Older cards are pushed out beyond this",
  soundLabel: "Play a sound for action cards",
  soundHint: "Only cards that need your action make a sound",
  foregroundDelayLabel: "Foreground project delay (ms)",
  foregroundDelayHint: "Avoid interrupting while you are looking at this project",
  idleTeardownLabel: "Tear down UI after idle (minutes, 0 = never)",
  idleTeardownHint: "Destroy the WebView after a long quiet period to save memory",

  sectionPosition: "Position & do not disturb",
  tabPosition: "Position",
  positionDesc: "Corner, quiet hours and muted projects",
  panelCornerLabel: "Corner panel position",
  panelCornerHint: "Used when completion cards go to the corner",
  cornerBottomRight: "Bottom right",
  cornerTopRight: "Top right",
  cornerBottomLeft: "Bottom left",
  cornerTopLeft: "Top left",
  respectShellLabel: "Respect fullscreen and focus assist",
  respectShellHint: "Defer cards during fullscreen, presentations or focus assist, then replay them",
  quietHoursLabel: "Quiet hours",
  quietHoursHint: "Notifications are held and replayed when the window ends",
  quietStart: "Start",
  quietEnd: "End",
  mutedLabel: "Muted projects",
  mutedHint: "These projects never notify",
  mutedEmpty: "No muted projects yet",
  mutePlaceholder: "Project folder name, e.g. claudepop",
  muteAdd: "Add",
  muteRemove: "Remove",

  sectionSystem: "System",
  tabSystem: "System",
  systemDesc: "Autostart, reset and about",
  autostartLabel: "Start with Windows",
  autostartHint: "Launch the daemon automatically after sign-in",
  autostartFailed: "Autostart change failed: {error}",
  resetLabel: "Reset settings",
  resetHint: "Resets config.json only; hooks and autostart stay",
  resetButton: "Reset",
  resetConfirmText: "Reset every setting to its default? The current config will be overwritten.",
  resetConfirmYes: "Reset now",
  resetCancel: "Cancel",
  aboutLabel: "About",
  aboutVersion: "Version {version}",
  aboutRepo: "github.com/lucoo01/claudepop",
  aboutLicense: "MIT License",
};

const dicts: Record<Lang, Record<Key, string>> = { zh, en };

let lang: Lang = "zh";

export function setLang(code: string): void {
  lang = code === "en" ? "en" : "zh";
  document.documentElement.lang = lang === "zh" ? "zh-CN" : "en";
}

export function t(key: Key, vars?: Record<string, string | number>): string {
  let text = dicts[lang][key] ?? dicts.zh[key] ?? key;
  if (vars) {
    for (const [name, value] of Object.entries(vars)) {
      text = text.replaceAll(`{${name}}`, String(value));
    }
  }
  return text;
}
