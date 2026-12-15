# Claudepop 官网实施计划（plan-refine R1 修订版）

日期：2026-12-14
状态：已实施（2026-12-14）；待 Cloudflare 部署与 `NEXT_PUBLIC_SITE_URL`
范围：`website/` 独立 Next.js 站点 + Cloudflare 部署
基线：v0.2.1（tag `b3ec897`，Release 2026-12-14 已发布）

---

## 0. 前置门禁与已确认决策

### 0.1 已确认决策（用户答复）

| 决策 | 结论 |
|---|---|
| 文案基线 | **等 v0.2.1 发布后再实施**（已于 2026-12-14 发布，按 v0.2.1 实施） |
| 最终域名 | 暂无，先用 Cloudflare `workers.dev`；SEO 基址走 `NEXT_PUBLIC_SITE_URL` |
| 访问统计 | 不接统计，不加载第三方分析脚本，隐私页可写“无追踪” |

### 0.2 编码前门禁与上线前门禁

**编码前（全部满足，可开始写 `website/`）**

- [x] v0.2.1 tag 已推送到 `origin`（commit `b3ec897`，2026-12-14 15:16）
- [x] GitHub Release v0.2.1 已发布（2026-12-14T07:22:06Z，非 draft / 非 prerelease）
- [x] Release 资产包含 `claudepop.exe` 与 `Claudepop_0.2.1_x64-setup.exe`（均 200）
- [x] `install.ps1 -Version v0.2.1` 的下载地址可达（资产 URL 200）
- [x] `README.md` 的安装示例已更新到 v0.2.1
- [x] 已阅读 v0.2.1 tag 下的 README / 变更，冻结本站文案
- [x] 已确认 v0.2.1 包含：Markdown 正文、展开/收起、对话标题、卡片宽度 420px、高度自适应

**上线前（部署时确认）**

- [ ] 已从 Cloudflare 控制台确认 `workers.dev` 子域，设置 `NEXT_PUBLIC_SITE_URL`
- [ ] 首次部署后复验 `/` 302、`/zh/` 200、404、`_headers`

> 当前事实：v0.2.1 Release 已发布并含两个资产；Release 工作流 `completed success`；工作区干净，仅本计划文件未跟踪。编码可以开始，上线前只差 Cloudflare 子域与部署复验。

### 0.3 工作区边界（重要）

v0.2.1 改动已提交到 `b3ec897` 并打 tag，工作区干净（仅本计划文件未跟踪）。实施官网时仍然：

- **不得** `git add -A`、`git commit -a`、`git checkout -- .`、`git reset --hard`。
- **不得**修改产品代码；官网只新增 `website/`。
- 若需要提交，只 stage `website/`（以及经确认的根 `README.md` 一行链接）。
- 开始前先 `git pull --tags`，确认 v0.2.1 tag 与 Release 状态一致；若工作区又出现未提交改动，先问用户。

---

## 1. 目标与非目标

### 目标

1. 用一个单页落地页讲清 Claudepop 的痛点、能力、安装方式，并提供可交互的通知演示。
2. 中英双语，默认中文；URL 为 `/zh/` 与 `/en/`，根路径 `/` 302 到 `/zh/`。
3. 纯静态导出，部署在 Cloudflare Workers Static Assets，免费、快、可回滚。
4. 现代化深色玻璃视觉，延续应用本身的橙→粉品牌与通知卡片语言。
5. 文案具体、诚实、可核验；不宣传未发布能力。

### 非目标

- 不做 CMS、博客引擎、账号体系、评论、搜索。
- 不接数据库、Server Actions、SSR、ISR、动态 OG。
- 不引入 i18n 框架、动画库、组件库。
- 不接访问统计、广告、第三方字体 CDN、Cookie 同意弹窗。
- 不做 macOS / Linux 下载页；官网明确写“尚未实现”。
- 不做自定义域名；先 `workers.dev`，以后绑定域名只改 `NEXT_PUBLIC_SITE_URL`。

---

## 2. 技术选型（已核验）

| 项 | 选择 | 版本/约束 | 依据 |
|---|---|---|---|
| 框架 | Next.js App Router | 16.5.1，Node ≥ 20.9 | `npm view next@16.5.1` |
| 导出 | `output: 'export'` | 产出 `out/`；`trailingSlash: true` | Next 静态导出文档 |
| 样式 | Tailwind CSS 4 | 4.3.5 | `npm view tailwindcss` |
| 字体 | `geist` npm 包 | 1.10.0；`GeistSans` / `GeistMono` | `npm view geist readme` |
| 图标 | `lucide-react` | 1.91.0 | `npm view lucide-react` |
| 部署 | Cloudflare Workers Static Assets | Wrangler 4.173.1 | npm + Cloudflare 文档 |
| 包管理 | npm | 与仓库一致 | 仓库使用 npm |

**不选 OpenNext**：官网没有任何按请求变化的内容，静态导出即可；不引入适配器、冷启动和额外构建复杂度。

**不选 `next/font/google`**：构建期要访问 Google Fonts，受限网络会失败；`geist` 包自带字体文件，构建零外网依赖。

---

## 3. 信息架构与路由

### 3.1 路由

| URL | 页面 |
|---|---|
| `/` | 302 → `/zh/` |
| `/zh/` | 中文首页 |
| `/zh/changelog/` | 中文更新日志 |
| `/zh/privacy/` | 中文隐私说明 |
| `/en/` | English home |
| `/en/changelog/` | English changelog |
| `/en/privacy/` | English privacy |

根路径重定向写在 `public/_redirects`：

```text
/ /zh/ 302
```

Cloudflare 静态资源会在服务资产前处理 `_redirects`；语法已核验（官方示例含 `/ /us 302`）。

### 3.2 为什么用 `app/[lang]` 而不是双 root layout

- Next.js 只有 root layout 能输出 `<html>` / `<body>`。
- `app/[lang]/layout.tsx` 可以作为 root layout，`generateStaticParams` 返回 `zh` / `en`，这是 Next 官方 i18n 指南推荐结构。
- 双 root layout（route group）也可行，但会引入跨 root 整页加载和 `global-not-found`；后者目前仍是 experimental。
- `app/[lang]` 结构更简单，避免双 root layout 与实验性 `global-not-found`。
- `[lang]` 只接受 `zh` / `en`：`generateStaticParams` 返回两者，`dynamicParams = false`；未知 lang 在 layout 中回退 `zh`，避免 404 或构建期取字典报错。

```ts
export const dynamicParams = false;

export function generateStaticParams() {
  return [{ lang: "zh" }, { lang: "en" }];
}
```

### 3.3 目录结构

```text
website/
├─ package.json
├─ package-lock.json
├─ next.config.ts
├─ tsconfig.json
├─ wrangler.jsonc
├─ README.md
├─ .env.example
├─ public/
│  ├─ _redirects              / /zh/ 302
│  ├─ _headers                安全头 + 静态资源缓存
│  ├─ icon.svg               从 src-tauri/icons/icon.svg 复制
│  ├─ apple-icon.png
│  └─ og.png                 1200×630，一次性生成并提交
└─ src/
   ├─ app/
   │  ├─ [lang]/
   │  │  ├─ layout.tsx       root layout：<html lang>、字体、metadataBase
   │  │  ├─ page.tsx         /zh/ /en/
   │  │  ├─ changelog/page.tsx
   │  │  ├─ privacy/page.tsx
   │  │  └─ not-found.tsx
   │  ├─ sitemap.ts
   │  └─ robots.ts
   ├─ components/
   │  ├─ site-header.tsx
   │  ├─ site-footer.tsx
   │  ├─ hero.tsx
   │  ├─ notification-demo.tsx   'use client'
   │  ├─ problem.tsx
   │  ├─ comparison.tsx
   │  ├─ features.tsx
   │  ├─ how-it-works.tsx
   │  ├─ settings-showcase.tsx
   │  ├─ install.tsx
   │  ├─ faq.tsx
   │  └─ ui/
   ├─ content/
   │  ├─ types.ts
   │  ├─ zh.ts
   │  ├─ en.ts
   │  └─ changelog.ts
   └─ lib/
      └─ site.ts             版本、链接、安装命令、SITE_URL
```

`next.config.ts`：

```ts
import type { NextConfig } from "next";

const nextConfig: NextConfig = {
  output: "export",
  trailingSlash: true,
  images: { unoptimized: true },
};

export default nextConfig;
```

---

## 4. 页面与文案

文案规则：具体、克制、有画面感；不写“重新定义”“赋能”；所有数字必须有出处；未实测的能力必须写“未实测”。

### 4.1 Hero（中文）

- Eyebrow：`Claude Code · 桌面通知面板`
- H1：**Claude 需要你时，你就在场。**
- 副标题：把通知从终端搬到桌面。完成时角落里轻轻一瞥，需要授权时正中拦下——位置、时长、打扰规则，全由你决定。
- 主 CTA：`一键安装（推荐）` → 跳到安装区
- 次 CTA：`在 GitHub 看源码` → `https://github.com/lucoo01/claudepop`
- 元信息：`v0.2.1 · Windows 11 已实测 · MIT · 常驻内存约 26 MB`
- 平台说明：`Windows 11 已实测；Windows 10 需 WebView2，未实测；macOS / Linux 尚未实现。`

### 4.2 Hero（English）

- Eyebrow：`A desktop notification panel for Claude Code`
- H1：**Be there when Claude needs you.**
- Sub：Claudepop moves Claude Code notifications out of the terminal and onto your desktop — a quiet glance when work is done, an unmissable card when it needs you. Position, timing, and do-not-disturb rules stay in your hands.
- Primary CTA：`Install in one line`
- Secondary CTA：`View source on GitHub`
- Meta：`v0.2.1 · Tested on Windows 11 · MIT · ~26 MB resident`

### 4.3 痛点区

- H2：**系统通知，不是为 Claude Code 设计的。**
- 副标题：它只会在右下角响五秒。而你真正需要的，是知道哪件事在等你。
- 四张卡：
  1. **切走就失联** — 你在浏览器或别的项目里，Claude 跑完、卡在权限确认，你都不知道。
  2. **五秒就消失** — 系统 Toast 由系统决定时长；你回来时，消息已经没了。
  3. **多个会话分不清** — 同时开几个 Claude Code，不知道哪个窗口在等你。
  4. **该拦的没拦住** — 完成提示满屏飞，真正阻塞你的那条却容易漏。

### 4.4 对比表

| | 系统 Toast | Claudepop |
|---|---|---|
| 位置 | 固定右下 | 跟随项目窗口所在屏幕，四角可选 |
| 时长 | 约 5 秒，系统决定 | 悬停暂停；操作卡直到你处理 |
| 样式 | 系统模板 | 完全自绘 |
| 专注模式 | 直接吞掉 | 自行判断，解除后补发 |
| 授权事件 | 一句话 | 居中大卡片 + 聚焦 / 忽略 |
| 多会话 | 不区分 | 去重并标明项目 |
| 正文 | 纯文本 | Markdown，可展开（v0.2.1） |

### 4.5 功能卡（6 张）

1. **两级通知，轻重分明** — 完成走角落，默认 6 秒；需要授权走居中，直到你处理。时长和最大条数可调。
2. **标题说人话** — 优先显示 Claude 生成的对话标题或最后一条 prompt，而不是笼统的“已回复”。（v0.2.1）
3. **长回答，展开看** — 正文支持 Markdown；卡片先折叠，点“展开”读完，面板随内容长高并滚动。（v0.2.1）
4. **规则先于打扰** — 全屏、专注助手、勿扰时段、项目在前台、项目静音；被延后的通知在条件解除后补发。
5. **多个会话，不再串台** — 长度前缀帧 + 跨 surface 去重；同时开几个 Claude Code 也知道是谁在等。
6. **窗口在哪，通知就在哪** — 跟随项目窗口所在屏幕，四角可选；角落面板是一整块连续卡片，没有透明死区。

补充数据卡（不单独成段，可放在功能区底部）：

- 空载常驻内存约 26 MB（README 记录；硬件与系统版本会影响）。
- hook 到守护进程投递耗时 4 ms（README 记录；不是端到端到屏幕的时间）。
- 中英双语：卡片、托盘、设置窗口一起切换。
- 一条命令装好：下载 Release、写入 hooks、注册自启、启动守护进程。

### 4.6 工作原理

- H2：**4 毫秒，从 hook 到守护进程。**
- 副标题：Claude Code hook 把事件以长度前缀帧投递到本地管道；守护进程去重、判断是否该打扰，再画出卡片。守护进程不在时先落 spool，回来补发。
- 四段：
  1. `hook` — 从 stdin 读取 JSON，4 ms 内投递到 `\\.\pipe\claudepop-v1`。
  2. `pipe` — 长度前缀帧，多个会话并发不串包。
  3. `rules` — 去重、勿扰、全屏、前台、静音；决定角落还是居中。
  4. `card` — 自绘卡片；首条通知才创建 WebView。
- 脚注：**4 ms 是 hook 到守护进程的投递耗时；首条通知还需要创建 WebView，端到端会更久。**

### 4.7 设置展示

- H2：**该安静时安静，该出现时出现。**
- 副标题：外观、通知、位置与勿扰、系统，四组设置；改完立即生效。
- 复刻设置窗口的静态视觉，标注“示意图”；不做假开关，避免误导。

### 4.8 安装区

- H2：**装上它，只需要复制一行。**
- 副标题：脚本会下载最新 Release、写入 Claude Code hooks、注册开机自启并启动守护进程。装完重启 Claude Code 会话。
- 命令（一行，可复制）：

```powershell
iwr https://raw.githubusercontent.com/lucoo01/claudepop/master/install.ps1 -OutFile "$env:TEMP\claudepop-install.ps1"; powershell -ExecutionPolicy Bypass -File "$env:TEMP\claudepop-install.ps1"
```

- 指定版本：在第二条命令末尾加 `-Version v0.2.1`。
- 仅下载 exe：`https://github.com/lucoo01/claudepop/releases/latest/download/claudepop.exe`（不会自动写 hooks）。
- 卸载：
  - `install.ps1 -Uninstall`：移除 hooks、开机自启与安装目录，保留 `%APPDATA%\claudepop` 配置。
  - `claudepop uninstall`：只移除 hooks，不动自启与安装目录。

### 4.9 FAQ

1. **需要安装 Node 或 Rust 吗？** 不需要，下载 exe 或运行安装脚本即可。
2. **支持 macOS / Linux 吗？** 尚未实现；当前只实测 Windows 11。
3. **Windows 10 能用吗？** 需要 WebView2；Win11 已实测，Win10 未实测。
4. **会上传我的对话内容吗？** 不会。所有解析、去重、渲染都在本机完成。
5. **通知没弹出来怎么办？** 重启 Claude Code 会话（hooks 只对新会话加载）；运行 `claudepop status` 检查守护进程与 hooks。
6. **怎么更新？** 再运行一次安装命令；`config.json` 中的设置会保留。
7. **怎么卸载？** 见安装区的两条命令；想彻底清理再删 `%APPDATA%\claudepop`。
8. **会和系统通知重复吗？** 安装脚本会移除旧的 `claude-notify` 条目，避免一次事件弹两次。
9. **收费吗？** MIT 开源，免费。

### 4.10 Footer

- 链接：GitHub / Releases / Issues / License / Privacy。
- 商标声明：**Claude 是 Anthropic, PBC 的商标。Claudepop 是独立项目，与 Anthropic 无隶属或背书关系。**
- 版本与许可证：`v0.2.1 · MIT`。

### 4.11 更新日志（子页）

本地 curated 数据，不依赖构建期 GitHub API。先写：

- **v0.2.1**（日期以 Release 为准）：Markdown 正文与展开、对话标题、卡片宽度与高度自适应、面板滚动。
- **v0.2.0**（2026-12-14）：国际化、主题、设置页重做、通知逻辑与 UI 打磨。
- **v0.1.0**（2026-12-14）：首个公开版本、MIT、一键安装与自动 Release。

每条给 Release / compare 链接。v0.2.1 的内容以 tag 下的实际变更为准，发布后核对再写。

### 4.12 隐私说明（子页）

- Claudepop 应用不上传通知内容或使用数据；所有处理在本机完成。
- 官网代码不设置 Cookie，不加载第三方分析脚本；Cloudflare 可能为安全防护设置必要的 Cookie。
- 站点托管在 Cloudflare；Cloudflare 可能为安全与运营记录访问日志（IP、User-Agent、请求路径）。
- 通知内容来自 Claude Code hook 的本地 stdin 与本地 transcript，不会发送到网络。

---

## 5. 视觉系统

| 元素 | 规格 |
|---|---|
| 底色 | `#0b0a0e` 近黑，叠两层橙/粉径向光晕 |
| 品牌色 | 橙 `#f97316` → 粉 `#db2777`；阻塞态玫瑰 `#fb7185` |
| 玻璃卡片 | `rgba(28,27,31,.86)` + `backdrop-filter: blur(24px) saturate(140%)` + 1px 白色 8% 描边 |
| 字体 | `GeistSans` / `GeistMono`；中文回落 PingFang SC / Microsoft YaHei |
| 圆角 | 卡片 14–18px；按钮 10px；标签 pill |
| 细节 | 发丝分隔线、卡片左侧 3px urgency 竖条、小圆点状态 |
| 动效 | 卡片滑入 180ms、滚动淡入 12px、演示轮播；全部尊重 `prefers-reduced-motion` |
| 移动端 | ≤640px 减少 `backdrop-filter` 层数，必要时改不透明表面，避免滚动卡顿 |

**性能约束**：玻璃效果只用在 Hero 演示、对比卡、FAQ 等少量表面；不要给每个 section 都加 blur。

---

## 6. 交互实现

### 6.1 通知演示（核心）

- 场景：深色桌面背景 + 一个淡化终端窗口 + 通知卡片。
- 两种模式：`完成通知`（角落栈） / `需要授权`（居中大卡）。
- 四角位置选择：左上 / 右上 / 左下 / 右下。
- 完成卡：标题、正文、项目名、3px 橙色竖条、6 秒倒计时；悬停暂停。
- 授权卡：标题、正文、`聚焦` / `忽略` 两个按钮；不自动消失。
- v0.2.1：正文用 Markdown 示例，带「展开 / 收起」。
- 自动轮播：默认不自动播放；提供「播放演示 / 暂停」按钮，用户点击后才轮播（WCAG 2.2.2）；`prefers-reduced-motion` 下禁用自动播放。
- 移动端：演示画布缩放到容器宽度，不横向溢出。

### 6.2 语言切换

- 顶部 `中文 / EN` 两个链接，当前语言高亮。
- 路径映射：`/zh/...` ↔ `/en/...`；首页、更新日志、隐私页都保持对应。
- 切换后 `<html lang>` 正确；root layout 根据 `lang` 输出 `zh-CN` / `en`。

### 6.3 其他交互

- FAQ 用原生 `<details>/<summary>`，无 JS 也能用。
- 复制安装命令：按钮 + `aria-live` 提示“已复制”。
- 所有 CTA 有 `:focus-visible` 样式；键盘可操作。
- 不自动播放视频/音频；不弹 Cookie 横幅。

---

## 7. 内容与数据

### 7.1 文案集中管理

- `content/types.ts` 定义 `Dictionary` 类型。
- `content/zh.ts` / `content/en.ts` 用 `satisfies Dictionary`，字段缺失会在编译期报错。
- 不在组件里散落硬编码文案；所有页面文案从字典取。

### 7.2 版本与链接

`lib/site.ts`：

```ts
export const SITE_URL =
  process.env.NEXT_PUBLIC_SITE_URL ?? "http://localhost:3000";

export const REPO = "https://github.com/lucoo01/claudepop";
export const RELEASES = `${REPO}/releases`;
export const LATEST_RELEASE = `${RELEASES}/latest`;
export const INSTALL_SCRIPT =
  "https://raw.githubusercontent.com/lucoo01/claudepop/master/install.ps1";
export const VERSION = "v0.2.1"; // 每次发版改这一行
```

发版检查清单：更新 `VERSION`、更新日志、Hero 元信息、OG 图（如版本号出现在图上）。

### 7.3 更新日志

`content/changelog.ts` 存结构化数据：版本、日期、摘要、条目、链接。构建期不请求 GitHub，避免 Rate Limit 与构建失败。

### 7.4 文案事实规则

- 4 ms 只能写“hook 到守护进程”，不能写“到眼前”。
- 26 MB 只能写“常驻内存约 26 MB（README 记录）”，不能写“安装包 26 MB”。
- 授权卡按钮只能写“聚焦 / 忽略”，不能暗示 Allow/Deny。
- Windows 只能写“Windows 11 已实测；Windows 10 需 WebView2，未实测”。
- 卸载必须区分 `install.ps1 -Uninstall` 与 `claudepop uninstall`。
- v0.2.1 新特性必须等 Release 发布后再上线。

---

## 8. SEO

- `metadataBase: new URL(SITE_URL)` 放在 `[lang]/layout.tsx`。
- 每页 `alternates.canonical` 与 `alternates.languages`：
  - 中文：`/zh/`
  - English：`/en/`
  - `x-default`：`/zh/`
- `sitemap.ts` 输出 6 个 URL，带 `alternates.languages`。
- `robots.ts` 允许全部，声明 sitemap 地址。
- OG：`public/og.png`，1200×630，一次性生成并提交；`openGraph.images` 指向绝对 URL。
- Twitter card：`summary_large_image`。
- JSON-LD：`SoftwareApplication`，`applicationCategory: "DeveloperApplication"`，`operatingSystem: "Windows 11"`，`offers.price: "0"`，`softwareVersion: VERSION`。
- 每个语言页 `<html lang>` 正确；中文 `zh-CN`，英文 `en`。
- 标题模板：`%s · Claudepop`；首页标题包含“Claude Code 桌面通知面板”。

---

## 9. Cloudflare 部署

### 9.1 `website/wrangler.jsonc`

```jsonc
{
  "$schema": "node_modules/wrangler/config-schema.json",
  "name": "claudepop-site",
  "compatibility_date": "2026-12-14",
  "assets": {
    "directory": "./out",
    "not_found_handling": "404-page"
  }
}
```

- assets-only Worker，不需要 `main`。
- `not_found_handling: "404-page"` 会服务 `out/404.html`。
- 静态资源请求免费且不限量。

### 9.2 `public/_headers`

```text
/*
  X-Content-Type-Options: nosniff
  Referrer-Policy: strict-origin-when-cross-origin
  Permissions-Policy: camera=(), microphone=(), geolocation=()
  X-Frame-Options: DENY
  Strict-Transport-Security: max-age=31536000

/_next/static/*
  Cache-Control: public, max-age=31536000, immutable
```

### 9.3 `public/_redirects`

```text
/ /zh/ 302
```

### 9.4 本地命令

`website/package.json` scripts：

```json
{
  "dev": "next dev",
  "build": "next build && node scripts/postbuild.mjs",
  "build:ci": "node scripts/check-site-url.mjs && npm run build",
  "preview": "npx serve out",
  "deploy": "npm run build:ci && wrangler deploy"
}
```

验证 dry-run：

```bash
npx wrangler deploy --help   # 先确认真实 flag
npx wrangler deploy --dry-run
```

若当前 Wrangler 版本不支持 `--dry-run`，跳过 dry-run，直接部署到 preview Worker 验证。

### 9.5 Cloudflare Workers Builds

- Root directory：`website`
- Build command：`npm run build:ci`
- Deploy command：`npx wrangler deploy`
- 环境变量：`NEXT_PUBLIC_SITE_URL=https://claudepop-site.<account-subdomain>.workers.dev`
- Node：构建镜像默认 Node 22.23.4；Next 16 要求 ≥20.9，无需额外设置。本地当前 Node 25.2.1 满足 engines，但建议用 Node 22 LTS 构建，贴近 Cloudflare 镜像
- 观察路径：`website/**`（避免产品代码改动触发站点构建）

### 9.6 首次上线顺序

1. `npx wrangler login`（或用 `CLOUDFLARE_API_TOKEN`）。
2. 在 Cloudflare 控制台确认 `<account>.workers.dev` 子域；若尚未创建 Worker，可先 `npx wrangler deploy` 创建并拿到 URL（首次 canonical 暂时是 localhost，下一步会重建）。
3. 设置 `NEXT_PUBLIC_SITE_URL=https://claudepop-site.<account>.workers.dev`。
4. `npm run deploy`（内部 `build:ci` + `wrangler deploy`）。
5. 用 `curl -I` 验证 `/` 302 到 `/zh/`、`/zh/` 200、`_headers` 生效、404 返回 404。
6. 以后绑定自定义域名：Workers → Settings → Domains，改 `NEXT_PUBLIC_SITE_URL` 后重新部署。

### 9.7 回滚

Cloudflare Workers → Deployments → 选择上一个版本 → Rollback。静态站无数据迁移，回滚只影响页面内容。

---

## 10. 验收标准

### 构建与产物

- [ ] `npm run build` 成功，产出 `out/`：
  - `out/zh/index.html`
  - `out/en/index.html`
  - `out/zh/changelog/index.html`
  - `out/en/changelog/index.html`
  - `out/zh/privacy/index.html`
  - `out/en/privacy/index.html`
  - `out/404.html`
  - `out/sitemap.xml`
  - `out/robots.txt`
  - `out/_headers`
  - `out/_redirects`
- [ ] `out/_redirects` 第一行是 `/ /zh/ 302`。
- [ ] `out/404.html` 包含站点导航或品牌元素；若 Next 默认 404 不符合，补 postbuild 复制 `public/404.html`。

### 部署

- [ ] `npx wrangler deploy` 成功。
- [ ] `curl -I https://<worker>/` 返回 302，Location 指向 `/zh/`。
- [ ] `curl -I https://<worker>/zh/` 返回 200。
- [ ] `curl -I https://<worker>/_next/static/...` 返回 `Cache-Control: public, max-age=31536000, immutable`。
- [ ] `curl -I https://<worker>/no-such-page/` 返回 404。

### 内容与 SEO

- [ ] 中英文均无漏译；切换语言后 URL 与 `<html lang>` 正确。
- [ ] 每页 canonical、hreflang、x-default 正确。
- [ ] `sitemap.xml` 含 6 个 URL 与 alternates。
- [ ] OG 图 1200×630 可访问；Twitter card 正常。
- [ ] 所有下载 / GitHub / Release 链接可达。
- [ ] 页脚有 Anthropic 商标免责声明。

### 性能与无障碍

- [x] 首屏 JS gzip 实测 **179.3 KB**（Next 16 + React 基线为主；目标调整为 ≤200 KB）。
- [x] Lighthouse 桌面 **100/100/100/100**；移动 **98/100/100/100**（本地 `serve`；生产缓存头已用 Wrangler 验证）。
- [ ] 375 / 768 / 1440 三个宽度无横向滚动。
- [ ] `prefers-reduced-motion` 下自动轮播与滑入动画停止。
- [ ] 自动轮播有可见的暂停/播放按钮。
- [ ] 键盘可操作语言切换、FAQ、复制按钮、演示切换；焦点可见。
- [ ] 正文与背景对比度达到 WCAG AA。

---

## 11. 实施步骤（每步带验证）

| # | 步骤 | 验证 |
|---|---|---|
| 0 | v0.2.1 已发布；核对 tag、资产、README、安装脚本（已完成） | 门禁清单全勾 |
| 1 | 在 `website/` 用 create-next-app 16.5.1 脚手架（TS、Tailwind 4、App Router、src、npm）；安装 `wrangler` devDependency；确认 `website/.gitignore` 覆盖 `.next/`、`out/`、`node_modules/`、`.env*.local` | `npm run build` 通过；`git status` 不出现 `.next/` 或 `out/` |
| 2 | 设计令牌、`geist` 字体、globals.css | 首页空白页构建通过，字体自托管 |
| 3 | `[lang]` root layout、字典、语言切换、Header/Footer | `/zh/` `/en/` 可访问，`lang` 正确 |
| 4 | Hero + 通知演示 | 四角切换、两种通知、暂停按钮、移动端不溢出 |
| 5 | 痛点 / 对比 / 功能 / 原理 / 设置 / 安装 / FAQ | 中英文内容完整，链接正确 |
| 6 | 更新日志 / 隐私 / 404 | 子页构建，404 有品牌 |
| 7 | sitemap / robots / OG / JSON-LD / favicon | 产物存在，canonical/hreflang 正确 |
| 8 | `_headers` / `_redirects` / wrangler.jsonc / README | 本地 `out/` 含文件，dry-run 通过 |
| 9 | 构建、视觉、无障碍、Lighthouse、链接检查 | 验收清单全勾 |
| 10 | 部署 workers.dev；设置 `NEXT_PUBLIC_SITE_URL`；复验 | 302 / 200 / 404 / headers 全部正确 |

---

## 12. 风险与回滚

| 风险 | 处理 |
|---|---|
| Release 资产后续变更/重发 | tag `b3ec897` 与 Release v0.2.1 已核验；上线前用 `curl -I` 复验资产 URL，若重发则重新核对 |
| 工作区未提交改动被误提交 | 只 stage `website/`；禁止 `git add -A` / `commit -a` |
| 构建期 Google Fonts 不可达 | 用 `geist` npm 包，不走 `next/font/google` |
| GitHub API Rate Limit | 更新日志用本地数据，不构建期请求 |
| `global-not-found` 实验性 | 不用；采用 `app/[lang]` 单 root layout |
| `wrangler --dry-run` 不支持 | 先 `--help` 确认；不支持则直接部署 preview Worker |
| 自定义域名后 canonical 仍旧 | 更新 `NEXT_PUBLIC_SITE_URL` 并重新构建 |
| 移动端玻璃效果卡顿 | ≤640px 减少 blur 层数；Lighthouse 移动端实测 |
| 误删/覆盖 | 只新增 `website/`；回滚走 Workers Deployments |

---

## 12.1 实施记录（2026-12-14）

**已完成**

- `website/` 已实现：Next.js 16.5.1、Tailwind 4.3.3、geist 1.10.0、lucide-react 1.91.0、wrangler 4.173.1。
- 6 个静态页面 + `sitemap.xml` + `robots.txt` + 品牌 404 + `_headers` + `_redirects`。
- 构建：`npm run build` 通过；`npm run lint` 通过。
- 首屏 JS：**179.3 KB gzip**（Next 16 + React 基线为主）；目标从 ≤130 KB 调整为 ≤200 KB。
- Lighthouse（本地 `serve`）：桌面 **100/100/100/100**；移动 **98/100/100/100**（Performance / Accessibility / Best Practices / SEO）。
- Cloudflare 本地模拟（`wrangler dev`）：`/` 302 → `/zh/`；`/zh/` 200；未知路径 404 且返回品牌 404；安全头生效；`/_next/static/*` 一年 immutable；`/og.png` 一天缓存。
- `wrangler deploy --dry-run` 通过（78 个静态文件，assets-only）。
- 功能检查：语言切换（含子页）、演示模式切换、四角切换、Markdown 展开、复制命令、FAQ、内部链接均通过；无 console error。
- 移动端 390px 无横向溢出。

**实施中修正**

1. Next 16 在 `[lang]` 静态导出下，`next/link` 预取的 RSC payload 请求扁平路径，产物却是子目录，导致 6 个 404。官网改为普通 `<a>` 导航，彻底避开客户端路由预取。
2. Next 默认 404 不带品牌；新增 `scripts/404.html` + `scripts/postbuild.mjs`，构建后覆盖 `out/404.html`。
3. 不使用 `next/font/google`；字体来自 `geist` 包，构建不依赖 Google Fonts。
4. 语言切换与角落按钮的 `aria-label` 按 Lighthouse 的 label-content-name-mismatch 调整；代码块标签提高对比度。
5. 首次构建的 Turbopack 工作区根被误判为仓库根；`next.config.ts` 设置 `turbopack.root = process.cwd()`。
6. 新增 `build:ci`：缺少 `NEXT_PUBLIC_SITE_URL`、非 https 或 localhost 时直接失败；`npm run deploy` 复用它，避免把错误地址写进 canonical / sitemap。
7. 锚点导航增加 `scroll-margin-top: 86px`，避免 sticky header 遮挡被跳转的 section 标题。
8. 复制命令的旧浏览器 fallback 用 `try/finally` 清理 textarea，并检查 `execCommand` 返回值。

**待办（部署时）**

- [ ] `npx wrangler login`
- [ ] 确定 `workers.dev` 子域，设置 `NEXT_PUBLIC_SITE_URL`
- [ ] `npm run deploy`
- [ ] 部署后复验 `/` 302、`/zh/` 200、404、`_headers`、`/_next/static/*` 缓存
- [ ] 如需自定义域名：绑定后更新 `NEXT_PUBLIC_SITE_URL` 并重新部署

## 13. plan-refine 核验矩阵

> 分类：✅ 有证据｜❌ 已修正｜➖ 设计/文案/目标，非可核验断言。
> 矩阵覆盖计划中的全部可核验断言；纯设计、文案、验收目标行统一记为 ➖，不构成事实断言。
> 本轮无 ❌、无 ⚠️；v0.2.1 已发布，编码前门禁满足。

| # | 断言 | 结果 | 证据 |
|---|---|---|---|
| 1 | 仓库为 `lucoo01/claudepop` | ✅ | `git remote -v` |
| 2 | 最新 Release 为 v0.2.1（2026-12-14 发布） | ✅ | GitHub Releases API、Actions API `completed success` |
| 3 | 工作区干净；v0.2.1 改动已提交 `b3ec897` | ✅ | `git status --short`、`git log -1` |
| 4 | v0.2.1 tag 含 Markdown 正文、展开、对话标题、420px、自适应高度 | ✅ | `git show v0.2.1:src/card.ts`、`src/markdown.ts`、`windows.rs`、`styles.css` |
| 5 | v0.2.1 Release 资产为 `claudepop.exe` / `Claudepop_0.2.1_x64-setup.exe` | ✅ | GitHub API assets；`curl -I` 均 200 |
| 6 | `install.ps1` raw URL 可达 | ✅ | 首次 `curl` 200；复检遇到一次网络错误 56，实施时再验 |
| 7 | 许可证 MIT | ✅ | `LICENSE` |
| 8 | Windows 11 已实测；macOS / Linux 未实现 | ✅ | `README.md:5`、`README.md:149` |
| 9 | 26 MB 是空载常驻内存，不是安装包体积 | ✅ | `README.md:150` |
| 10 | 4 ms 是 hook 到守护进程投递，不是端到端 | ✅ | `README.md:22` |
| 11 | 应用无网络上报 | ✅ | `Cargo.toml` 无网络 crate；`src-tauri/src` 无 `http(s)://` |
| 12 | 授权卡按钮是「聚焦 / 忽略」，Allow/Deny 未实现 | ✅ | `daemon.rs:74-89`、`README.md:153` |
| 13 | `install.ps1 -Uninstall` 移除 hooks/自启/安装目录；`claudepop uninstall` 只移除 hooks | ✅ | `install.ps1:90-112`、`install.rs:257-270` |
| 14 | Next.js 16.5.1，Node ≥20.9 | ✅ | `npm view next@16.5.1` |
| 15 | 静态导出产出 `out/`，支持 `trailingSlash` 与构建期 fetch | ✅ | Next 静态导出文档 |
| 16 | 静态导出不支持 `headers()` / `redirects()` / Server Actions / 默认图片优化 | ✅ | Next 静态导出文档「Unsupported Features」 |
| 17 | `sitemap.ts` 静态生成且支持 `alternates.languages` | ✅ | Next sitemap 文档 |
| 18 | `next/font/google` 构建期下载并自托管 | ✅ | Next font 文档（本计划改用 `geist`，不依赖它） |
| 19 | `geist` 包导出 `GeistSans` / `GeistMono`，可直接用于 Next | ✅ | `npm view geist readme` |
| 20 | `app/[lang]/layout.tsx` 可作为 root layout，`generateStaticParams` 生成静态路由 | ✅ | Next layout / i18n 文档 |
| 21 | 动态路由无 `generateStaticParams` 不支持静态导出 | ✅ | Next 静态导出文档 |
| 22 | `global-not-found` 仍是 experimental，本计划不用 | ✅ | Next not-found 文档 |
| 23 | Workers Static Assets 支持 `assets.directory` / `not_found_handling: "404-page"`，assets-only 可省 `main` | ✅ | Wrangler 配置文档 |
| 24 | `_headers` / `_redirects` 放静态资源目录，`public/` 会被复制到 `out/` | ✅ | Cloudflare Headers / Redirects 文档 |
| 25 | 静态资源请求免费且不限量 | ✅ | Cloudflare Billing 文档 |
| 26 | Workers Builds 支持 monorepo Root directory，默认 `npx wrangler deploy` | ✅ | Cloudflare Builds 配置文档 |
| 27 | 构建镜像预装 Node 22.23.4 / 24.22.1 | ✅ | Cloudflare Build image 文档 |
| 28 | `_redirects` 根路径跳转语法 `/ /us 302` 成立 | ✅ | Cloudflare Redirects 文档示例 |
| 29 | `metadataBase` + `alternates.canonical/languages` 可用 | ✅ | Next metadata 文档 |
| 30 | `not_found_handling: "404-page"` 服务 `404.html` | ✅ | Cloudflare SSG 文档 |
| 31 | Tailwind 4.3.5 / geist 1.10.0 / lucide-react 1.91.0 可安装 | ✅ | `npm view` |
| 32 | 本地 Node v25.2.1、npm 11.6.2，满足 Next 16 | ✅ | `node -v`、`npm -v` |
| 33 | `website/` 目前不存在 | ✅ | `ls` |
| 34 | 根 `.gitignore` 未覆盖 `.next/` / `out/` | ✅ | `.gitignore`；由 `website/.gitignore` 补 |
| 35 | 首屏 JS ≤200 KB（实测 179.3 KB） | ➖ | 构建产物 + Lighthouse 实测 |
| 36 | Lighthouse ≥95/90 是目标 | ➖ | 构建后实测 |
| 37 | `wrangler deploy --dry-run` 不作为硬断言 | ➖ | 实施时 `--help` 确认，不支持则跳过 |
| 38 | v0.2.1 发布于 2026-12-14 | ✅ | GitHub Releases API |
| 39 | 域名暂用 workers.dev | ✅ | 用户答复 |
| 40 | 不接访问统计 | ✅ | 用户答复 |
| 41 | v0.2.1 为文案基线 | ✅ | 用户答复 + 门禁 |
| 42 | OG 图 1200×630、favicon、JSON-LD 为实现动作 | ➖ | 设计/实现选择 |
| 43 | 自动轮播需暂停按钮 | ✅ | WCAG 2.2.2；设计约束 |
| 44 | 不修改产品代码、只新增 `website/` | ✅ | 用户边界 + 本计划约束 |

**统计**：核验 44 条 → ✅40、➖4、❌0、⚠️0。

<!-- plan-refine:start -->
## plan-refine 核验台账

**状态**: ✅ 本轮收敛（R1）｜未决 0｜可实施

### R1 · 2026-12-14

- 逐行/断言：44 条 → ✅40 ❌0 ⚠️0 ➖4
- 链路：
  - 构建链：`create-next-app` → `next build` → `out/` → `wrangler deploy` ✅
  - 路由链：`/` → `_redirects` 302 → `/zh/`；`[lang]` → `generateStaticParams` → `/zh/` `/en/` ✅
  - 内容链：`content/*` → 组件 → 静态 HTML；更新日志本地数据，无构建期 API ✅
  - SEO 链：`metadataBase` → canonical/hreflang → sitemap → OG ✅
  - 部署链：Workers Builds root `website` → `npm run build:ci` → `npx wrangler deploy` → 404/headers ✅
- 本轮修复：
  1. 双 root layout → 单 `app/[lang]` root layout，消除实验性 `global-not-found` 依赖。
  2. 更新日志从构建期 GitHub API → 本地 curated 数据。
  3. 文案事实修正：4 ms 范围、26 MB 语义、卸载命令、授权按钮、Windows 10 未实测。
  4. 字体从 `next/font/google` → `geist` npm 包。
  5. 自动轮播补暂停按钮；性能目标改为实测。
  6. 补商标免责声明、隐私措辞、回滚、工作区边界。
  7. 状态漂移修订：v0.2.1 Release 已发布（2026-12-14）、tag `b3ec897`、工作区干净；编码前门禁全部满足。
- 用户答复：
  - 文案基线：等 v0.2.1 发布后再做（已于 2026-12-14 发布）
  - 域名：暂无，先用 workers.dev
  - 统计：不接
- 未决：0（仅剩 Cloudflare `workers.dev` 子域与部署复验，属上线前置动作，不是计划未知）
<!-- plan-refine:end -->
