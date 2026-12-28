use std::path::Path;
use std::process::Command;
use thiserror::Error;

#[derive(Debug, Error)]
pub enum ShellError {
    #[error("IO error: {0}")]
    Io(#[from] std::io::Error),
    #[error("path not found: {0}")]
    NotFound(String),
}

pub fn open_path(path: &Path) -> Result<(), ShellError> {
    if !path.exists() {
        return Err(ShellError::NotFound(path.display().to_string()));
    }
    #[cfg(windows)]
    {
        Command::new("cmd")
            .args(["/C", "start", "", &path.to_string_lossy()])
            .spawn()?;
    }
    #[cfg(target_os = "macos")]
    {
        Command::new("open").arg(path).spawn()?;
    }
    #[cfg(all(unix, not(target_os = "macos")))]
    {
        Command::new("xdg-open").arg(path).spawn()?;
    }
    Ok(())
}

pub fn show_item_in_folder(path: &Path) -> Result<(), ShellError> {
    if !path.exists() {
        return Err(ShellError::NotFound(path.display().to_string()));
    }
    #[cfg(windows)]
    {
        Command::new("explorer.exe")
            .arg(format!("/select,{}", path.display()))
            .spawn()?;
    }
    #[cfg(target_os = "macos")]
    {
        Command::new("open").args(["-R"]).arg(path).spawn()?;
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
        Command::new("cmd")
            .args(["/C", "start", "", url])
            .spawn()?;
    }
    #[cfg(target_os = "macos")]
    {
        Command::new("open").arg(url).spawn()?;
    }
    #[cfg(all(unix, not(target_os = "macos")))]
    {
        Command::new("xdg-open").arg(url).spawn()?;
    }
    Ok(())
}
