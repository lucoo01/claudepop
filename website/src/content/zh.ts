import type { Dictionary } from "./types";

export const zh: Dictionary = {
  meta: {
    title: "Claudepop — Claude Code 桌面通知面板",
    description:
      "把 Claude Code 的通知搬到桌面：终端、VS Code 等 IDE 插件、桌面应用都适用。完成时角落一瞥，需要授权时居中拦下。位置、时长、勿扰规则全部可控。",
    ogAlt: "Claudepop 桌面通知面板",
  },
  nav: {
    features: "能力",
    how: "原理",
    install: "安装",
    faq: "问答",
    changelog: "更新日志",
    privacy: "隐私",
    github: "GitHub",
    installCta: "安装",
    langLabel: "切换语言",
    skip: "跳到主要内容",
  },
  hero: {
    eyebrow: "Claude Code · 桌面通知面板",
    titleLines: [
      { text: "Claude" },
      { text: "需要你时，" },
      { text: "你就在场。", accent: true },
    ],
    subtitle:
      "无论 Claude Code 跑在终端、VS Code 插件还是桌面应用里，通知都会搬到桌面。完成时角落里轻轻一瞥，需要授权时正中拦下——位置、时长、打扰规则，全由你决定。",
    primaryCta: "一键安装",
    secondaryCta: "在 GitHub 看源码",
    meta: "v0.5.1 · Windows 11 与 macOS 已实测 · MIT · 常驻内存约 26 MB",
    platform:
      "Windows 11 与 macOS（Apple Silicon）已实测；Windows 10 需 WebView2，未实测；Linux 尚未实现。",
    scroll: "向下看它怎么工作",
  },
  stats: [
    { value: "4 ms", label: "hook 投递到守护进程" },
    { value: "26 MB", label: "空载常驻内存" },
    { value: "6 s", label: "完成卡默认停留" },
    { value: "4", label: "可选屏幕角落" },
  ],
  demo: {
    label: "交互演示",
    info: "完成通知",
    action: "需要授权",
    cornerLabel: "通知位置",
    corners: {
      "top-left": "左上",
      "top-right": "右上",
      "bottom-left": "左下",
      "bottom-right": "右下",
    },
    play: "播放演示",
    pause: "暂停演示",
    reset: "重置",
    dismiss: "忽略",
    expand: "展开",
    collapse: "收起",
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
    infoTitle: "重构完成",
    infoBody: "已修复 3 处空指针，测试通过。",
    infoSub: "已回复 · claudepop · 12:04",
    markdownTitle: "测试通过",
    markdownLead: "更新了 3 个文件：",
    markdownBullets: [
      "pipe.rs — 帧协议",
      "rules.rs — 去重规则",
      "panel.ts — 卡片布局",
    ],
    markdownResult: "测试：55 passed。",
    markdownMore:
      "更多细节：长度前缀帧保证并发安全；spool 保证守护进程不在时不丢事件。",
    actionTitle: "需要授权：运行命令",
    actionBody: "Claude 想运行 git push --force，是否允许？",
    actionSub: "等待确认 · claudepop · 12:05",
    actionHint: "只做提醒：不跳转，也不抢焦点",
  },
  problem: {
    eyebrow: "为什么不用系统通知",
    title: "系统通知，不是为 Claude Code 设计的。",
    subtitle:
      "不管 Claude 跑在终端、VS Code 还是桌面端，系统通知只会在右下角响五秒。而你真正需要的，是知道哪件事在等你。",
    items: [
      {
        title: "切走就失联",
        body: "你在浏览器、聊天窗口或另一个项目里——哪怕 VS Code 就开着，切到别的标签页也一样。Claude 跑完了，或者卡在权限确认上，你都不知道。",
      },
      {
        title: "五秒就消失",
        body: "系统 Toast 的时长由系统决定。你切回来时，消息已经没了，只剩一个模糊的印象。",
      },
      {
        title: "多个会话分不清",
        body: "同时开几个 Claude Code——终端里一个、VS Code 里一个。哪一个是刚才在等的？哪一个只是跑完了？",
      },
      {
        title: "该拦的没拦住",
        body: "完成提示满屏飞。真正阻塞你的那条，反而容易漏掉。",
      },
    ],
  },
  comparison: {
    eyebrow: "对比",
    title: "同一个事件，两种命运。",
    subtitle: "不是系统通知不好，是它不知道你在做什么。",
    system: "系统 Toast",
    claudepop: "Claudepop",
    rows: [
      {
        label: "位置",
        system: "固定右下",
        claudepop: "跟随项目窗口所在屏幕，四角与上中 / 下中可选",
      },
      {
        label: "时长",
        system: "约 5 秒，系统决定",
        claudepop: "悬停暂停；操作卡直到你处理",
      },
      {
        label: "样式",
        system: "系统模板",
        claudepop: "完全自绘",
      },
      {
        label: "专注模式",
        system: "直接吞掉",
        claudepop: "自行判断，解除后补发",
      },
      {
        label: "授权事件",
        system: "一句话",
        claudepop: "居中大卡片，直到你忽略",
      },
      {
        label: "多会话",
        system: "不区分",
        claudepop: "去重并标明项目",
      },
      {
        label: "正文",
        system: "纯文本",
        claudepop: "Markdown，可展开",
      },
    ],
  },
  features: {
    eyebrow: "能力",
    title: "该安静时安静，该出现时出现。",
    subtitle:
      "不是把通知做得更大声，而是让它出现在正确的时刻、正确的位置。",
    items: [
      {
        kicker: "01 / 分级",
        title: "两级通知，轻重分明",
        body: "完成走角落，默认 6 秒；需要授权走居中，直到你处理。时长和最大条数都能调。",
        visual: "cards",
      },
      {
        kicker: "02 / 标题",
        title: "标题说人话",
        body: "优先显示 Claude 生成的对话标题或最后一条 prompt，而不是笼统的「已回复」。一眼看出是哪件事。",
        visual: "title",
      },
      {
        kicker: "03 / 正文",
        title: "长回答，展开看",
        body: "正文支持 Markdown。卡片先折叠成预览，点「展开」读完；面板随内容长高，超出屏幕就滚动。",
        visual: "markdown",
      },
      {
        kicker: "04 / 规则",
        title: "规则先于打扰",
        body: "全屏、专注助手、勿扰时段、项目在前台、项目静音。被延后的通知会在条件解除后补发。",
        visual: "rules",
      },
      {
        kicker: "05 / 并发",
        title: "多个会话，不再串台",
        body: "长度前缀帧 + 跨 surface 去重。终端、VS Code 里同时开几个 Claude Code 会话，也知道是谁在等。",
        visual: "sessions",
      },
      {
        kicker: "06 / 位置",
        title: "窗口在哪，通知就在哪",
        body: "跟随项目窗口所在屏幕，四角与上中 / 下中可选，也可按住卡片顶部自由拖动。角落面板是一整块连续卡片，没有透明死区；背景透明度与字体大小可在设置里调节。",
        visual: "position",
      },
      {
        kicker: "07 / 历史",
        title: "错过的，都找得回来",
        body: "离开一会儿也不怕。显示过的通知都留在本机，最近 500 条，按标题、正文或项目搜索，随时回看 Claude 刚才说了什么；不想要了一键清空。",
        visual: "history",
      },
      {
        kicker: "08 / 按项目",
        title: "每个项目，一套规则",
        body: "吵的项目静音，重要的项目留久一点、响一声，或者把它的通知单独发到某个飞书 / 企业微信群。按项目名匹配，留空的项沿用全局设置。",
        visual: "project",
      },
      {
        kicker: "09 / 更新",
        title: "自动检查，一键更新",
        body: "默认每 24 小时检查一次 GitHub Releases，发现新版本在角落提醒；设置里点一下就能下载、替换并重启，不用手动重装。Windows 上如此；macOS 只提醒新版本，重新运行安装命令即可升级。",
        visual: "update",
      },
    ],
  },
  how: {
    eyebrow: "工作原理",
    title: "4 毫秒，从 hook 到守护进程。",
    subtitle:
      "Claude Code hook 把事件以长度前缀帧投递到本地管道；守护进程去重、判断是否该打扰，再画出卡片。守护进程不在时先落 spool，回来补发。",
    steps: [
      {
        n: "01",
        label: "hook",
        title: "接住事件",
        body: "从 stdin 读取 JSON，4 ms 内投递到本地管道。连不上就落 spool，并拉起守护进程。",
      },
      {
        n: "02",
        label: "pipe",
        title: "不串包",
        body: "长度前缀帧，而不是裸 JSONL。多个会话同时触发，也不会把两条消息粘在一起。",
      },
      {
        n: "03",
        label: "rules",
        title: "决定打扰",
        body: "去重、勿扰、全屏、前台、静音。该延后的延后，该补发的补发。",
      },
      {
        n: "04",
        label: "card",
        title: "画出卡片",
        body: "角落面板或居中告警。首条通知才创建 WebView，空载时只留一个轻量守护进程。",
      },
    ],
    footnote:
      "4 ms 是 hook 到守护进程的投递耗时；首条通知还需要创建 WebView，端到端会更久。",
  },
  settings: {
    eyebrow: "设置",
    title: "把打扰调成你的样子。",
    subtitle: "外观、通知、位置与勿扰、系统，四组设置；改完立即生效。",
    tabs: ["外观", "通知", "位置与勿扰", "系统"],
    groups: [
      {
        title: "通知",
        rows: [
          { label: "完成通知位置", hint: "右下角", on: true },
          { label: "操作卡居中", hint: "开", on: true },
          { label: "完成卡片停留", hint: "6 秒", on: true },
          { label: "最大可见条数", hint: "4", on: true },
        ],
      },
      {
        title: "位置与勿扰",
        rows: [
          { label: "面板角落", hint: "右下", on: true },
          { label: "尊重全屏与勿扰", hint: "开", on: true },
          { label: "勿扰时段", hint: "22:00 – 07:00", on: true },
          { label: "静音项目", hint: "2 个", on: false },
        ],
      },
      {
        title: "外观",
        rows: [
          { label: "主题", hint: "跟随系统", on: true },
          { label: "语言", hint: "跟随系统", on: true },
          { label: "面板不透明度", hint: "100%", on: true },
          { label: "字体大小", hint: "100%", on: true },
          { label: "提示音", hint: "开", on: true },
        ],
      },
      {
        title: "系统",
        rows: [
          { label: "开机自启", hint: "开", on: true },
          { label: "版本", hint: "v0.5.1", on: true },
        ],
      },
    ],
    note: "示意图：真实设置窗口中的选项均可即时生效。",
  },
  install: {
    eyebrow: "安装",
    title: "装上它，只需要复制一行。",
    subtitle:
      "脚本会下载最新 Release、写入 Claude Code hooks、注册开机自启并启动守护进程。装完重启 Claude Code 会话。",
    steps: [
      { title: "复制命令", body: "打开 PowerShell。" },
      {
        title: "运行",
        body: "脚本会安装到 %LOCALAPPDATA%\\Programs\\Claudepop。",
      },
      {
        title: "重启 Claude Code 会话",
        body: "hooks 只对新会话加载。",
      },
    ],
    commandLabel: "PowerShell",
    copy: "复制命令",
    copied: "已复制",
    copyFailed: "复制失败，请手动选择",
    note: "脚本会移除旧的 claude-notify 条目，避免一次事件弹两次。",
    pin: "指定版本：在第二条命令末尾加 -Version v0.5.1。",
    platformLabel: "选择平台",
    directLabel: "只想下载 exe？",
    direct: "下载 claudepop.exe",
    directNote: "不会自动写入 hooks。",
    uninstallLabel: "卸载",
    uninstall: [
      "install.ps1 -Uninstall — 移除 hooks、开机自启与安装目录，保留配置",
      "claudepop uninstall — 只移除 hooks，不动自启与安装目录",
    ],
    allReleases: "查看全部版本",
  },
  installMac: {
    steps: [
      { title: "复制命令", body: "打开「终端」。" },
      { title: "运行", body: "脚本会安装到 ~/.local/bin/claudepop。" },
      { title: "重启 Claude Code 会话", body: "hooks 只对新会话加载。" },
    ],
    commandLabel: "终端",
    directLabel: "只想下载安装包？",
    pin: "指定版本：把命令末尾的 bash 换成 bash -s -- --version v0.5.1。",
    direct: "下载 claudepop-macos-universal.tar.gz",
    directNote: "不会自动写入 hooks。",
    uninstall: [
      "install.sh --uninstall — 移除 hooks、开机自启与安装目录，保留配置",
      "claudepop uninstall — 只移除 hooks，不动自启与安装目录",
    ],
  },
  faq: {
    eyebrow: "问答",
    title: "还有这些问题。",
    subtitle: "安装、平台、隐私，以及通知没弹出来时该看什么。",
    moreTitle: "还有别的问题？",
    moreBody: "在 GitHub Issues 里告诉我们，或者看看别人遇到了什么。",
    moreCta: "打开 GitHub Issues",
    items: [
      {
        q: "需要安装 Node 或 Rust 吗？",
        a: "不需要。安装脚本只下载一个可执行文件，写 hooks、注册自启、启动守护进程。",
      },
      {
        q: "支持 VS Code 里的 Claude Code 插件吗？",
        a: "支持。Claudepop 把 hooks 写到用户级 ~/.claude/settings.json；Claude Code 的终端、VS Code 等 IDE 插件和桌面应用都会读取同一份配置。云会话不读本地设置，不适用。",
      },
      {
        q: "支持 macOS / Linux 吗？",
        a: `macOS 已支持，在终端里运行：curl -fsSL https://raw.githubusercontent.com/lucoo01/claudepop/master/install.sh | bash。Linux 尚未实现。`,
      },
      {
        q: "macOS 上和 Windows 有什么不同？",
        a: "三点。不检测系统的专注模式，请用勿扰时段和暂停；有新版本只提醒、不在应用内安装，重新运行安装命令即可升级；守护进程启动后第一张卡片要等约 3 秒。全屏应用照常会被识别，通知同样不抢焦点。",
      },
      {
        q: "Windows 10 能用吗？",
        a: "需要 WebView2。Windows 11 已实测；Windows 10 未实测，但装上 WebView2 后理论上可用。",
      },
      {
        q: "会上传我的对话内容吗？",
        a: "不会。hook 的输入、transcript 的读取、卡片渲染都在本机完成；Claudepop 没有网络上报。",
      },
      {
        q: "通知没弹出来怎么办？",
        a: "先重启 Claude Code 会话（hooks 只对新会话加载），再运行 claudepop status 检查守护进程与 hooks。",
      },
      {
        q: "怎么更新？",
        a: "程序默认每 24 小时自动检查 GitHub Releases，有新版本会在角落弹出提醒；打开设置 → 系统 → 软件更新，点「立即更新」即可下载、替换并重启（macOS 上没有这个按钮）。也可以再次运行安装命令手动更新，config.json 里的设置都会保留。",
      },
      {
        q: "怎么卸载？",
        a: "用 install.ps1 -Uninstall 可以移除 hooks、自启与安装目录；只想移除 hooks 就用 claudepop uninstall。配置保留在 %APPDATA%\\claudepop。macOS 上对应 install.sh --uninstall，配置保留在 ~/Library/Application Support/claudepop。",
      },
      {
        q: "会和系统通知重复吗？",
        a: "不会。安装脚本会移除旧的 claude-notify 条目，避免一次事件弹两次。",
      },
      {
        q: "收费吗？",
        a: "不收费。MIT 开源，代码在 GitHub。",
      },
    ],
  },
  footer: {
    tagline: "让 Claude 的等待被看见。",
    product: "产品",
    resources: "资源",
    other: "其他",
    trademark:
      "Claude 是 Anthropic, PBC 的商标。Claudepop 是独立项目，与 Anthropic 无隶属或背书关系。",
    built: "用 Rust + Tauri 构建。MIT 许可。",
    backToTop: "回到顶部",
  },
  changelogPage: {
    eyebrow: "更新日志",
    title: "每一次改动，都写在这里。",
    subtitle: "从首个公开版本到最新一版。完整对比在 GitHub。",
    back: "返回首页",
  },
  privacyPage: {
    eyebrow: "隐私",
    title: "你的对话，留在你的机器上。",
    subtitle: "Claudepop 是一个本地工具。它不需要账号，也不上传通知内容。",
    back: "返回首页",
    sections: [
      {
        title: "应用本身",
        body: "Claudepop 不上传通知内容或使用数据。hook 的输入、transcript 的读取、去重与卡片渲染都在本机完成。自动检查更新会向 GitHub Releases 查询版本信息；安装更新时会从 GitHub 下载新的可执行文件。如果你在设置里填写了飞书 / 企业微信群机器人 webhook，通知内容会发送到对应的群机器人——这是可选功能，默认关闭。",
      },
      {
        title: "官网",
        body: "本站不加载第三方分析脚本，不设置用于追踪的 Cookie。Cloudflare 可能为安全防护设置必要的 Cookie，并记录访问日志（IP、User-Agent、请求路径）用于安全与运营。",
      },
      {
        title: "第三方链接",
        body: "本站链接到 GitHub。打开这些链接后，适用对方的隐私政策。",
      },
      {
        title: "联系",
        body: "有问题可以在 GitHub Issues 里提出。",
      },
    ],
  },
};
