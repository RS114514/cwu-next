/// Returns `true` when the host OS uses native transparent window materials
/// (Windows 11 Mica). macOS uses an opaque overlay window so rounded corners,
/// child webviews, and unfocused states always render cleanly without muddy grey seams.
pub fn supports_native_glass() -> bool {
    #[cfg(target_os = "windows")]
    {
        read_windows_build_number().is_some_and(|b| b >= 22000)
    }
    #[cfg(not(target_os = "windows"))]
    {
        false
    }
}

#[cfg(any(target_os = "windows", test))]
pub fn parse_windows_build_number(raw: &str) -> Option<u32> {
    raw.trim().parse::<u32>().ok()
}

#[cfg(target_os = "windows")]
fn read_windows_build_number() -> Option<u32> {
    use winreg::enums::HKEY_LOCAL_MACHINE;
    use winreg::RegKey;

    let hklm = RegKey::predef(HKEY_LOCAL_MACHINE);
    let key = hklm
        .open_subkey("SOFTWARE\\Microsoft\\Windows NT\\CurrentVersion")
        .ok()?;
    let val: String = key.get_value("CurrentBuildNumber").ok()?;
    parse_windows_build_number(&val)
}

#[cfg(test)]
mod tests {
    use super::parse_windows_build_number;

    #[test]
    fn parses_windows_build_numbers() {
        assert_eq!(parse_windows_build_number("19045"), Some(19045));
        assert_eq!(parse_windows_build_number(" 22631\n"), Some(22631));
        assert_eq!(parse_windows_build_number("invalid"), None);
    }
}
