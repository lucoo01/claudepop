<div align="center">

<img src="src-tauri/icons/icon.svg" width="88" height="88" alt="Claudepop 图标" />

# Claudepop

**Claude Code 的桌面通知面板。**

Claude 跑完了？角落一张卡片。Claude 卡在等你？屏幕正中的大卡片。

[官网](https://claudepop.codx.cc) · [下载](https://github.com/lucoo01/claudepop/releases/latest) · [English](README.md)

[![Release](https://img.shields.io/github/v/release/lucoo01/claudepop?label=release)](https://github.com/lucoo01/claudepop/releases)
[![Platform](https://img.shields.io/badge/platform-Windows%2011%20%7C%20macOS-0078D6)](#系统要求)
[![License](https://img.shields.io/badge/license-MIT-blue.svg)](LICENSE)

</div>

---

## 为什么需要 Claudepop

Claude Code 跑在终端里、VS Code 等 IDE 插件里，或者桌面应用里，通常还是在你忙着别的窗口时在后台跑。于是就有了这些熟悉的麻烦：

- **一切走就失联。** Claude 跑完了，或者停在权限确认上，却没有任何东西告诉你。
- **系统 Toast 不是为这个设计的。** 固定在角落、几秒就消失，所有事件都被压成一句话。
- **多个会话混在一起。** 到底是哪个窗口在等你？
- **所有通知一样吵。** 完成提示刷屏，真正卡住你的那条反而被淹没。

Claudepop 常驻一个轻量守护进程，通过 Claude Code hooks 接收事件，自己绘制卡片：完成类通知安静地堆在角落，阻塞类通知用居中的大卡片一直等你处理。

无论 Claude Code 跑在哪里都适用：hooks 写在用户级 `~/.claude/settings.json`，Claude Code 在终端、VS Code 等 IDE 插件和桌面应用中都会读取同一份配置。云会话不读本地设置，不适用。

## 功能

- **两级紧急度。** 完成通知在角落面板堆叠；阻塞通知（权限确认、等待输入、选项确认）居中显示，直到你关掉。
- **卡片可读。** 状态图标、项目名胶囊 + 完整路径、对话标题、Markdown 正文，可展开 / 收起；表面带内描边与微渐变。
- **多会话感知。** 按「会话 + 事件类型」去重，两个显示区域之间也不会重复。
- **勿扰做得完整。** 尊重全屏应用、Windows 专注助手、勿扰时段、静音项目和全局暂停；被延后的通知会在条件解除后补发。
- **位置随你。** 四角、上中 / 下中，或把面板拖到任意位置；不透明度和字号也能调。
- **从不抢焦点。** 两个窗口都不激活，通知只是提醒：点击不会打开、关闭或重排你的编辑器窗口。
- **同步到你所在的地方。** 可选的飞书 / 企业微信群机器人 webhook，把每条显示出来的通知镜像到群里。
- **可搜索的通知历史。** 显示过的卡片会保存在本机（最近 500 条），在设置里可搜索、可清空。
- **项目规则。** 按项目覆盖静音、停留时长、提示音，以及通知同步到哪个机器人。
- **双语界面**（中文 / English）、浅色 / 深色 / 跟随系统主题，内置更新检查。
- **占用很小。** 空载常驻内存约 26 MB；WebView 在首条通知时才创建，闲置后可回收。

## 安装

### 一行命令（推荐）

Windows（PowerShell）：

```powershell
iwr https://raw.githubusercontent.com/lucoo01/claudepop/master/install.ps1 -OutFile "$env:TEMP\claudepop-install.ps1"
powershell -ExecutionPolicy Bypass -File "$env:TEMP\claudepop-install.ps1"
```

脚本会下载最新 Release，安装到 `%LOCALAPPDATA%\Programs\Claudepop`，写入 Claude Code hooks，注册开机自启并启动守护进程。常用参数：`-Version v0.5.1` 指定版本，`-NoAutostart` 不注册开机自启。

macOS（终端）：

```bash
curl -fsSL https://raw.githubusercontent.com/lucoo01/claudepop/master/install.sh | bash
```

脚本会下载最新 Release（Apple Silicon 和 Intel 共用一个文件），安装到 `~/.local/bin/claudepop`，写入 hooks，注册 LaunchAgent 并启动守护进程。常用参数：`--version v0.5.1` 指定版本，`--no-autostart` 不注册开机自启。

**装完请重启 Claude Code 会话** —— hooks 只对新会话加载。

### 手动安装

从 [Releases](https://github.com/lucoo01/claudepop/releases/latest) 下载 `claudepop.exe`（Windows）或 `claudepop-macos-universal.tar.gz`（macOS），然后运行一次 `claudepop install` 注册 hooks。

### 系统要求

- Windows 11（自带 WebView2）。Windows 10 需要先安装 WebView2 运行时。
- macOS Apple Silicon，已在 macOS 27 上实测。同一个 Release 文件里也包含 Intel 版本，由 CI 构建，没有在真机上测过。
- Linux：接口已预留，尚未实现。

### macOS 上的不同之处

- **不检测系统的专注模式 / 勿扰。** macOS 不对外公开这个状态，请用 Claudepop 自己的勿扰时段和暂停；全屏应用仍然会被识别。
- **「正在看这个项目就不打扰」的规则不生效。** 把窗口和项目对上号需要“屏幕录制”权限，所以完成卡片总是会显示。
- **没有应用内更新。** 有新版本时会提醒你，重新运行安装命令即可升级。
- **守护进程启动后第一张卡片要等约 3 秒**，这是 WebView 的启动时间。

## 使用

| 命令 | 作用 |
| --- | --- |
| `claudepop` | 启动后台守护进程 |
| `claudepop --settings` | 打开设置窗口 |
| `claudepop demo` | 预览示例卡片 |
| `claudepop status` | 守护进程状态与待投递数量 |
| `claudepop install` | 只注册 Claude Code hooks |
| `claudepop uninstall` | 移除 hooks 与旧的通知器 |
| `claudepop autostart on\|off` | 开机自启开关（安装脚本使用） |

托盘菜单：设置 · 暂停 1 小时 · 恢复 · 显示待处理 · 退出。

## 通知的表现

| 级别 | 触发 | 默认表现 |
| --- | --- | --- |
| Info | `Stop`、`SubagentStop` | 角落面板，6 秒，悬停暂停，最多堆叠 4 张 |
| Action | 权限确认、等待输入、选项确认、子代理需要输入 | 居中卡片，直到你关掉 |

每张卡片都显示项目、对话标题和 Markdown 正文。显示位置、停留时长、最大条数、提示音和外部同步都在设置里。

### 飞书 / 企业微信同步

设置 → 通知 → 外部同步。填入飞书或企业微信群机器人的 webhook 地址，留空即关闭；每个输入框旁都有 **测试** 按钮。消息包含项目、标题、正文和工作目录。被静音、暂停或勿扰时段挡下的通知不会外发。

## 工作原理

```
Claude Code hook（stdin JSON）
  └─ claudepop.exe hook ── 长度前缀帧 ──▶ \\.\pipe\claudepop-v1
        │ 连不上 → 落 spool 并拉起独立守护进程
        ▼
  守护进程（Tauri 2，托盘常驻）
    ├─ pipe.rs     帧协议（多会话并发不串包）
    ├─ spool.rs    守护进程重启也不丢通知
    ├─ rules.rs    去重 / 勿扰 / 全屏 / 前台 / 静音
    ├─ enrich.rs   last_assistant_message 优先，transcript 尾部兜底
    ├─ webhook.rs  可选的飞书 / 企业微信转发
    └─ windows     角落面板 + 居中告警卡
```

三个关键设计：

1. **长度前缀帧，而不是 JSONL。** 多个会话同时触发 hook 时，裸 JSON 行会互相插入；帧不会。
2. **角落只有一个连续面板，卡片之间零间距。** 窗口矩形严格等于绘制区域，没有吞掉点击的透明死区，也就不需要全局鼠标钩子。
3. **hook 走 exec form**，不经 shell。相比 PowerShell 包装脚本省掉 200–600 ms 冷启动。

## 配置

所有设置都在 `%APPDATA%\claudepop\config.json`，也可以直接在设置窗口里改。开机自启以注册表 `HKCU\Software\Microsoft\Windows\CurrentVersion\Run\Claudepop` 为准。macOS 上设置在 `~/Library/Application Support/claudepop/config.json`，开机自启以 `~/Library/LaunchAgents/com.lucoo01.claudepop.plist` 为准。

日志：`%LOCALAPPDATA%\claudepop\logs\daemon.log`（超过 1 MiB 轮转）。程序是 GUI 子系统应用，出问题时看这个文件。macOS 上是 `~/Library/Application Support/claudepop/logs/daemon.log`。

## 从源码构建

需要 Rust 1.77+、Node 18+，Windows 上另需 MSVC + Windows SDK + WebView2，macOS 上另需 Xcode Command Line Tools。

```bash
npm install
npm run tauri:build   # → src-tauri/target/release/claudepop.exe，macOS 上是 …/release/claudepop
```

macOS 上运行 `./install.sh` 可以安装这个本地构建；构建命令加上 `--target universal-apple-darwin` 可以产出与 Release 相同的 Intel + Apple Silicon 文件。

运行测试（帧协议并发、规则引擎、国际化、勿扰时段、transcript 解析、设置合并、webhook 消息、版本比较）：

```bash
cd src-tauri && cargo test
```

## 隐私

所有处理都在本机完成：hook 解析、transcript 读取、去重和渲染。唯一的对外流量是向 GitHub Releases 检查更新（以及更新时的下载），再加上你自己配置的可选飞书 / 企业微信 webhook。详见[隐私政策](https://claudepop.codx.cc/zh/privacy/)。

## 许可证

[MIT](LICENSE) © lucoo01

Claude 是 Anthropic, PBC 的商标。Claudepop 是独立项目，与 Anthropic 无隶属或背书关系。
