//! Game icons from Discord's CDN, cached on disk.

use std::sync::Arc;

use anyhow::{Context as _, Result};
use gpui_kit::{Image, ImageFormat};

use crate::paths;

const MAX_ICON_BYTES: u64 = 2 * 1024 * 1024;

/// The app logo (the original project's gamepad).
pub fn logo() -> Arc<Image> {
    Arc::new(Image::from_bytes(
        ImageFormat::Svg,
        include_bytes!("../assets/logo.svg").to_vec(),
    ))
}

/// Load the icon of game `app_id` from the disk cache or Discord's CDN.
/// Blocking; run it on a background thread.
pub fn load(app_id: &str, icon_hash: &str) -> Result<Arc<Image>> {
    // Both come from Discord's API; keep them from escaping the cache folder.
    anyhow::ensure!(
        !app_id.is_empty()
            && !icon_hash.is_empty()
            && app_id.chars().all(|c| c.is_ascii_digit())
            && icon_hash
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || c == '_'),
        "unexpected icon id"
    );
    let path = paths::cache_dir()
        .join("icons")
        .join(format!("{app_id}-{icon_hash}.png"));

    let bytes = match std::fs::read(&path) {
        Ok(bytes) => bytes,
        Err(_) => {
            let url =
                format!("https://cdn.discordapp.com/app-icons/{app_id}/{icon_hash}.png?size=128");
            let bytes = ureq::get(&url)
                .header("User-Agent", "discord-quest-completer")
                .call()
                .context("downloading icon")?
                .body_mut()
                .with_config()
                .limit(MAX_ICON_BYTES)
                .read_to_vec()
                .context("reading icon")?;
            if let Err(err) = paths::write_atomic(&path, &bytes) {
                log::warn!("could not cache icon {}: {err}", path.display());
            }
            bytes
        }
    };
    Ok(Arc::new(Image::from_bytes(ImageFormat::Png, bytes)))
}
