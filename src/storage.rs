//! Portable filesystem policy shared by controls and rankings. Native Windows uses its own wide-path backend.

use std::{env, io, path::PathBuf};

/// Resolve an absolute platform root with a home-directory fallback.
fn data_root(os: &str, home: Option<PathBuf>, configured: Option<PathBuf>) -> Option<PathBuf> {
    let configured = configured.filter(|path| path.is_absolute());
    match os {
        "windows" => configured.or_else(|| home.map(|path| path.join("AppData/Local"))),
        "macos" => home.map(|path| path.join("Library/Application Support")),
        _ => configured.or_else(|| home.map(|path| path.join(".local/share"))),
    }
}

/// Locate the per-user RustyEgg directory or report a missing root.
pub fn directory() -> io::Result<PathBuf> {
    let variable = if cfg!(windows) {
        "LOCALAPPDATA"
    } else {
        "XDG_DATA_HOME"
    };
    let root = data_root(
        env::consts::OS,
        env::home_dir(),
        env::var_os(variable).map(PathBuf::from),
    );
    root.map(|path| path.join("RustyEgg"))
        .ok_or_else(|| io::Error::other("Cannot locate user data directory"))
}

#[test]
fn per_user_storage() {
    let home = env::temp_dir();
    let custom = home.join("custom");
    for os in ["windows", "linux"] {
        assert_eq!(
            data_root(os, Some(home.clone()), Some(custom.clone())),
            Some(custom.clone())
        );
    }
    assert_eq!(
        data_root("linux", Some(home.clone()), Some("relative".into())),
        Some(home.join(".local/share"))
    );
    assert_eq!(
        data_root("macos", Some(home.clone()), Some(custom)),
        Some(home.join("Library/Application Support"))
    );
}

/// Distinguish absent data from unreadable or invalid UTF-8 files.
pub fn read_optional(path: &std::path::Path) -> io::Result<Option<String>> {
    match std::fs::read_to_string(path) {
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(None),
        result => result.map(Some),
    }
}

// Replace the old file only after the entire new file has been written.
/// Write a process-specific sibling before renaming it over the old file.
pub fn save(path: &std::path::Path, text: String) -> io::Result<()> {
    use std::fs;
    let parent = path.parent().ok_or(io::ErrorKind::InvalidInput)?;
    fs::create_dir_all(parent)?;
    let temp = path.with_extension(format!("{}.tmp", std::process::id()));
    fs::write(&temp, text)?;
    fs::rename(temp, path)
}
