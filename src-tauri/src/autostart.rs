//! Per-user autostart.
//!
//! The registry `HKCU\...\Run` value is the source of truth, matching what
//! `install.ps1` writes. Keeping it out of `config.json` avoids two states that
//! can drift apart.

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

#[cfg(not(windows))]
pub fn is_enabled() -> bool {
    false
}

#[cfg(not(windows))]
pub fn set_enabled(_enabled: bool) -> Result<(), String> {
    Err("当前平台不支持开机自启".into())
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
