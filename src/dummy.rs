//! Dummy game executables: where they go and how they are written.

use std::path::{Path, PathBuf};

use anyhow::{Context as _, Result};

use crate::paths;

/// The runner for this platform, compiled and embedded by `build.rs`.
static RUNNER: &[u8] = include_bytes!(env!("DQC_RUNNER"));

/// An executable name from Discord's list (e.g. `stardew valley/stardew valley.exe`)
/// split into folders and file name.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExePath {
    pub dirs: Vec<String>,
    pub file: String,
}

impl ExePath {
    /// Returns `None` for names that cannot be a file path, such as Discord's
    /// argument matchers (`>java`) or anything trying to leave the game folder.
    pub fn parse(name: &str) -> Option<Self> {
        const ILLEGAL: &[char] = &['<', '>', ':', '"', '|', '?', '*', '\0'];
        if name.is_empty() || name.contains(ILLEGAL) {
            return None;
        }
        let mut parts: Vec<String> = Vec::new();
        for part in name.split(['/', '\\']) {
            match part {
                "" => continue,
                "." | ".." => return None,
                p => parts.push(p.to_string()),
            }
        }
        let file = parts.pop()?;
        Some(Self { dirs: parts, file })
    }

    /// Full path of the dummy for game `app_id`.
    pub fn dummy_path(&self, app_id: &str) -> PathBuf {
        let mut path = paths::games_dir().join(app_id);
        path.extend(&self.dirs);
        path.join(&self.file)
    }
}

/// Make sure the dummy exists at `path` and is the current runner.
pub fn ensure(path: &Path) -> Result<()> {
    if std::fs::read(path).is_ok_and(|existing| existing == RUNNER) {
        return Ok(());
    }
    let dir = path.parent().context("dummy path has no parent folder")?;
    std::fs::create_dir_all(dir).with_context(|| format!("creating {}", dir.display()))?;
    std::fs::write(path, RUNNER).with_context(|| format!("writing {}", path.display()))?;

    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(path, std::fs::Permissions::from_mode(0o755))
            .with_context(|| format!("making {} executable", path.display()))?;
    }
    Ok(())
}

/// Delete all generated dummies. They are written again on the next Play.
pub fn delete_all() -> std::io::Result<()> {
    match std::fs::remove_dir_all(paths::games_dir()) {
        Err(err) if err.kind() == std::io::ErrorKind::NotFound => Ok(()),
        other => other,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_nested_and_plain_names() {
        let p = ExePath::parse("stardew valley/stardew valley.exe").unwrap();
        assert_eq!(p.dirs, ["stardew valley"]);
        assert_eq!(p.file, "stardew valley.exe");

        let p = ExePath::parse(r"win64\cs2.exe").unwrap();
        assert_eq!(p.dirs, ["win64"]);
        assert_eq!(p.file, "cs2.exe");

        assert_eq!(ExePath::parse("game.exe").unwrap().dirs.len(), 0);
    }

    #[test]
    fn rejects_matchers_and_traversal() {
        for bad in [
            ">javaw.exe",
            "",
            "/",
            "../evil",
            "a/../../b.exe",
            "c:/x.exe",
            "a/./b",
        ] {
            assert!(ExePath::parse(bad).is_none(), "{bad:?} should be rejected");
        }
    }

    #[test]
    fn dummy_path_stays_inside_games_dir() {
        let p = ExePath::parse("/sub/dir/game.exe").unwrap();
        let path = p.dummy_path("123");
        assert!(path.starts_with(paths::games_dir().join("123")));
        assert!(path.ends_with("sub/dir/game.exe"));
    }

    #[test]
    fn runner_is_embedded() {
        assert!(RUNNER.len() > 1000);
    }
}
