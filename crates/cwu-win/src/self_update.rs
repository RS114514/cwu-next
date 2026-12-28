use std::path::Path;
use std::process::{Command, Stdio};
use thiserror::Error;

#[derive(Debug, Error)]
pub enum SelfUpdateError {
    #[error("IO error: {0}")]
    Io(#[from] std::io::Error),
    #[error("update payload not found: {0}")]
    NotFound(String),
}

/// Replaces the currently running executable with `new_exe` after exit and relaunches it.
/// Eliminates the legacy .NET Framework `extra/updater.exe` dependency.
pub fn apply_hot_update_and_prepare_restart(new_exe: &Path) -> Result<(), SelfUpdateError> {
    if !new_exe.exists() {
        return Err(SelfUpdateError::NotFound(new_exe.display().to_string()));
    }
    let current_exe = std::env::current_exe()?;

    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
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
    }

    #[cfg(not(windows))]
    {
        tracing::info!(
            "hot update prepared: {} -> {} (auto-restart skipped on non-Windows)",
            new_exe.display(),
            current_exe.display()
        );
    }

    Ok(())
}

/// Launches a downloaded full installer executable detached from the current process.
pub fn launch_installer(installer_path: &Path) -> Result<(), SelfUpdateError> {
    if !installer_path.exists() {
        return Err(SelfUpdateError::NotFound(
            installer_path.display().to_string(),
        ));
    }
    let mut cmd = Command::new(installer_path);
    cmd.stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null());

    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        const DETACHED_PROCESS: u32 = 0x0000_0008;
        const CREATE_NEW_PROCESS_GROUP: u32 = 0x0000_0200;
        cmd.creation_flags(DETACHED_PROCESS | CREATE_NEW_PROCESS_GROUP);
    }

    let _child = cmd.spawn()?;
    Ok(())
}
