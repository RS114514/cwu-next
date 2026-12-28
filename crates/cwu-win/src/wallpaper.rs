use std::path::Path;
use thiserror::Error;

#[derive(Debug, Error)]
pub enum WallpaperError {
    #[error("wallpaper file not found: {0}")]
    NotFound(String),
    #[error("SystemParametersInfoW failed with Win32 error code {0}")]
    Win32(u32),
    #[error("desktop wallpaper API is only supported on Windows")]
    UnsupportedPlatform,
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

#[cfg(not(windows))]
pub fn set_desktop_wallpaper(path: &Path) -> Result<(), WallpaperError> {
    if !path.exists() {
        return Err(WallpaperError::NotFound(path.display().to_string()));
    }
    tracing::info!(
        "set_desktop_wallpaper skipped on non-Windows host: {}",
        path.display()
    );
    Ok(())
}
