use std::path::Path;
use thiserror::Error;

#[derive(Debug, Error)]
pub enum WallpaperError {
    #[error("wallpaper file not found: {0}")]
    NotFound(String),
    #[error("SystemParametersInfoW failed with Win32 error code {0}")]
    Win32(u32),
    #[error("osascript failed: {0}")]
    MacOs(String),
    #[error("IO error: {0}")]
    Io(#[from] std::io::Error),
}

/// Builds the AppleScript command to set wallpaper on all macOS desktops.
pub fn build_macos_wallpaper_script(path: &Path) -> String {
    let raw = path.to_string_lossy();
    let escaped = raw.replace('\\', "\\\\").replace('"', "\\\"");
    format!(
        r#"tell application "System Events" to tell every desktop to set picture to POSIX file "{escaped}""#
    )
}

#[cfg(windows)]
pub fn set_desktop_wallpaper(path: &Path) -> Result<(), WallpaperError> {
    use std::os::windows::ffi::OsStrExt;
    use windows_sys::Win32::Foundation::GetLastError;
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        SystemParametersInfoW, SPIF_SENDCHANGE, SPIF_UPDATEINIFILE, SPI_SETDESKWALLPAPER,
    };

    if !path.exists() {
        return Err(WallpaperError::NotFound(path.display().to_string()));
    }
    let wide: Vec<u16> = path
        .as_os_str()
        .encode_wide()
        .chain(std::iter::once(0))
        .collect();
    let ok = unsafe {
        SystemParametersInfoW(
            SPI_SETDESKWALLPAPER,
            0,
            wide.as_ptr() as *mut core::ffi::c_void,
            SPIF_UPDATEINIFILE | SPIF_SENDCHANGE,
        )
    };
    if ok == 0 {
        let code = unsafe { GetLastError() };
        return Err(WallpaperError::Win32(code));
    }
    Ok(())
}

#[cfg(target_os = "macos")]
pub fn set_desktop_wallpaper(path: &Path) -> Result<(), WallpaperError> {
    use std::process::Command;

    if !path.exists() {
        return Err(WallpaperError::NotFound(path.display().to_string()));
    }
    let script = build_macos_wallpaper_script(path);
    let output = Command::new("osascript").args(["-e", &script]).output()?;
    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr).trim().to_string();
        return Err(WallpaperError::MacOs(if stderr.is_empty() {
            format!("exit status {}", output.status)
        } else {
            stderr
        }));
    }
    Ok(())
}

#[cfg(all(not(windows), not(target_os = "macos")))]
pub fn set_desktop_wallpaper(path: &Path) -> Result<(), WallpaperError> {
    if !path.exists() {
        return Err(WallpaperError::NotFound(path.display().to_string()));
    }
    tracing::info!(
        "set_desktop_wallpaper skipped on unsupported platform: {}",
        path.display()
    );
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn escapes_quotes_and_backslashes_in_macos_applescript() {
        let p = Path::new(r#"/Users/test/Pictures/my "daily" \wall.jpg"#);
        let script = build_macos_wallpaper_script(p);
        assert_eq!(
            script,
            r#"tell application "System Events" to tell every desktop to set picture to POSIX file "/Users/test/Pictures/my \"daily\" \\wall.jpg""#
        );
    }
}
