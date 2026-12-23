//! User-facing strings for the Rust side.
//!
//! The frontend keeps its own small dictionary; the two sets barely overlap
//! (backend: card titles, actions, tray; frontend: settings labels). Both
//! resolve the same `Config::locale`, so they always agree.

use crate::config::Config;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Lang {
    Zh,
    En,
}

pub struct Strings {
    pub title_permission: &'static str,
    pub title_idle: &'static str,
    pub title_agent: &'static str,
    pub title_elicitation: &'static str,
    pub title_action_other: &'static str,
    pub title_subtask_done: &'static str,
    pub title_done: &'static str,

    pub action_dismiss: &'static str,

    pub tray_settings: &'static str,
    pub tray_pause: &'static str,
    pub tray_resume: &'static str,
    pub tray_flush: &'static str,
    pub tray_quit: &'static str,
    pub tray_tooltip: &'static str,

    pub settings_title: &'static str,

    pub demo_info_title: &'static str,
    pub demo_info_body: &'static str,
    pub demo_action_title: &'static str,
    pub demo_action_body: &'static str,

    pub update_title: &'static str,
    pub update_body: &'static str,
    /// Same card where the app cannot update itself: say what to run instead.
    pub update_body_manual: &'static str,
    pub update_subtitle: &'static str,

    pub webhook_test_title: &'static str,
    pub webhook_test_body: &'static str,
    pub webhook_not_configured: &'static str,
}

static ZH: Strings = Strings {
    title_permission: "需要你授权",
    title_idle: "等待你的输入",
    title_agent: "子代理需要输入",
    title_elicitation: "需要确认选项",
    title_action_other: "需要你处理",
    title_subtask_done: "子任务完成",
    title_done: "回复完成",

    action_dismiss: "忽略",

    tray_settings: "设置…",
    tray_pause: "暂停通知 1 小时",
    tray_resume: "恢复通知",
    tray_flush: "显示待处理",
    tray_quit: "退出",
    tray_tooltip: "Claudepop — Claude Code 通知",

    settings_title: "Claudepop 设置",

    demo_info_title: "回复完成",
    demo_info_body: "已修复 **3 处空指针**，测试通过。\n\n- 改动 4 个文件\n- 新增 2 个测试\n\n```bash\ncargo test\n```",
    demo_action_title: "需要你授权",
    demo_action_body: "Bash: `git push --force origin main`\n\n> 这会覆盖远端历史，请确认。",

    update_title: "发现新版本",
    update_body: "新版本 v{latest} 已发布（当前 v{current}）。点击卡片打开设置，一键更新。",
    update_body_manual: "新版本 v{latest} 已发布（当前 v{current}）。重新运行安装命令即可升级。",
    update_subtitle: "软件更新",

    webhook_test_title: "Claudepop 测试消息",
    webhook_test_body: "如果你在群里看到这条消息，说明 webhook 配置成功。",
    webhook_not_configured: "请先填写机器人 webhook 地址。",
};

static EN: Strings = Strings {
    title_permission: "Permission needed",
    title_idle: "Waiting for your input",
    title_agent: "Subagent needs input",
    title_elicitation: "Choose an option",
    title_action_other: "Action needed",
    title_subtask_done: "Subtask finished",
    title_done: "Reply finished",

    action_dismiss: "Dismiss",

    tray_settings: "Settings…",
    tray_pause: "Pause for 1 hour",
    tray_resume: "Resume notifications",
    tray_flush: "Show pending",
    tray_quit: "Quit",
    tray_tooltip: "Claudepop — Claude Code notifications",

    settings_title: "Claudepop Settings",

    demo_info_title: "Reply finished",
    demo_info_body: "Fixed **3 null-pointer issues**; tests pass.\n\n- 4 files changed\n- 2 tests added\n\n```bash\ncargo test\n```",
    demo_action_title: "Permission needed",
    demo_action_body: "Bash: `git push --force origin main`\n\n> This rewrites remote history; please confirm.",

    update_title: "Update available",
    update_body: "Version {latest} is out (you have {current}). Click to open Settings and update.",
    update_body_manual: "Version {latest} is out (you have {current}). Run the install command again to upgrade.",
    update_subtitle: "Software update",

    webhook_test_title: "Claudepop test message",
    webhook_test_body: "If you can read this in the group, the webhook is configured correctly.",
    webhook_not_configured: "Fill in the bot webhook URL first.",
};

pub fn strings(lang: Lang) -> &'static Strings {
    match lang {
        Lang::Zh => &ZH,
        Lang::En => &EN,
    }
}

impl Lang {
    /// Resolve `Config::locale`; `system` asks the OS.
    pub fn from_config(config: &Config) -> Self {
        match config.locale.as_str() {
            "zh-CN" => Lang::Zh,
            "en-US" => Lang::En,
            _ => system_lang(),
        }
    }

    pub fn code(self) -> &'static str {
        match self {
            Lang::Zh => "zh",
            Lang::En => "en",
        }
    }
}

#[cfg(windows)]
#[link(name = "kernel32")]
extern "system" {
    fn GetUserDefaultUILanguage() -> u16;
}

#[cfg(target_os = "macos")]
#[link(name = "CoreFoundation", kind = "framework")]
extern "C" {
    fn CFLocaleCopyPreferredLanguages() -> *const std::ffi::c_void;
    fn CFArrayGetValueAtIndex(array: *const std::ffi::c_void, index: isize) -> *const std::ffi::c_void;
    fn CFStringGetCString(
        string: *const std::ffi::c_void,
        buffer: *mut std::ffi::c_char,
        size: isize,
        encoding: u32,
    ) -> u8;
    fn CFRelease(cf: *const std::ffi::c_void);
}

/// First language in System Settings → Language & Region, e.g. `zh-Hans-CN`.
///
/// The locale environment is not enough on macOS: a daemon started by a hook
/// or a LaunchAgent usually has no `LANG` at all, which would hand every
/// Chinese user an English UI.
#[cfg(target_os = "macos")]
fn apple_preferred_language() -> Option<String> {
    // `kCFStringEncodingUTF8`.
    const UTF8: u32 = 0x0800_0100;
    // SAFETY: every handle comes from the first call; the buffer outlives the
    // call that fills it.
    unsafe {
        let languages = CFLocaleCopyPreferredLanguages();
        if languages.is_null() {
            return None;
        }
        let first = CFArrayGetValueAtIndex(languages, 0);
        let mut buffer = [0u8; 128];
        let read = !first.is_null()
            && CFStringGetCString(
                first,
                buffer.as_mut_ptr().cast(),
                buffer.len() as isize,
                UTF8,
            ) != 0;
        CFRelease(languages);
        read.then(|| {
            let end = buffer.iter().position(|&b| b == 0).unwrap_or(buffer.len());
            String::from_utf8_lossy(&buffer[..end]).into_owned()
        })
    }
}

/// Primary-language id 0x04 is Chinese; everything else falls back to English.
fn system_lang() -> Lang {
    #[cfg(windows)]
    {
        // SAFETY: no arguments, no out-params.
        let langid = unsafe { GetUserDefaultUILanguage() };
        if langid & 0x03ff == 0x04 {
            return Lang::Zh;
        }
        return Lang::En;
    }
    #[cfg(not(windows))]
    {
        for key in ["LC_ALL", "LC_MESSAGES", "LANG"] {
            if let Ok(value) = std::env::var(key) {
                if value.to_ascii_lowercase().starts_with("zh") {
                    return Lang::Zh;
                }
            }
        }
        // Not decided by the environment: ask what the user picked in System
        // Settings.
        #[cfg(target_os = "macos")]
        if apple_preferred_language()
            .is_some_and(|l| l.to_ascii_lowercase().starts_with("zh"))
        {
            return Lang::Zh;
        }
        Lang::En
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn explicit_locale_wins() {
        let mut c = Config::default();
        c.locale = "zh-CN".into();
        assert_eq!(Lang::from_config(&c), Lang::Zh);
        c.locale = "en-US".into();
        assert_eq!(Lang::from_config(&c), Lang::En);
    }

    /// A hook-launched daemon has no `LANG`, so this is what picks the UI
    /// language for most macOS users.
    #[cfg(target_os = "macos")]
    #[test]
    fn macos_falls_back_to_the_system_language() {
        let language = apple_preferred_language().expect("macOS always reports a language");
        assert!(language.len() >= 2, "{language:?}");
        assert!(
            !language.contains('\0'),
            "the buffer is a C string and must be cut at its terminator"
        );
        let from_os = system_lang();
        let expected = if language.to_ascii_lowercase().starts_with("zh") {
            Lang::Zh
        } else {
            Lang::En
        };
        // The environment wins when it names a language; only without it may
        // the answer differ from the system setting.
        let env_says_zh = ["LC_ALL", "LC_MESSAGES", "LANG"]
            .iter()
            .any(|k| std::env::var(k).is_ok_and(|v| v.to_ascii_lowercase().starts_with("zh")));
        assert!(from_os == expected || env_says_zh, "{from_os:?} vs {language:?}");
    }

    #[test]
    fn codes_and_strings_agree() {
        assert_eq!(Lang::Zh.code(), "zh");
        assert_eq!(Lang::En.code(), "en");
        assert_eq!(strings(Lang::Zh).title_permission, "需要你授权");
        assert_eq!(strings(Lang::En).title_permission, "Permission needed");
    }
}
