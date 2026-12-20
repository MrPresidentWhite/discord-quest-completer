//! The user's game list and settings, kept between runs.

use std::collections::HashMap;

use serde::{Deserialize, Serialize};

use crate::paths;

const STATE_FILE: &str = "state.json";

#[derive(Debug, Default, Serialize, Deserialize)]
pub struct State {
    /// Discord application ids of the games the user added, in order.
    #[serde(default)]
    pub games: Vec<String>,
    /// Executable names the user added per game, for games where Discord's
    /// list has none (or not the right one).
    #[serde(default)]
    pub custom_executables: HashMap<String, Vec<String>>,
    #[serde(default)]
    pub settings: Settings,
}

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ThemeChoice {
    #[default]
    System,
    Light,
    Dark,
}

/// Where the list of detectable games is downloaded from.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ListSource {
    /// Discord's API.
    #[default]
    Discord,
    /// The copy the original project publishes on GitHub Pages.
    Mirror,
}

#[derive(Debug, Default, Clone, Serialize, Deserialize)]
pub struct Settings {
    #[serde(default)]
    pub theme: ThemeChoice,
    #[serde(default)]
    pub list_source: ListSource,
    /// The user closed the notice about Discord warning accounts.
    #[serde(default)]
    pub risk_notice_dismissed: bool,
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn old_state_files_without_settings_still_load() {
        let state: State = serde_json::from_str(r#"{"games":["1"]}"#).unwrap();
        assert_eq!(state.games, ["1"]);
        assert_eq!(state.settings.theme, ThemeChoice::System);
        assert_eq!(state.settings.list_source, ListSource::Discord);
        assert!(state.custom_executables.is_empty());
    }
}
