use std::path::Path;
use thiserror::Error;

#[derive(Debug, Error)]
pub enum ShellError {
    #[error("IO error: {0}")]
    Io(#[from] std::io::Error),
    #[error("path not found: {0}")]
    NotFound(String),
    #[error("ShellExecuteW failed with code {0}")]
    Win32(isize),
}

#[cfg(windows)]
fn shell_execute_open(target: &str) -> Result<(), ShellError> {
    use std::ffi::OsStr;
    use std::os::windows::ffi::OsStrExt;
    use windows_sys::Win32::UI::Shell::ShellExecuteW;
    use windows_sys::Win32::UI::WindowsAndMessaging::SW_SHOWNORMAL;

    let op: Vec<u16> = OsStr::new("open")
        .encode_wide()
        .chain(std::iter::once(0))
        .collect();
    let file: Vec<u16> = OsStr::new(target)
        .encode_wide()
        .chain(std::iter::once(0))
        .collect();
    let ret = unsafe {
        ShellExecuteW(
            std::ptr::null_mut(),
            op.as_ptr(),
            file.as_ptr(),
            std::ptr::null(),
            std::ptr::null(),
            SW_SHOWNORMAL,
        )
    };
    let code = ret as isize;
    if code <= 32 {
        return Err(ShellError::Win32(code));
    }
    Ok(())
}

pub fn open_path(path: &Path) -> Result<(), ShellError> {
    if !path.exists() {
        return Err(ShellError::NotFound(path.display().to_string()));
    }
    #[cfg(windows)]
    {
        shell_execute_open(&path.to_string_lossy())?;
    }
    #[cfg(target_os = "macos")]
    {
        std::process::Command::new("open").arg(path).spawn()?;
    }
    #[cfg(all(unix, not(target_os = "macos")))]
    {
        std::process::Command::new("xdg-open").arg(path).spawn()?;
    }
    Ok(())
}

pub fn show_item_in_folder(path: &Path) -> Result<(), ShellError> {
    if !path.exists() {
        return Err(ShellError::NotFound(path.display().to_string()));
    }
    #[cfg(windows)]
    {
        std::process::Command::new("explorer.exe")
            .arg(format!("/select,{}", path.display()))
            .spawn()?;
    }
    #[cfg(target_os = "macos")]
    {
        std::process::Command::new("open")
            .args(["-R"])
            .arg(path)
            .spawn()?;
    }
    #[cfg(all(not(windows), not(target_os = "macos")))]
    {
        let target = path.parent().unwrap_or(path);
        open_path(target)?;
    }
    Ok(())
}

pub fn open_external_url(url: &str) -> Result<(), ShellError> {
    #[cfg(windows)]
    {
        shell_execute_open(url)?;
    }
    #[cfg(target_os = "macos")]
    {
        std::process::Command::new("open").arg(url).spawn()?;
    }
    #[cfg(all(unix, not(target_os = "macos")))]
    {
        std::process::Command::new("xdg-open").arg(url).spawn()?;
    }
    Ok(())
}
