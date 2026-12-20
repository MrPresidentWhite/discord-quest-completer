//! The "Quest" look: Tailwind grays with indigo accents, like the original app.

use gpui_kit::component::{Theme, ThemeMode, ThemeRegistry};
use gpui_kit::{App, Window};

use crate::storage::ThemeChoice;

const THEME_JSON: &str = include_str!("../assets/theme.json");

/// Register the Quest light/dark themes.
pub fn init(cx: &mut App) {
    let registry = ThemeRegistry::global_mut(cx);
    if let Err(err) = registry.load_themes_from_str(THEME_JSON) {
        log::warn!("could not load the Quest theme, using the default: {err:#}");
    }
    let themes = registry.themes();
    let light = themes.get("Quest Light").cloned();
    let dark = themes.get("Quest Dark").cloned();

    let theme = Theme::global_mut(cx);
    if let Some(light) = light {
        theme.light_theme = light;
    }
    if let Some(dark) = dark {
        theme.dark_theme = dark;
    }
}

/// Switch to light, dark, or whatever the system uses.
pub fn apply(choice: ThemeChoice, window: Option<&mut Window>, cx: &mut App) {
    match choice {
        ThemeChoice::System => Theme::sync_system_appearance(window, cx),
        ThemeChoice::Light => Theme::change(ThemeMode::Light, window, cx),
        ThemeChoice::Dark => Theme::change(ThemeMode::Dark, window, cx),
    }
}
