use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use thiserror::Error;

#[derive(Debug, Error)]
pub enum ToolLaunchError {
    #[error("not_found")]
    NotFound,
    #[error("spawn failed: {0}")]
    Io(#[from] std::io::Error),
}

/// Returns `true` on Windows where legacy `.exe` companion tools (Neon, Presto, Random) can run.
pub fn is_windows_only_tools_supported() -> bool {
    cfg!(windows)
}

/// Checks `tools/<name>`, `resources/extra/tools/<name>`, and `extra/tools/<name>` relative to current exe.
pub fn find_bundled_tool(exe_name: &str) -> Option<PathBuf> {
    let exe_dir = std::env::current_exe().ok()?.parent()?.to_path_buf();
    let candidates = [
        exe_dir.join("tools").join(exe_name),
        exe_dir.join("resources").join("extra").join("tools").join(exe_name),
        exe_dir.join("extra").join("tools").join(exe_name),
    ];
    candidates.into_iter().find(|p| p.exists())
}

/// Returns `%LOCALAPPDATA%\Random` on Windows, `~/Library/Application Support/Random` on macOS,
/// or `~/.local/share/Random` on other Unix platforms.
pub fn random_install_dir() -> Option<PathBuf> {
    #[cfg(windows)]
    {
        std::env::var_os("LOCALAPPDATA").map(|p| PathBuf::from(p).join("Random"))
    }
    #[cfg(target_os = "macos")]
    {
        std::env::var_os("HOME").map(|p| {
            PathBuf::from(p)
                .join("Library")
                .join("Application Support")
                .join("Random")
        })
    }
    #[cfg(all(not(windows), not(target_os = "macos")))]
    {
        std::env::var_os("HOME").map(|p| PathBuf::from(p).join(".local").join("share").join("Random"))
    }
}

pub fn find_random_exe(exe_name: &str) -> Option<PathBuf> {
    let dir = random_install_dir()?;
    let p = dir.join(exe_name);
    if p.exists() {
        Some(p)
    } else {
        None
    }
}

pub fn spawn_detached(path: &Path) -> Result<(), ToolLaunchError> {
    if !path.exists() {
        return Err(ToolLaunchError::NotFound);
    }
    let cwd = path.parent().unwrap_or_else(|| Path::new("."));
    let mut cmd = Command::new(path);
    cmd.current_dir(cwd)
        .stdin(Stdio::null())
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn random_dir_resolves_and_missing_tool_returns_none() {
        assert!(find_bundled_tool("__definitely_nonexistent_cwu_tool.exe").is_none());
        let dir = random_install_dir();
        assert!(dir.is_some());
        assert!(dir.unwrap().ends_with("Random"));
    }
}
