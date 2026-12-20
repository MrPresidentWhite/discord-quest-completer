# Changelog

All notable changes to this project. The app shows this file in the Updates tab, and each release on GitHub uses its version's section as release notes.

Versions use [semantic versioning](https://semver.org/) (`1.2.3`, tagged `v1.2.3`) since 1.0.0. Before that, releases were named by date.

## [1.0.0] - 2026-12-20

### Added
- **Games** tab: every game in Discord's list, alphabetically. Filter by text, jump to a first letter (`#` for digits and symbols) and show only games with or without executables. Add games right from the list.
- **Updates** tab: the app checks GitHub for a new release at startup and can download and install it in place (checksum verified, only when you click), then restart.
- Changelog in the Updates tab: what's new in the installed version and all earlier releases.

### Changed
- Versions now follow semantic versioning (`v1.0.0`) instead of dates.
- The update settings moved from Settings to the new Updates tab.

## [2026.12.20] - 2026-12-20

First release of the rewrite.

### Added
- Native app in Rust with GPUI, replacing Tauri and Vue. Runs on Linux and Windows.
- Linux support: a tiny headless dummy that Discord on Linux detects, also under Windows executable names.
- Look of the original app with light and dark mode, the original logo and game icons from Discord.
- Home, Logs and Settings tabs.
- Custom executables per game, for games where Discord lists none or the wrong one.
- Choice of game list source (Discord or the mirror) with fallback to the other source and a local cache.
- Own daily mirror of Discord's game list on GitHub Pages.
- Notice about the risk of Discord detecting simulated games.

### Removed
- macOS support.
- The experimental Rich Presence (RPC) test feature.
