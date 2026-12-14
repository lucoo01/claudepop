# Claudepop v0.2 设计（评审修订版）

日期：2026-12-14
范围：国际化、主题、设置页重做、卡片/文案打磨，并修复现有无效配置项。

## 目标

在不引入新依赖、不换前端框架的前提下：

1. 界面支持中文 / English，默认跟随系统，可手动覆盖。
2. 主题支持跟随系统 / 浅色 / 深色，保存后实时生效。
3. 设置页按「外观 / 通知 / 位置与勿扰 / 系统」分组重做。
4. 让设置页上的每个控件都真实生效，修掉现有 5 个无效项。
5. 打磨卡片、告警卡与文案。

## 非目标

- 不国际化 `install.ps1`、`--help` 等 CLI/安装器文案（保留中文）。
- 不新增 macOS/Linux 平台集成；新平台能力返回安全默认。
- 不引入 Preact/Lit/i18next 等新依赖。
- 不做自定义强调色、透明度、字号。

## 配置模型

`Config` 新增字段（全部 `serde(default)`，旧配置兼容）：

| 字段 | 取值 | 默认 |
|---|---|---|
| `theme` | `system` / `light` / `dark` | `system` |
| `locale` | `system` / `zh-CN` / `en-US` | `system` |
| `info_ttl_ms` | 2000–30000 | `6000` |
| `max_visible` | 1–6 | `4` |
| `panel_corner` | `bottom-right` / `top-right` / `bottom-left` / `top-left` | `bottom-right` |
| `quiet_hours_enabled` | bool | `false` |
| `quiet_start` / `quiet_end` | `HH:MM` | `22:00` / `07:00` |

校验：非法 `theme`/`locale`/`panel_corner` 在读取时回退默认；`info_ttl_ms`、`max_visible` 做范围钳制。

开机自启以注册表 `HKCU\Software\Microsoft\Windows\CurrentVersion\Run\Claudepop` 为准，不写入 config。

## 国际化

- Rust：`i18n.rs` 提供 `Lang { Zh, En }`、`Strings`（卡片标题、动作按钮、托盘菜单、设置窗口标题、demo 文案）。
- 前端：`src/i18n.ts` 提供 `t(key)` 与中英字典（设置页、关闭/溢出/Esc 提示、关于）。
- `locale = system`：Windows 调 `GetUserDefaultUILanguage`（kernel32，LANGID 主语言 0x04 → 中文，其余 → 英文）；Unix 读 `LANG/LC_ALL`。
- 窗口 URL 携带 `theme`、`lang`，前端首帧同步应用；`get_ui` 返回解析后的准确值。
- 保存语言：重建托盘菜单、更新设置窗口标题、广播 `config-changed`；设置页重载。

## 主题

- `main.ts` 启动时先读 URL `theme` 同步设置 `<html data-theme>`，避免首帧闪烁。
- CSS 顺序：`:root` 深色默认 → 系统浅色媒体查询（仅无 `data-theme` 时）→ `:root[data-theme="light"|"dark"]` 强制覆盖 → 高对比度媒体查询（选择器必须用 `:root, :root[data-theme]`，避免被强制主题覆盖）。
- 保存主题后广播事件，三个视图实时切换。

## 设置页

四组，单列，最大宽度约 640px：

1. **外观**：主题、语言。
2. **通知**：完成通知位置（角落/中央）、操作卡居中、完成卡片停留时长（秒）、最大可见条数、操作类提示音、前台延迟。
3. **位置与勿扰**：面板角落、尊重全屏与勿扰、勿扰时段（开关 + 起止）、静音项目（输入添加 + 列表移除）。
4. **系统**：开机自启、恢复默认（页面内自绘确认）、关于（版本/仓库/MIT）。

交互：修改即保存，右上角短暂显示「已保存」；语言变更后重载设置页。

## 现有无效配置项的处置（评审核心修订）

| 配置 | 处置 |
|---|---|
| `info_position` | 接线：`decide` 按配置返回 `ShowCenter` / `ShowCorner`；`alert.ts` 为 info 卡增加 TTL 计时与悬停暂停，保证居中完成通知会自动消失 |
| `action_center` | 接线：为 false 时操作卡走 panel；panel 整体点击打开项目，Esc 关闭 |
| `foreground_delay_ms` | 接线：替换 `decide` 里硬编码的 `idle_secs < 2` |
| `sound` | 接线：操作卡出现时 Windows 调 `MessageBeep`（user32），其他平台 no-op |
| `idle_teardown_minutes` | 接线：daemon 后台每 60s 检查，空闲超时且窗口不可见时关闭 WebView；下次通知由 `reveal` 重建 |

## 勿扰补发

- `Env` 增加 `quiet_hours`，命中时 `Defer`。
- daemon 后台维护线程每 60s 检查：若不再暂停、不在勿扰时段、且 shell 未抑制，则 `flush_pending`。
- 这同时修复现有「全屏解除后不自动补发」的问题；README 表述与实现保持一致。

## 运行时数据流

- 创建窗口 URL：`index.html?view=<v>&theme=<t>&lang=<l>&max_visible=<n>`。
- `get_ui`：返回 `{ theme, lang, max_visible, version }`。
- `save_config(app, config)`：保存 → 重建托盘菜单 → 更新设置窗口标题 → 广播 `config-changed`。
- `reset_config(app)`：保存 `Config::default()`，复用上述刷新逻辑，返回默认配置。
- `get_autostart` / `set_autostart`：Windows 用 `reg.exe`；路径含空格时按 `install.ps1` 的方式加引号；若当前 exe 在 `target/` 下则拒绝写入并返回错误。
- 前端 `main.ts` 在 `get_ui` 完成后再加载视图模块，确保设置页文案语言正确。

## UI / 文案

- 卡片网格改为 `auto 1fr auto`，左侧 3px 强调条（info 橙 / action 红）。
- 关闭按钮、aria、溢出行走 `t()`。
- 中文：`需要授权` → `需要你授权`；英文对应 `Permission needed`。
- 信息卡移除未使用的「打开」动作，整卡点击打开项目。
- 告警卡底部显示 `Esc 关闭` / `Press Esc to dismiss`。

## 文件改动

新增：
- `src-tauri/src/i18n.rs`
- `src-tauri/src/autostart.rs`
- `src/i18n.ts`
- `src/theme.ts`
- `src/ui.ts`

修改：
- `src-tauri/src/{config,enrich,daemon,rules,tray,windows,main}.rs`
- `src-tauri/src/platform/{mod,windows}.rs`
- `src/{main,panel,alert,settings,styles.css}`
- `index.html`、`README.md`

## 验证

- `cargo test`：配置默认值/钳制、勿扰跨午夜、语言解析、规则映射。
- `npm run build`：`tsc --noEmit` + Vite。
- 手动：`demo` 两种语言/主题；设置页逐项；静音增删；自启开关；恢复默认；勿扰时段。
- 不破坏现有 45 项 Rust 测试。
