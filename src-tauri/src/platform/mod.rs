use std::path::PathBuf;

/// Root folder that holds the generated dummy game executables.
///
/// Windows/macOS: `games/` next to the app executable (portable layout).
/// Linux: `$XDG_DATA_HOME/discord-quest-completer/games` (default
/// `~/.local/share/...`), because the app is usually installed into a
/// read-only location such as `/usr/bin` or an AppImage mount.
pub fn base_games_dir() -> PathBuf {
    #[cfg(target_os = "linux")]
    {
        let data_home = std::env::var_os("XDG_DATA_HOME")
            .filter(|v| !v.is_empty())
            .map(PathBuf::from)
            .or_else(|| std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".local/share")));
        if let Some(dir) = data_home {
            return dir.join("discord-quest-completer").join("games");
        }
        return std::env::temp_dir().join("discord-quest-completer").join("games");
    }

    #[cfg(not(target_os = "linux"))]
    {
        let exe_path = std::env::current_exe().unwrap_or_default();
        exe_path
            .parent()
            .unwrap_or_else(|| std::path::Path::new(""))
            .join("games")
    }
}

mod standalone;
mod steam;

pub trait PlatformResolver {
    fn name(&self) -> &'static str;
    fn resolve_game_folder(&self, app_id: i64, path: &str) -> Result<PathBuf, String>;
}

#[derive(serde::Deserialize, Debug, Default, Clone, Copy)]
#[serde(rename_all = "snake_case")]
pub enum Platform {
    #[default]
    Standalone,
    Steam,
}

fn candidates(platform: &Platform) -> Vec<Box<dyn PlatformResolver>> {
    match platform {
        Platform::Standalone => vec![Box::new(standalone::StandaloneResolver)],
        Platform::Steam => vec![Box::new(steam::SteamStubResolver)],
    }
}

// Change this to switch which resolver is active for a platform with multiple candidates.
const ACTIVE_STEAM_RESOLVER: &str = "steam_stub";

pub fn resolve_game_folder(platform: &Platform, app_id: i64, path: &str) -> Result<PathBuf, String> {
    let active_name = match platform {
        Platform::Standalone => "standalone",
        Platform::Steam => ACTIVE_STEAM_RESOLVER,
    };
    candidates(platform)
        .into_iter()
        .find(|r| r.name() == active_name)
        .ok_or_else(|| format!("No resolver named '{}' registered for this platform", active_name))?
        .resolve_game_folder(app_id, path)
}
