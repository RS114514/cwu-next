use thiserror::Error;

#[derive(Debug, Error)]
pub enum AutoLaunchError {
    #[error("IO error: {0}")]
    Io(#[from] std::io::Error),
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

#[cfg(not(windows))]
pub fn set_auto_launch(enabled: bool) -> Result<(), AutoLaunchError> {
    tracing::info!("set_auto_launch({enabled}) skipped on non-Windows host");
    Ok(())
}
