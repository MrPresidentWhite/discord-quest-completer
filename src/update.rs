//! Update check and self-update from this repository's GitHub releases.
//!
//! Releases are tagged `v1.2.3` (see `.github/workflows/release.yml`) and carry
//! the bare executables plus a `SHA256SUMS` file. Older date-based releases
//! (`2026.12.20`) have no `v` prefix and are ignored.

use std::path::{Path, PathBuf};

use anyhow::{Context as _, Result, bail};
use semver::Version;
use serde::Deserialize;
use sha2::{Digest, Sha256};

const REPO: &str = "MrPresidentWhite/discord-quest-completer";
const USER_AGENT: &str = "discord-quest-completer";
const MAX_DOWNLOAD: u64 = 256 * 1024 * 1024;

#[cfg(target_os = "windows")]
const ASSET: &str = "discord-quest-completer-windows-x64.exe";
#[cfg(not(target_os = "windows"))]
const ASSET: &str = "discord-quest-completer-linux-x64";
const CHECKSUMS: &str = "SHA256SUMS";

#[derive(Debug, Clone)]
pub struct Release {
    pub version: Version,
    /// Release page on GitHub.
    pub url: String,
    /// Release notes (Markdown).
    pub notes: String,
    asset_url: String,
    checksums_url: String,
}

#[derive(Deserialize)]
struct ApiRelease {
    tag_name: String,
    html_url: String,
    #[serde(default)]
    body: Option<String>,
    #[serde(default)]
    draft: bool,
    #[serde(default)]
    prerelease: bool,
    #[serde(default)]
    assets: Vec<ApiAsset>,
}

#[derive(Deserialize)]
struct ApiAsset {
    name: String,
    browser_download_url: String,
}

pub fn current_version() -> Version {
    Version::parse(env!("CARGO_PKG_VERSION")).expect("Cargo version is semver")
}

/// Self-update replaces the running executable; a development build lives
/// in `target/` and must not do that.
pub fn can_install() -> bool {
    !cfg!(debug_assertions)
}

/// The latest release if it is newer than this build.
pub fn check() -> Result<Option<Release>> {
    let url = format!("https://api.github.com/repos/{REPO}/releases/latest");
    let body = ureq::get(&url)
        .header("User-Agent", USER_AGENT)
        .header("Accept", "application/vnd.github+json")
        .call()
        .context("asking GitHub for the latest release")?
        .body_mut()
        .read_to_vec()?;
    let release: ApiRelease = serde_json::from_slice(&body).context("unexpected answer")?;
    Ok(newer_release(release, &current_version()))
}

fn newer_release(release: ApiRelease, current: &Version) -> Option<Release> {
    if release.draft || release.prerelease {
        return None;
    }
    let version = Version::parse(release.tag_name.strip_prefix('v')?).ok()?;
    if version <= *current {
        return None;
    }
    let find = |name: &str| {
        release
            .assets
            .iter()
            .find(|a| a.name == name)
            .map(|a| a.browser_download_url.clone())
    };
    Some(Release {
        version,
        url: release.html_url,
        notes: release.body.unwrap_or_default(),
        asset_url: find(ASSET)?,
        checksums_url: find(CHECKSUMS)?,
    })
}

/// Download the new executable, verify its checksum and put it in place of
/// the running one. Returns the path to start after the app quits.
pub fn install(release: &Release) -> Result<PathBuf> {
    if !can_install() {
        bail!("development builds cannot update themselves");
    }
    // Resolve before replacing: afterwards Linux reports the old inode as "(deleted)".
    let exe = std::env::current_exe().context("locating the running executable")?;

    let sums =
        String::from_utf8(download(&release.checksums_url)?).context("reading SHA256SUMS")?;
    let expected = expected_sha256(&sums, ASSET)
        .with_context(|| format!("{ASSET} is missing from SHA256SUMS"))?;
    let binary = download(&release.asset_url)?;
    let actual = hex(&Sha256::digest(&binary));
    if actual != expected {
        bail!("checksum mismatch for {ASSET}: expected {expected}, got {actual}");
    }

    let staged = staging_path(&exe);
    std::fs::write(&staged, &binary).with_context(|| format!("writing {}", staged.display()))?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt as _;
        std::fs::set_permissions(&staged, std::fs::Permissions::from_mode(0o755))?;
    }
    let result = self_replace::self_replace(&staged)
        .with_context(|| format!("replacing {} (is the folder writable?)", exe.display()));
    let _ = std::fs::remove_file(&staged);
    result?;
    log::info!("installed version {}", release.version);
    Ok(exe)
}

/// Start the (new) executable; the caller quits the app right after.
pub fn restart(exe: &Path) -> Result<()> {
    std::process::Command::new(exe)
        .spawn()
        .with_context(|| format!("starting {}", exe.display()))?;
    Ok(())
}

fn download(url: &str) -> Result<Vec<u8>> {
    ureq::get(url)
        .header("User-Agent", USER_AGENT)
        .call()
        .with_context(|| format!("downloading {url}"))?
        .body_mut()
        .with_config()
        .limit(MAX_DOWNLOAD)
        .read_to_vec()
        .with_context(|| format!("downloading {url}"))
}

/// Next to the executable, so the final rename stays on one file system.
fn staging_path(exe: &Path) -> PathBuf {
    let mut name = exe.file_name().unwrap_or_default().to_os_string();
    name.push(".update");
    exe.with_file_name(name)
}

/// The hash for `file` from `sha256sum` output (`<hex>  <name>`).
fn expected_sha256(sums: &str, file: &str) -> Option<String> {
    sums.lines().find_map(|line| {
        let (hash, name) = line.split_once(char::is_whitespace)?;
        (name.trim_start().trim_start_matches('*') == file).then(|| hash.to_lowercase())
    })
}

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn api(tag: &str, assets: &[&str]) -> ApiRelease {
        ApiRelease {
            tag_name: tag.into(),
            html_url: "https://example.invalid/release".into(),
            body: None,
            draft: false,
            prerelease: false,
            assets: assets
                .iter()
                .map(|n| ApiAsset {
                    name: n.to_string(),
                    browser_download_url: format!("https://example.invalid/{n}"),
                })
                .collect(),
        }
    }

    #[test]
    fn only_newer_semver_releases_with_assets_count() {
        let current = Version::new(1, 0, 0);
        let full = [ASSET, CHECKSUMS];
        assert_eq!(
            newer_release(api("v1.1.0", &full), &current).map(|r| r.version),
            Some(Version::new(1, 1, 0))
        );
        assert!(newer_release(api("v1.0.0", &full), &current).is_none());
        assert!(newer_release(api("2026.12.20", &full), &current).is_none());
        assert!(newer_release(api("v2.0.0", &[ASSET]), &current).is_none());
        let mut pre = api("v2.0.0", &full);
        pre.prerelease = true;
        assert!(newer_release(pre, &current).is_none());
    }

    #[test]
    fn reads_sha256sum_output() {
        let sums = "ABC123  discord-quest-completer-linux-x64\n\
                    def456 *discord-quest-completer-windows-x64.exe\n";
        assert_eq!(
            expected_sha256(sums, "discord-quest-completer-linux-x64").as_deref(),
            Some("abc123")
        );
        assert_eq!(
            expected_sha256(sums, "discord-quest-completer-windows-x64.exe").as_deref(),
            Some("def456")
        );
        assert!(expected_sha256(sums, "other").is_none());
        assert_eq!(hex(&[0x0f, 0xa0]), "0fa0");
    }
}
