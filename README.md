# Claudepop

Claude Code 的桌面通知面板：**把「Claude 需要你」从终端搬到你眼前，并且位置、样式、时长、交互全部可控。**

> Windows 已实测；架构跨平台，macOS / Linux 尚未实现。

## 它解决什么问题

用 Claude Code 干活时，真正的痛点不是完全没有通知，而是：

1. **切走就失联** —— 你在浏览器、聊天窗口或别的项目里，Claude 跑完了、或卡在权限确认上，你不知道。
2. **系统 Toast 不好用** —— 固定右下、约 5 秒消失、样式锁死；专注模式直接吞掉；「需要授权」这种阻塞事件也只能弹一句话。
3. **多会话分不清** —— 同时开几个 Claude Code，不知道哪个窗口正在等你。
4. **该打扰和不该打扰分不开** —— 完成提示满屏飞，真正卡住你的那条却容易漏。

Claudepop 的做法：常驻一个轻量守护进程，通过 Claude Code hooks 接收事件，自己绘制通知卡片。

- **完成类**（`Stop` / `SubagentStop`）：角落小卡片，6 秒自动消失，悬停暂停。
- **阻塞类**（权限确认 / 等待输入 / 需要选择）：居中大卡片，直到你处理。
- 多会话去重；全屏、专注助手、项目已在前台且你正在输入时自动不打扰。

```
hook 4ms 投递 ──▶ 常驻守护进程 ──▶ 自绘卡片（角落 / 居中）
```

## 为什么不是 Windows Toast

| | 系统 Toast | Claudepop |
|---|---|---|
| 位置 | 固定右下 | 跟随项目窗口所在屏，可角落或居中 |
| 时长 | ~5s，系统决定 | 悬停暂停 / 直到你处理 |
| 样式 | 模板锁死 | 完全自绘 |
| 专注模式 | 直接吞掉 | 自己判断并合并，解除后补发 |
| 需要授权时 | 只能弹一句话 | 大卡片 + 操作按钮 |

## 架构

```
Claude Code hook (stdin JSON)
  └─ claudepop.exe hook ── 长度前缀帧 ──▶ \\.\pipe\claudepop-v1
        │ 连不上 → 落 spool + DETACHED 拉起 daemon → 仍 exit 0
        ▼
  daemon (Tauri 2, 托盘常驻)
    ├─ pipe.rs     帧协议（多会话并发不串包）
    ├─ spool.rs    守护进程不在时也不丢
    ├─ rules.rs    去重 / 勿扰 / 全屏 / 前台 / 静音
    ├─ enrich.rs   last_assistant_message 优先，transcript 尾部兜底
    └─ 两个窗口：corner 面板 + center 告警卡
```

三个关键设计：

1. **长度前缀帧**，不是 JSONL。多个会话同时触发 hook 时裸 JSONL 会串包。
2. **角落只用一个连续面板**，卡片间 0 间距。窗口矩形严格贴合面板，因此没有透明死区，不需要 `ignore_cursor_events` 或全局鼠标钩子。
3. **hook 走 exec form**（`args` 字段），不经 shell。相比 PowerShell 版省掉 200–600ms 冷启动。

## 安装（普通用户）

无需 Rust / Node，直接下载最新 Release：

```powershell
iwr https://raw.githubusercontent.com/lucoo01/claudepop/master/install.ps1 -OutFile "$env:TEMP\claudepop-install.ps1"
powershell -ExecutionPolicy Bypass -File "$env:TEMP\claudepop-install.ps1"
```

脚本会自动下载最新 Release 的 `claudepop.exe`，然后：

1. 复制到 `%LOCALAPPDATA%\Programs\Claudepop`；
2. 写入 Claude Code hooks；
3. 注册开机自启；
4. 启动守护进程。

指定版本：加 `-Version v0.3.0`。

**更新到新版**：程序默认每 24 小时自动检查一次 GitHub Releases，发现新版本会在角落弹出提醒；也可以打开 **设置 → 系统 → 软件更新**，点击「检查更新」并「立即更新」，下载后自动替换并重启守护进程，`config.json` 设置保留。也可以再次运行上面两条安装命令手动更新。

**会移除旧的 `claude-notify` 条目**（Python 版 exe 和 PowerShell 版 `notify.ps1` 都识别），否则一次事件会弹两次。

装完**重启 Claude Code 会话**（hooks 只对新会话加载）。

## 构建（开发者）

需要 Rust 1.77+、Node 18+、MSVC + Windows SDK、WebView2（Win11 自带）。

```bash
npm install
npm run tauri:build     # 产物：src-tauri/target/release/claudepop.exe
```

从源码安装（默认优先使用本地构建；找不到时自动下载 Release）：

```powershell
powershell -ExecutionPolicy Bypass -File install.ps1
```

## 卸载

```powershell
powershell -ExecutionPolicy Bypass -File uninstall.ps1
```

## 用法

```bash
claudepop              # 启动守护进程
claudepop demo         # 预览卡片（已运行时转发给守护进程）
claudepop --settings   # 设置窗口
claudepop status       # 守护进程状态 + 待投递数量
claudepop install      # 只写 hooks（不动自启）
claudepop uninstall    # 移除自身与旧通知器条目
```

托盘菜单：设置 / 暂停 1 小时 / 恢复 / 显示待处理 / 退出。

## 通知分级

| 级别 | 触发 | 默认表现 |
|---|---|---|
| info | `Stop`、`SubagentStop` | 角落面板，6 秒，悬停暂停，最多 4 张后自动挤掉最旧的 |
| action | `Notification`：`permission_prompt` / `idle_prompt` / `elicitation_*` / `agent_needs_input` | 居中大卡片，直到点击或 Esc |

完成通知的位置（屏幕中央、四角或上中 / 下中）、停留时长、最大条数都可以在设置里调整；关闭「操作卡居中」后，操作卡也走角落面板。

通知也可以同步到飞书 / 企业微信群机器人：在「设置 → 通知 → 外部同步」填写 webhook 地址（留空即关闭），每个地址旁有「测试」按钮。被勿扰、静音或暂停挡下的通知不会外发。

通知窗口（520px 宽）顶部显示项目名与完整路径；标题取 Claude 的对话标题（`ai-title`，回退到最后一条用户输入），正文按 Markdown 渲染；默认折叠约 3 行，可展开查看全部内容。角落面板可按住卡片顶部拖动到任意位置并记住位置；重新选择角落可复位。

不弹或延后的情况（可在设置里关）：全屏应用、演示模式、专注助手、勿扰时段、项目已在前台且你正在输入、项目已静音、全局暂停中。被延后的通知会在条件解除后自动补发（守护进程每分钟检查一次）。

## 设置

设置窗口分四组：

- **外观**：主题（跟随系统 / 浅色 / 深色）、语言（跟随系统 / 中文 / English）、面板不透明度（默认 100% 不透明）。
- **通知**：完成通知位置、操作卡居中、完成卡片停留时长、最大可见条数、提示音、前台延迟、闲置回收。
- **位置与勿扰**：面板位置（四角与上中 / 下中）、尊重全屏与勿扰、勿扰时段、静音项目增删。
- **系统**：开机自启、自动检查更新、检查更新 / 立即更新、恢复默认设置、版本与项目链接。

修改立即生效，无需重启。语言切换会同步卡片标题、托盘菜单与设置窗口标题。

## 配置

`%APPDATA%\claudepop\config.json`，或通过设置窗口修改。开机自启以注册表 `HKCU\...\Run\Claudepop` 为准，不写入配置文件。

## 日志

`%LOCALAPPDATA%\claudepop\logs\daemon.log`，超过 1 MiB 轮转。

GUI 子系统程序不输出到终端，排查问题看这个文件。

## 已知边界

- Windows 已实测；macOS / Linux 只有接口与安全默认实现，未实现、未验证。
- 常驻内存约 26 MB（空载）；WebView 窗口仅在首条通知时创建。
- 自定义强调色 / 字号未做；本轮主题只有跟随系统 / 浅 / 深。
- `install.ps1`、`--help` 等 CLI 与安装器文案仍为中文；界面（卡片 / 托盘 / 设置）已中英双语。
- 权限批准（卡片内直接 Allow/Deny）留给 V2；当前只做通知 + 跳转。

## 测试

```bash
cd src-tauri && cargo test   # 58 项：帧协议并发、规则引擎、i18n、勿扰时段、transcript 解析、settings 合并、版本比较
```

`CLAUDEPOP_CLAUDE_HOME` 可把 install/uninstall 指向临时目录，避免改动真实配置。

## 许可证

[MIT](LICENSE)
