use std::path::Path;
use thiserror::Error;

#[derive(Debug, Error)]
pub enum SelfUpdateError {
    #[error("IO error: {0}")]
    Io(#[from] std::io::Error),
    #[error("update payload not found: {0}")]
    NotFound(String),
    #[error("不支持在当前平台自动应用此更新包")]
    UnsupportedPlatform,
}

/// Replaces the currently running executable with `new_exe` after exit and relaunches it on Windows,
/// or opens the update package on macOS for user-confirmed installation.
pub fn apply_hot_update_and_prepare_restart(new_exe: &Path) -> Result<(), SelfUpdateError> {
    if !new_exe.exists() {
        return Err(SelfUpdateError::NotFound(new_exe.display().to_string()));
    }

    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        use std::process::{Command, Stdio};
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        let current_exe = std::env::current_exe()?;
        let cur = current_exe.to_string_lossy();
        let src = new_exe.to_string_lossy();
        let script = format!(
            "ping 127.0.0.1 -n 3 > nul & copy /y \"{src}\" \"{cur}\" & del /f /q \"{src}\" & start \"\" \"{cur}\""
        );
        Command::new("cmd")
            .args(["/C", &script])
            .creation_flags(CREATE_NO_WINDOW)
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()?;
        return Ok(());
    }

    #[cfg(target_os = "macos")]
    {
        use std::process::Command;
        Command::new("open").arg(new_exe).spawn()?;
        return Ok(());
    }

    #[cfg(all(not(windows), not(target_os = "macos")))]
    {
        tracing::info!(
            "hot update payload ready at {} (manual replacement required on this platform)",
            new_exe.display()
        );
        Err(SelfUpdateError::UnsupportedPlatform)
    }
}

/// Launches a downloaded installer package (`.exe` on Windows, `.dmg`/`.pkg`/`.app` on macOS).
pub fn launch_installer(installer_path: &Path) -> Result<(), SelfUpdateError> {
    if !installer_path.exists() {
        return Err(SelfUpdateError::NotFound(
            installer_path.display().to_string(),
        ));
    }

    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        use std::process::{Command, Stdio};
        const DETACHED_PROCESS: u32 = 0x0000_0008;
        const CREATE_NEW_PROCESS_GROUP: u32 = 0x0000_0200;
        let mut cmd = Command::new(installer_path);
        cmd.stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .creation_flags(DETACHED_PROCESS | CREATE_NEW_PROCESS_GROUP);
        let _child = cmd.spawn()?;
        return Ok(());
    }

    #[cfg(target_os = "macos")]
    {
        use std::process::Command;
        Command::new("open").arg(installer_path).spawn()?;
        return Ok(());
    }

    #[cfg(all(not(windows), not(target_os = "macos")))]
    {
        Err(SelfUpdateError::UnsupportedPlatform)
    }
}
