//! Discord's list of detectable games: download, cache and search.

use std::time::SystemTime;

use anyhow::{Context as _, Result};
use serde::{Deserialize, Serialize};

use crate::paths;
use crate::storage::ListSource;

const DISCORD_URL: &str = "https://discord.com/api/applications/detectable";
/// Copies of Discord's list on GitHub Pages, refreshed daily by
/// `.github/workflows/pages.yaml`: this repository's own, then the original
/// project's as a fallback.
const MIRROR_URLS: [&str; 2] = [
    "https://mrpresidentwhite.github.io/discord-quest-completer/detectable.json",
    "https://markterence.github.io/discord-quest-completer/detectable.json",
];
const CACHE_FILE: &str = "detectable.json";
/// The response is ~10 MB; ureq's default body limit is exactly that.
const MAX_BODY: u64 = 64 * 1024 * 1024;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Game {
    pub id: String,
    pub name: String,
    #[serde(default)]
    pub aliases: Vec<String>,
    #[serde(default)]
    pub executables: Vec<Executable>,
    #[serde(default)]
    pub icon_hash: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Executable {
    pub name: String,
    pub os: String,
    #[serde(default)]
    pub is_launcher: bool,
}

/// Executable `os` value Discord uses for the platform we run on.
pub fn current_os() -> &'static str {
    if cfg!(target_os = "windows") {
        "win32"
    } else {
        "linux"
    }
}

impl Game {
    /// Executables to offer for this platform. Most games only list `win32`
    /// executables; on Linux those still work (Discord matches the process
    /// name), so they are used as a fallback. Returns `(executables, is_fallback)`.
    pub fn launchable_executables(&self) -> (Vec<&Executable>, bool) {
        let valid: Vec<&Executable> = self
            .executables
            .iter()
            .filter(|exe| crate::dummy::ExePath::parse(&exe.name).is_some())
            .collect();
        let native: Vec<&Executable> = valid
            .iter()
            .copied()
            .filter(|exe| exe.os == current_os())
            .collect();
        if !native.is_empty() {
            return (native, false);
        }
        let fallback: Vec<&Executable> =
            valid.into_iter().filter(|exe| exe.os == "win32").collect();
        let is_fallback = !fallback.is_empty();
        (fallback, is_fallback)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Source {
    Discord,
    Mirror,
    Cache,
}

impl Source {
    pub fn label(self) -> &'static str {
        match self {
            Source::Discord => "from Discord",
            Source::Mirror => "from the mirror",
            Source::Cache => "cached",
        }
    }
}

pub struct GameList {
    pub games: Vec<Game>,
    pub source: Source,
    pub updated: SystemTime,
    /// Lower-cased name and aliases per game, for searching.
    keys: Vec<(String, Vec<String>)>,
}

impl GameList {
    fn new(games: Vec<Game>, source: Source, updated: SystemTime) -> Self {
        let keys = games
            .iter()
            .map(|g| {
                (
                    g.name.to_lowercase(),
                    g.aliases.iter().map(|a| a.to_lowercase()).collect(),
                )
            })
            .collect();
        Self {
            games,
            source,
            updated,
            keys,
        }
    }

    /// Download the list from the preferred source, then the other one, and
    /// cache it; fall back to the cache if both downloads fail.
    pub fn load(preferred: ListSource) -> Result<Self> {
        let discord = [(Source::Discord, DISCORD_URL)];
        let mirrors = MIRROR_URLS.map(|url| (Source::Mirror, url));
        let order: Vec<(Source, &str)> = match preferred {
            ListSource::Discord => discord.into_iter().chain(mirrors).collect(),
            ListSource::Mirror => mirrors.into_iter().chain(discord).collect(),
        };
        let mut errors = Vec::new();
        for (source, url) in order {
            match fetch(url) {
                Ok(games) => {
                    if let Err(err) = save_cache(&games) {
                        log::warn!("could not write game list cache: {err:#}");
                    }
                    log::info!("loaded {} games {}", games.len(), source.label());
                    return Ok(Self::new(games, source, SystemTime::now()));
                }
                Err(err) => {
                    log::warn!("could not download the game list from {url}: {err:#}");
                    errors.push(format!("{err:#}"));
                }
            }
        }
        let (games, updated) = load_cache().with_context(|| {
            format!(
                "downloads failed ({}) and there is no usable cache",
                errors.join("; ")
            )
        })?;
        log::info!("loaded {} games from the cache", games.len());
        Ok(Self::new(games, Source::Cache, updated))
    }

    pub fn find(&self, id: &str) -> Option<&Game> {
        self.games.iter().find(|g| g.id == id)
    }

    /// Indices of games matching `query`, best matches first.
    pub fn search(&self, query: &str, limit: usize) -> Vec<usize> {
        let query = query.trim().to_lowercase();
        if query.is_empty() {
            return Vec::new();
        }
        let mut hits: Vec<(u8, usize, usize)> = self
            .keys
            .iter()
            .enumerate()
            .filter_map(|(i, (name, aliases))| {
                let rank = if *name == query {
                    0
                } else if name.starts_with(&query) {
                    1
                } else if name.split_whitespace().any(|w| w.starts_with(&query)) {
                    2
                } else if name.contains(&query) {
                    3
                } else if aliases.iter().any(|a| a.contains(&query)) {
                    4
                } else {
                    return None;
                };
                Some((rank, name.len(), i))
            })
            .collect();
        hits.sort_unstable();
        hits.into_iter().take(limit).map(|(_, _, i)| i).collect()
    }
}

fn fetch(url: &str) -> Result<Vec<Game>> {
    let mut response = ureq::get(url)
        .header("User-Agent", "discord-quest-completer")
        .call()
        .context("request failed")?;
    let body = response
        .body_mut()
        .with_config()
        .limit(MAX_BODY)
        .read_to_vec()
        .context("reading the response failed")?;
    let games: Vec<Game> = serde_json::from_slice(&body).context("unexpected response")?;
    anyhow::ensure!(!games.is_empty(), "the game list is empty");
    Ok(games)
}

fn save_cache(games: &[Game]) -> Result<()> {
    let json = serde_json::to_vec(games)?;
    paths::write_atomic(&paths::cache_dir().join(CACHE_FILE), &json)?;
    Ok(())
}

fn load_cache() -> Result<(Vec<Game>, SystemTime)> {
    let path = paths::cache_dir().join(CACHE_FILE);
    let bytes = std::fs::read(&path).with_context(|| format!("reading {}", path.display()))?;
    let updated = std::fs::metadata(&path)
        .and_then(|m| m.modified())
        .unwrap_or(SystemTime::UNIX_EPOCH);
    let games = serde_json::from_slice(&bytes).context("cache file is corrupt")?;
    Ok((games, updated))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn game(id: &str, name: &str, aliases: &[&str]) -> Game {
        Game {
            id: id.into(),
            name: name.into(),
            aliases: aliases.iter().map(|a| a.to_string()).collect(),
            executables: vec![],
            icon_hash: None,
        }
    }

    #[test]
    fn search_ranks_exact_prefix_word_contains_alias() {
        let list = GameList::new(
            vec![
                game("1", "Super Celeste Kart", &[]),
                game("2", "Celeste", &[]),
                game("3", "Celestial Odyssey", &[]),
                game("4", "Hollow Knight", &["celeste-like"]),
                game("5", "Uncelestial", &[]),
            ],
            Source::Cache,
            SystemTime::UNIX_EPOCH,
        );
        let ids: Vec<&str> = list
            .search("Celeste", 10)
            .into_iter()
            .map(|i| list.games[i].id.as_str())
            .collect();
        assert_eq!(ids, ["2", "1", "4"]);
        assert_eq!(list.search("celest", 10).len(), 5);
        assert!(list.search("   ", 10).is_empty());
    }

    #[test]
    fn launchable_prefers_native_then_win32() {
        let exe = |name: &str, os: &str| Executable {
            name: name.into(),
            os: os.into(),
            is_launcher: false,
        };
        let mut g = game("1", "X", &[]);
        g.executables = vec![
            exe("x.exe", "win32"),
            exe("x.app", "darwin"),
            exe(">java", "win32"),
        ];
        let (list, fallback) = g.launchable_executables();
        assert_eq!(list.len(), 1);
        assert_eq!(list[0].name, "x.exe");
        assert_eq!(fallback, current_os() != "win32");

        g.executables.push(exe("x", current_os()));
        let (list, fallback) = g.launchable_executables();
        assert!(!fallback);
        assert_eq!(list.last().unwrap().os, current_os());
    }
}
