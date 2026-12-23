# Claudepop macOS 版实施计划

日期：2026-12-23　基线：v0.3.1（master b02e342）　目标版本：0.4.0

## 目标

macOS 上达到与 Windows 版同等的可用度：一行命令安装、通知正常显示且不抢焦点、开机自启、有新版本时提醒。

## 不做的事

- 不检测系统勿扰 / 专注模式（原因见“已验证的事实”第 6 条）。
- macOS 不做应用内自动替换，只提醒新版本。
- 不出 `.dmg`，不签名公证，不进 Homebrew。
- 不支持 Linux。
- 不实现 macOS 上的“跳回编辑器”：前端从 v0.3.1 起已没有按钮调用 `focus_project`。

## 已验证的事实

以下均在 `/tmp` 的项目副本里用 release 构建实测，机器为 Apple Silicon、macOS 27.2.1。

1. **编译不过。** [platform/mod.rs](../../../src-tauri/src/platform/mod.rs) 第 29–36 行把 `other` 模块声明了两次。删掉后 `cargo check` 通过。
2. **设为 Accessory 后不抢前台。** 加上 `set_activation_policy(Accessory)` 后，从 hook 拉起到卡片显示的 30 秒内前台应用一直是 VS Code，菜单栏不变，Dock 无图标；从守护进程打开的设置窗口仍能到最前并接受输入。
3. **`process_group(0)` 能让守护进程活下来。** 杀掉拉起它的整个进程组后，守护进程仍在运行，进程号、进程组号、会话号都是自己。
4. **卡片会同时出现在两个窗口里。** [panel.ts](../../../src/panel.ts) 和 [alert.ts](../../../src/alert.ts) 的 `listen("card", …)` 没传 `target`，在锁定的 `@tauri-apps/api` 2.13.0 里默认是 `Any` 监听器，Tauri 会把 `emit_to` 定向的事件也投递给它。实测：发给角落面板的卡片同时出现在居中告警里，反过来也一样。这段逻辑与平台无关，从第一个提交起锁定的就是这个版本，**Windows 上理论上同样受影响，但我没有在 Windows 上验证**。
5. **首张卡片有延迟。** hook 触发到卡片可见约 3 秒（首次创建 WebView）。之后已有窗口时，新窗口 1 秒内就绪。
6. **勿扰状态读不到。** 系统勿扰数据在 `~/Library/DoNotDisturb/DB/`，该目录受系统保护，读取被拒，需要“完全磁盘访问”权限。窗口标题同理需要“屏幕录制”权限，所以后台程序不应依赖。
7. **可用的接口。** 空闲时间（`CGEventSource`）、前台应用（`NSWorkspace`）在本机实测可用，且不需要任何权限。
8. **无法签名公证。** 本机没有 Developer ID Application 身份，只能不签名分发。
9. **默认配置是操作卡居中**（`action_center: true`），信息卡在角落。

## 分发方式

与 Windows 一致：发布一个单文件二进制加一个安装脚本。

- Release 资产新增 `claudepop-macos-universal.tar.gz`，内含 Universal 二进制（Apple Silicon + Intel）。
- `install.sh` 下载后解压到 `~/.local/bin/claudepop`。用 `curl` 下载的文件不带隔离属性，不签名也能直接运行。
- 不出 `.dmg` 的原因：未签名的 `.dmg` 会被 Gatekeeper 拦住，用户要手动去“隐私与安全性”里放行。

## 实施步骤

每一步结束都运行 `cd src-tauri && cargo test` 和 `npm run build`，两个都必须通过。

### 1. 修复编译 → 平台骨架

- 改 `src-tauri/src/platform/mod.rs`：`macos` 用 `mod macos`，其余非 Windows 平台才用 `mod other`。
- 新建 `src-tauri/src/platform/macos.rs`，先全部返回放行默认值。
- 验证：`cargo test` 在 macOS 上通过。

### 2. 事件只投递到目标窗口

- 改 `src/panel.ts`、`src/alert.ts`：`card` 和 `replace` 两个监听器加上 `{ target: { kind: "WebviewWindow", label: "panel" | "alert" } }`。`config-changed` 是广播，不动。
- 验证：`claudepop demo` 只有角落一张信息卡、居中一张操作卡；再发一条 Stop 事件，居中窗口内容不变。

### 3. 不抢前台

- 改 `src-tauri/src/main.rs` 的 `base_builder`：macOS 下调用 `set_activation_policy(Accessory)`。
- 验证：用采样脚本确认 hook 触发后 30 秒内前台应用不变。

### 4. hook 拉起的守护进程脱离进程组

- 改 `src-tauri/src/hook_mode.rs` 非 Windows 分支：引入 `std::os::unix::process::CommandExt`，加 `cmd.process_group(0)`。
- 验证：杀掉拉起它的进程组后 `ps` 仍能看到守护进程。

### 5. macOS 上更新只提醒

- 改 `src-tauri/src/update.rs`：`UpdateInfo` 增加 `installable` 字段（Windows 为 true）；`install_update` 在非 Windows 上直接返回错误。
- 改 `src-tauri/src/i18n.rs`：增加一句“重新运行安装脚本即可升级”的卡片文案。
- 改 `src/settings.ts`、`src/i18n.ts`：`installable` 为 false 时不显示“立即更新”按钮，状态栏显示上面那句话。
- 验证：`tsc` 通过；代码走查两条分支。

### 6. 开机自启

- 改 `src-tauri/src/autostart.rs`，macOS 分支：以 `~/Library/LaunchAgents/com.lucoo01.claudepop.plist` 为准（`RunAtLoad`，参数 `daemon`）。开启时写入，关闭时删除文件；沿用现有的开发构建路径检查。
- 改 `src-tauri/src/main.rs`、`print_help`：增加子命令 `claudepop autostart on|off`，供安装脚本调用。
- 改 `src/i18n.ts`：`autostartLabel`、`autostartHint` 去掉“Windows”字样。
- 验证：plist 生成函数加单元测试；手动开启后 `plutil -lint` 通过，`launchctl bootstrap` 能拉起守护进程。

### 7. macOS 平台集成

- 写完 `src-tauri/src/platform/macos.rs`，风格与 `platform/windows.rs` 一致，直接声明系统函数，只新增 `libc` 一个 macOS 专用依赖：
  - 全屏检测：`CGWindowListCopyWindowInfo`，存在铺满某块屏幕的普通层级窗口即视为全屏。
  - 勿扰检测：恒为 false。
  - 空闲时间：`CGEventSourceSecondsSinceLastEventType`。
  - 本地时间：`localtime_r`。
  - 提示音：`AudioServicesPlaySystemSound`。
  - 前台项目识别：恒为 false。读不到窗口标题就无法确认前台窗口属于哪个项目；猜错的后果是把用户想看的通知丢掉，比多显示一张卡片更糟。
- `Cargo.toml` 加 macOS 专用依赖 `libc`。
- 验证：矩形判断函数加单元测试；手动进入全屏后发通知，卡片被延后，退出全屏后补发。

### 8. 安装脚本

- 新建 `install.sh`，参数对齐 `install.ps1`：`--version`、`--no-autostart`、`--exe`、`--uninstall`。
- 安装流程：定位本地构建或下载 Release → 停掉运行中的守护进程 → 复制到 `~/.local/bin/claudepop` → `claudepop install` → `claudepop autostart on` → 后台启动守护进程。
- 卸载流程：`claudepop uninstall` → `claudepop autostart off` → 停进程 → 删除文件。配置保留。
- 验证：用隔离的 `HOME` 跑一遍安装和卸载，检查 hooks、plist、进程和文件。

### 9. 打包与 CI

- 改 `src-tauri/tauri.conf.json`：`bundle.icon` 加入 `icons/icon.icns`、`icons/icon.png`。
- 改 `.github/workflows/release.yml`：增加 `macos` job，构建 `--target universal-apple-darwin --no-bundle`，打包并上传 `claudepop-macos-universal.tar.gz`。
- 验证：本机 `npx tauri build --no-bundle` 产出 arm64 二进制；Universal 包由 CI 首次发版时确认。

### 10. 文案与版本号

- `README.md`、`README.zh-CN.md`：平台说明、macOS 安装命令、系统要求、配置与日志路径、自启方式、已知限制、从源码构建。
- `website/src/content/zh.ts`、`en.ts`：平台说明、平台问答、`meta` 行；`website/src/lib/site.ts` 的 `VERSION`；`changelog.ts` 加 0.4.0。
- 版本号改 0.4.0：`package.json`、`package-lock.json`、`tauri.conf.json`、`Cargo.toml`、`Cargo.lock`。
- 验证：全仓搜索 `0.3.1` 无遗漏；`npm run build` 和 website 的构建通过。

## 需要你手动确认的项

自动化做不了的：

1. 卡片弹出后在编辑器里继续打字，输入不中断；点卡片上的“忽略”不切走编辑器。
2. 托盘菜单可用；从托盘打开设置，窗口在最前且能输入。
3. 进入全屏应用后通知被延后，退出后补发。
4. 在 Windows 上跑一次第 2 步之后的版本，确认卡片不再重复出现。

## 风险

- 第 2 步会改变 Windows 上的行为（修掉重复卡片）。如果在 Windows 上表现不同，需要回退这一步单独排查。
- Intel Mac 只能由 CI 构建，手头没有机器实测。
- 首张卡片约 3 秒的延迟是 WebView 冷启动，本次不处理。
- GitHub 上当前的“最新 Release”是 v0.3.0，v0.3.1 只有提交没有发版。

## 提交与发版

已全部完成：

- PR #1 压缩合并到 master（`958730c`），打了 `v0.4.0` 标签并推送。
- Release：`claudepop-macos-universal.tar.gz`、`claudepop.exe`、`Claudepop_0.4.0_x64-setup.exe`。
- CI 的 macOS 任务改用 `macos-15-intel`（GitHub 的 arm64 Runner 容量不足会 15 分钟超时放弃），并加了 `workflow_dispatch` 可按已有标签重跑。
- 发布后实测发现并修复 `install.sh` 下载路径的 bug：临时目录在 `$(...)` 子 shell 里被 `trap` 提前清理，且提示文字混进了返回值（`c30eebd`）。
- 官网用 `CLOUDFLARE_ACCOUNT_ID=4011b87b6b3ec480d4a67ffd0c8a4ecf` 部署（账户「王建龙」），并写进了 `website/wrangler.jsonc`；线上已验证 v0.4.0 与 macOS 下载、安装命令。

## 实施记录

10 步全部完成，提交在分支 `macos-support` 上，已变基到 v0.3.2（e4ad977）。

### 与计划的出入

- **第 3 步比预想的复杂，“不抢前台”需要两道措施。**
  - 设为 Accessory 只解决了菜单栏和 Dock。实测还发现：卡片出现约两秒后，守护进程会成为活动应用，编辑器失去键盘焦点；点击卡片同样如此。窗口框架里 `focusable(false)` 在 macOS 上只让窗口“不能成为按键窗口”，并不能阻止应用被激活。
  - 新增 [activation.rs](../../../src-tauri/src/activation.rs)：每 100 ms 检查一次，一旦发现自己是活动应用（设置窗口打开时除外），就把焦点交还给用户刚才所在的应用。触发激活的具体调用在窗口框架内部，没有定位到，所以没有从源头堵，而是统一兜底。
  - `Builder::setup` 只保留最后一个回调，第一版把策略设置单独挂在一个 `.setup()` 上，被后面的覆盖而从未执行，是运行验证时才发现的。
- **第 7 步的前台项目识别改为恒为 false**（原因见上）。
- **计划外新增**：
  - 系统语言读取（`CFLocaleCopyPreferredLanguages`）。hook 和 LaunchAgent 拉起的守护进程没有 `LANG`，原来的环境变量判断会让中文系统的用户看到英文界面。
  - `generate_context!()` 收敛为一次调用。它在不带 `custom-protocol` 特性时会内嵌一份 Info.plist，原来三处调用导致 `cargo test` 和普通 `cargo build` 在 macOS 上链接失败。
  - 安装脚本启动守护进程后轮询状态，而不是固定等 0.6 秒。
- **上游 v0.3.1 移除了 `focus_project`**，macOS 实现随之不再提供。

### 验证结果

机器：Apple Silicon，macOS 27.2.1。

| 项目 | 结果 |
| --- | --- |
| `cargo test` | 75 个通过 |
| 前端 `npm run build`、官网 lint 与构建 | 通过 |
| `install.sh`（隔离 HOME，本地构建） | 二进制、3 条 hook、LaunchAgent plist 均正确，`plutil` 校验通过 |
| 关闭终端后守护进程存活 | 通过（伪终端模拟） |
| launchd 加载 LaunchAgent | 通过，无 `LANG` 环境下仍按系统语言渲染 |
| hook 拉起的守护进程脱离进程组 | 通过 |
| 卡片只出现在目标窗口 | 通过 |
| 卡片显示期间编辑器保持前台 | 通过（守卫交还焦点后逐次采样，release 二进制） |
| 设置窗口打开后保持焦点 | 通过（`--settings`，守卫不接管） |
| 官网安装区块 | Mac / Windows 访客及手动切换四种组合的状态与渲染均正确 |

### 一个测量上的教训

排查“是否抢前台”时，前几轮用一个常驻的小工具持续采样，结论一直是“前台没变”，后来才发现该工具没有运行事件循环，读到的是缓存的旧值。改为每次新启动进程读取后，才看到真实情况。当时我把那两次异常归因为“可能有人点了卡片”，这个判断是错的。

### 仍未验证

- 全屏检测只有单元测试覆盖，没有在全屏应用前实测。
- 点击卡片、点击菜单栏图标（左键打开设置、右键菜单）没有可靠的自动化手段，需要手动确认。
- 菜单栏图标左键打开设置、菜单只在右键，是上游为 Windows 定的交互；Mac 用户习惯左键出菜单，是否在 macOS 上改回左键出菜单需要你决定。
- Intel 构建由 CI 产出，没有真机实测。
- Windows 上没有运行过这次改动（卡片重复的修复理论上同样生效）。
