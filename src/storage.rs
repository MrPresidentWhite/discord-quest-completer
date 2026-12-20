//! The user's own game list, kept between runs.

use serde::{Deserialize, Serialize};

use crate::paths;

const STATE_FILE: &str = "state.json";

#[derive(Debug, Default, Serialize, Deserialize)]
pub struct State {
    /// Discord application ids of the games the user added, in order.
    #[serde(default)]
    pub games: Vec<String>,
}

impl State {
    pub fn load() -> Self {
        let path = paths::config_dir().join(STATE_FILE);
        match std::fs::read(&path) {
            Ok(bytes) => serde_json::from_slice(&bytes).unwrap_or_else(|err| {
                log::warn!("ignoring unreadable {}: {err}", path.display());
                Self::default()
            }),
            Err(_) => Self::default(),
        }
    }

    pub fn save(&self) {
        let path = paths::config_dir().join(STATE_FILE);
        let result = serde_json::to_vec_pretty(self)
            .map_err(std::io::Error::other)
            .and_then(|json| paths::write_atomic(&path, &json));
        if let Err(err) = result {
            log::warn!("could not save {}: {err}", path.display());
        }
    }
}
