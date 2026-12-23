//! Per-user autostart.
//!
//! One OS-owned record is the source of truth, matching what the install
//! scripts write and keeping it out of `config.json`, so the two cannot drift
//! apart: the registry `HKCU\...\Run` value on Windows, a LaunchAgent plist
//! on macOS.

#[cfg(target_os = "macos")]
const AGENT_LABEL: &str = "com.lucoo01.claudepop";

#[cfg(windows)]
const RUN_KEY: &str = r"HKCU\Software\Microsoft\Windows\CurrentVersion\Run";
#[cfg(windows)]
const VALUE_NAME: &str = "Claudepop";

/// A build under `target/` is not a stable install path; writing it to Run
/// would leave a broken entry after `cargo clean`.
#[cfg_attr(not(windows), allow(dead_code))]
fn is_dev_path(exe: &str) -> bool {
    exe.contains("\\target\\") || exe.contains("/target/")
}

#[cfg(windows)]
fn command() -> std::process::Command {
    use std::os::windows::process::CommandExt;
    const CREATE_NO_WINDOW: u32 = 0x0800_0000;
    let mut cmd = std::process::Command::new("reg");
    cmd.creation_flags(CREATE_NO_WINDOW);
    cmd
}

#[cfg(windows)]
pub fn is_enabled() -> bool {
    command()
        .args(["query", RUN_KEY, "/v", VALUE_NAME])
        .output()
        .map(|out| out.status.success())
        .unwrap_or(false)
}

#[cfg(windows)]
pub fn set_enabled(enabled: bool) -> Result<(), String> {
    if enabled {
        let exe = std::env::current_exe()
            .map_err(|e| format!("无法定位当前程序：{e}"))?
            .to_string_lossy()
            .to_string();
        if is_dev_path(&exe) {
            return Err("当前是开发构建，拒绝写入开机自启；请使用已安装版本。".into());
        }
        // The Run value is a command line: quote so paths with spaces work.
        let value = format!("\"{exe}\"");
        let out = command()
            .args([
                "add", RUN_KEY, "/v", VALUE_NAME, "/t", "REG_SZ", "/d", value.as_str(), "/f",
            ])
            .output()
            .map_err(|e| format!("运行 reg 失败：{e}"))?;
        if out.status.success() {
            Ok(())
        } else {
            Err(format!(
                "写入自启失败：{}",
                String::from_utf8_lossy(&out.stderr).trim()
            ))
        }
    } else {
        let out = command()
            .args(["delete", RUN_KEY, "/v", VALUE_NAME, "/f"])
            .output()
            .map_err(|e| format!("运行 reg 失败：{e}"))?;
        // A missing value is already the desired state.
        if out.status.success() || !is_enabled() {
            Ok(())
        } else {
            Err(format!(
                "移除自启失败：{}",
                String::from_utf8_lossy(&out.stderr).trim()
            ))
        }
    }
}

/// `claudepop autostart on|off`, for the install scripts.
pub fn run(arg: Option<&str>) -> anyhow::Result<String> {
    match arg {
        Some("on") => set_enabled(true)
            .map(|_| "已开启开机自启。".to_string())
            .map_err(anyhow::Error::msg),
        Some("off") => set_enabled(false)
            .map(|_| "已关闭开机自启。".to_string())
            .map_err(anyhow::Error::msg),
        _ => Err(anyhow::anyhow!("用法：claudepop autostart on|off")),
    }
}

#[cfg(target_os = "macos")]
mod agent {
    use std::path::{Path, PathBuf};

    const PLIST_HEAD: &str = r#"<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
"#;

    fn path() -> Option<PathBuf> {
        dirs::home_dir().map(|home| {
            home.join("Library")
                .join("LaunchAgents")
                .join(format!("{}.plist", super::AGENT_LABEL))
        })
    }

    fn xml_escape(value: &str) -> String {
        value.replace('&', "&amp;").replace('<', "&lt;")
    }

    pub(super) fn contents(exe: &str) -> String {
        format!(
            "{PLIST_HEAD}<dict>
    <key>Label</key>
    <string>{}</string>
    <key>ProgramArguments</key>
    <array>
        <string>{}</string>
        <string>daemon</string>
    </array>
    <key>RunAtLoad</key>
    <true/>
</dict>
</plist>
",
            super::AGENT_LABEL,
            xml_escape(exe)
        )
    }

    /// Enabled when the plist names this exact executable: an entry pointing
    /// at a deleted copy is as good as absent.
    pub(super) fn enabled_in(plist: &Path, exe: &str) -> bool {
        std::fs::read_to_string(plist).is_ok_and(|raw| {
            raw.contains(&format!("<string>{}</string>", xml_escape(exe)))
        })
    }

    pub fn is_enabled() -> bool {
        let (Ok(exe), Some(plist)) = (std::env::current_exe(), path()) else {
            return false;
        };
        enabled_in(&plist, &exe.to_string_lossy())
    }

    pub fn set_enabled(enabled: bool) -> Result<(), String> {
        let plist =
            path().ok_or_else(|| "找不到用户主目录，无法写入自启配置。".to_string())?;
        if !enabled {
            return match std::fs::remove_file(&plist) {
                Ok(()) => Ok(()),
                // A missing file is already the desired state.
                Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(()),
                Err(e) => Err(format!("移除自启失败：{e}")),
            };
        }
        let exe = std::env::current_exe()
            .map_err(|e| format!("无法定位当前程序：{e}"))?
            .to_string_lossy()
            .to_string();
        if super::is_dev_path(&exe) {
            return Err("当前是开发构建，拒绝写入开机自启；请使用已安装版本。".into());
        }
        // The file is all launchd needs at the next login; nothing to register now.
        if let Some(dir) = plist.parent() {
            std::fs::create_dir_all(dir).map_err(|e| format!("写入自启失败：{e}"))?;
        }
        std::fs::write(&plist, contents(&exe)).map_err(|e| format!("写入自启失败：{e}"))
    }
}

#[cfg(target_os = "macos")]
pub use agent::{is_enabled, set_enabled};

#[cfg(all(not(windows), not(target_os = "macos")))]
pub fn is_enabled() -> bool {
    false
}

#[cfg(all(not(windows), not(target_os = "macos")))]
pub fn set_enabled(_enabled: bool) -> Result<(), String> {
    Err("当前平台不支持开机自启".into())
}

#[cfg(all(test, target_os = "macos"))]
mod macos_tests {
    use super::agent::{contents, enabled_in};

    /// The plist must satisfy launchd itself, so the check is `plutil`, not a
    /// string comparison against our own output.
    #[test]
    fn plist_is_valid_and_bound_to_the_exact_executable() {
        let dir = std::env::temp_dir().join(format!("cp-agent-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let plist = dir.join("agent.plist");
        // Spaces and XML metacharacters, as real home directories can have.
        let exe = "/Users/a b & <c>/Applications/Claudepop/claudepop";
        std::fs::write(&plist, contents(exe)).unwrap();

        let lint = std::process::Command::new("/usr/bin/plutil")
            .args(["-lint"])
            .arg(&plist)
            .output()
            .unwrap();
        assert!(
            lint.status.success(),
            "{}",
            String::from_utf8_lossy(&lint.stderr)
        );
        let dumped = std::process::Command::new("/usr/bin/plutil")
            .args(["-extract", "ProgramArguments.0", "raw", "-o", "-"])
            .arg(&plist)
            .output()
            .unwrap();
        // launchd unescapes when it parses: the escape must not reach the path.
        assert_eq!(String::from_utf8_lossy(&dumped.stdout).trim(), exe);

        assert!(enabled_in(&plist, exe));
        assert!(!enabled_in(&plist, "/Users/a b & <c>/Applications/Claudepop/claudepop.old"));
        assert!(!enabled_in(&dir.join("missing.plist"), exe));
        let _ = std::fs::remove_dir_all(&dir);
    }
}

#[cfg(test)]
mod tests {
    use super::is_dev_path;

    #[test]
    fn dev_build_paths_are_rejected() {
        assert!(is_dev_path(r"C:\app\claudepop\src-tauri\target\debug\claudepop.exe"));
        assert!(is_dev_path("/home/me/project/target/release/claudepop"));
        assert!(!is_dev_path(
            r"C:\Users\me\AppData\Local\Programs\Claudepop\claudepop.exe"
        ));
    }
}
