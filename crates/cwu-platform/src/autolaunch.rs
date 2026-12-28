use std::path::Path;
use thiserror::Error;

#[derive(Debug, Error)]
pub enum AutoLaunchError {
    #[error("IO error: {0}")]
    Io(#[from] std::io::Error),
    #[error("home/library directory unavailable")]
    DirUnavailable,
}

fn xml_escape(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&apos;")
}

/// Renders a standard macOS LaunchAgent XML plist for `com.17zuonie.cwu`.
pub fn render_launch_agent_plist(exe_path: &Path) -> String {
    let escaped = xml_escape(&exe_path.to_string_lossy());
    format!(
        r#"<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
  <key>Label</key>
  <string>com.17zuonie.cwu</string>
  <key>ProgramArguments</key>
  <array>
    <string>{escaped}</string>
    <string>--autoLaunch</string>
  </array>
  <key>RunAtLoad</key>
  <true/>
</dict>
</plist>
"#
    )
}

#[cfg(windows)]
pub fn set_auto_launch(enabled: bool) -> Result<(), AutoLaunchError> {
    use winreg::enums::HKEY_CURRENT_USER;
    use winreg::RegKey;

    let hkcu = RegKey::predef(HKEY_CURRENT_USER);
    let (run_key, _) = hkcu.create_subkey(r"Software\Microsoft\Windows\CurrentVersion\Run")?;
    if enabled {
        let exe = std::env::current_exe()?;
        let val = format!("\"{}\" --autoLaunch", exe.display());
        run_key.set_value("cwu", &val)?;
    } else {
        let _ = run_key.delete_value("cwu");
    }
    Ok(())
}

#[cfg(target_os = "macos")]
pub fn set_auto_launch(enabled: bool) -> Result<(), AutoLaunchError> {
    let home = dirs::home_dir().ok_or(AutoLaunchError::DirUnavailable)?;
    let agents_dir = home.join("Library").join("LaunchAgents");
    let plist_path = agents_dir.join("com.17zuonie.cwu.plist");
    if enabled {
        std::fs::create_dir_all(&agents_dir)?;
        let exe = std::env::current_exe()?;
        let content = render_launch_agent_plist(&exe);
        std::fs::write(&plist_path, content)?;
    } else if plist_path.exists() {
        std::fs::remove_file(&plist_path)?;
    }
    Ok(())
}

#[cfg(all(not(windows), not(target_os = "macos")))]
pub fn set_auto_launch(enabled: bool) -> Result<(), AutoLaunchError> {
    tracing::info!("set_auto_launch({enabled}) skipped on unsupported platform");
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn renders_escaped_macos_launch_agent_plist() {
        let exe = Path::new("/Applications/春戊 & <Test>.app/Contents/MacOS/cwu-tauri");
        let plist = render_launch_agent_plist(exe);
        assert!(plist.contains("<string>com.17zuonie.cwu</string>"));
        assert!(plist.contains(
            "<string>/Applications/春戊 &amp; &lt;Test&gt;.app/Contents/MacOS/cwu-tauri</string>"
        ));
        assert!(plist.contains("<string>--autoLaunch</string>"));
        assert!(plist.contains("<key>RunAtLoad</key>\n  <true/>"));
    }
}
