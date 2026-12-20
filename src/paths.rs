//! Where the app keeps its files.

use std::path::PathBuf;

const APP_DIR: &str = "discord-quest-completer";

/// Root folder for the generated dummy game executables.
///
/// - Linux: `$XDG_DATA_HOME/discord-quest-completer/games` (usually
///   `~/.local/share/...`), since the app itself lives in a read-only place
///   such as `/usr/bin` or an AppImage mount.
/// - Windows: `games\` next to the app executable (portable layout, as before).
pub fn games_dir() -> PathBuf {
    #[cfg(target_os = "windows")]
    {
        std::env::current_exe()
            .ok()
            .and_then(|exe| exe.parent().map(|dir| dir.join("games")))
            .unwrap_or_else(|| PathBuf::from("games"))
    }

    #[cfg(not(target_os = "windows"))]
    {
        dirs::data_dir()
            .unwrap_or_else(std::env::temp_dir)
            .join(APP_DIR)
            .join("games")
    }
}

/// Cache for the downloaded list of detectable games.
pub fn cache_dir() -> PathBuf {
    dirs::cache_dir()
        .unwrap_or_else(std::env::temp_dir)
        .join(APP_DIR)
}

/// Delete everything in the cache (game list and icons).
pub fn clear_cache() -> std::io::Result<()> {
    match std::fs::remove_dir_all(cache_dir()) {
        Err(err) if err.kind() == std::io::ErrorKind::NotFound => Ok(()),
        other => other,
    }
}

/// Persistent app state (the user's game list).
pub fn config_dir() -> PathBuf {
    dirs::config_dir()
        .unwrap_or_else(std::env::temp_dir)
        .join(APP_DIR)
}

/// Write `contents` to `path` via a temporary file, so a crash never leaves a
/// half-written file behind.
pub fn write_atomic(path: &std::path::Path, contents: &[u8]) -> std::io::Result<()> {
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)?;
    }
    let tmp = path.with_extension("tmp");
    std::fs::write(&tmp, contents)?;
    std::fs::rename(&tmp, path)
}
