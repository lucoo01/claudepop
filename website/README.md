# Claudepop 官网

Claudepop 的官方站点：Next.js 16 静态导出，部署在 Cloudflare Workers Static Assets。

## 本地开发

```bash
npm install
npm run dev
```

打开 `http://localhost:3000/zh/` 或 `http://localhost:3000/en/`。

> `/` 的重定向写在 `public/_redirects`，只在 Cloudflare 上生效；本地请直接访问 `/zh/`。

## 构建

本地预览：

```bash
npm run build
npm run preview   # 本地预览 out/
```

生产 / CI 构建：

```bash
NEXT_PUBLIC_SITE_URL=https://你的域名 npm run build:ci
```

`build:ci` 会在 `NEXT_PUBLIC_SITE_URL` 缺失、不是 https、或指向 localhost 时直接失败，避免把错误地址写进 canonical、hreflang、sitemap 与 OG 图。本地 `npm run build` 不设防，用于 `localhost:3000` 预览。

## 部署到 Cloudflare

首次：

```bash
npx wrangler login
export NEXT_PUBLIC_SITE_URL=https://你的-workers-地址
npm run deploy
```

PowerShell：

```powershell
$env:NEXT_PUBLIC_SITE_URL="https://你的-workers-地址"; npm run deploy
```

`npm run deploy` 会在缺少 `NEXT_PUBLIC_SITE_URL` 时直接失败，避免把 `http://localhost:3000` 写进 canonical 和 sitemap。

`wrangler.jsonc` 已配置：

- Worker 名称：`claudepop-site`
- 静态目录：`./out`
- `not_found_handling: "404-page"`

拿到 `workers.dev` 地址后，在 Cloudflare 控制台设置 `NEXT_PUBLIC_SITE_URL`，再重新构建部署一次。

### Workers Builds（Git 集成）

- Root directory：`website`
- Build command：`npm run build:ci`
- Deploy command：`npx wrangler deploy`
- 环境变量：`NEXT_PUBLIC_SITE_URL=https://...`
- Watch paths：`website/**`

### 自定义域名

Workers → Settings → Domains 绑定域名，然后把 `NEXT_PUBLIC_SITE_URL` 改成新域名并重新部署。

## 内容与结构

- `src/content/zh.ts` / `src/content/en.ts`：全部中英文文案，字段由 `src/content/types.ts` 约束。
- `src/content/changelog.ts`：更新日志数据（本地维护，不构建期请求 GitHub）。
- `src/lib/site.ts`：版本号、GitHub/Release 链接、安装命令、`NEXT_PUBLIC_SITE_URL`。
- `src/app/[lang]/`：`/zh/` 与 `/en/` 的页面与 root layout。
- `src/components/notification-demo.tsx`：Hero 的交互演示。
- `public/og.png`：分享图；修改后运行 `npm run og` 重新生成。
- `public/_headers` / `public/_redirects`：Cloudflare 安全头、缓存与根路径跳转。

发版时记得改 `src/lib/site.ts` 的 `VERSION`，并更新 `src/content/changelog.ts`。

## 技术约束

- `output: "export"`：不能使用 `headers()`、`redirects()`、Server Actions、动态路由（除非 `generateStaticParams`）。
- 不使用 `next/font/google`：字体来自 `geist` npm 包，构建不依赖 Google Fonts。
- 不加载第三方分析脚本，不设置追踪 Cookie。
