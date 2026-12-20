use std::path::PathBuf;

use super::PlatformResolver;

pub struct StandaloneResolver;

impl PlatformResolver for StandaloneResolver {
    fn name(&self) -> &'static str {
        "standalone"
    }

    fn resolve_game_folder(&self, app_id: i64, path: &str) -> Result<PathBuf, String> {
        Ok(super::base_games_dir().join(app_id.to_string()).join(path))
    }
}
