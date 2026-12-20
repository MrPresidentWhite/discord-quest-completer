<p>
  <h1 align="center">Discord Quest Completer</h1>
</p>

> A quest completer for Discord. Discord Quest Completer. I don't know what to call this, but there it is.

A desktop app for **Linux and Windows** that completes Discord Quests for games without installing them. It starts tiny dummy programs named like the real game executables, so Discord thinks the game is running.

This is a rewrite of [markterence/discord-quest-completer](https://github.com/markterence/discord-quest-completer) in Rust with [GPUI](https://www.gpui.rs/) (instead of Tauri + Vue), with native Linux support.

https://github.com/user-attachments/assets/de904123-07df-41a9-8db1-ff05cc7ccc9b

> [!WARNING]
> **Use at your own risk.** Discord has started to detect simulated games for some quests. Users report warnings and a two-week quest ban after using this tool (see issue #74). Completing quests without playing is against Discord's Terms of Service.
>
> Discord also no longer lists executables for many newer games, and some quests check the game's Steam installation (see #48). For those games a dummy will not count. If you know a game's real executable name, you can add it to the game in the app yourself.

---

## 📥 Installation

Download the latest build from the Releases page of this repository.

### Linux

```bash
tar -xzf discord-quest-completer-linux-x64.tar.gz -C ~/.local
```

This installs the app to `~/.local/bin`, plus a menu entry and icon. Start "Discord Quest Completer" from your app menu (or run `discord-quest-completer`).

> [!IMPORTANT]
> Use the **native** Discord client (deb, rpm or tar.gz). It was tested and works with game detection and quest progress.
> Discord installed as a **Flatpak** runs in its own sandbox and most likely cannot see the dummy processes.

### Windows

Unzip `discord-quest-completer-windows-x64.zip` to a folder you can write to (not `C:\Program Files`) and run `discord-quest-completer.exe`. The dummy games are created in a `games` folder next to it.

> [!NOTE]
> The Windows build is new and not tested much yet. Please report problems.

## 🎮 Usage

1. Search for the game of your quest on the left and press **Add**.
2. In **My games**, press **Play** next to an executable. Discord should now show you as playing the game.
3. Keep it running until the quest is done, then press **Stop**. Closing the app stops all dummies.

If a game has no executable, or the wrong one, use **+ Add executable** on its card and enter the real name, e.g. `opera.exe` or `Binaries/Win64/Game.exe`. Folders matter: Discord often checks the end of the path.

The **Games** tab lists every game in Discord's list, alphabetically. Filter it by text or jump to a first letter (`#` for names starting with a digit or symbol) and add games from there.

The **Logs** tab shows what the app did. In **Settings** you can switch between light and dark mode, choose where the game list comes from (Discord or the mirror), clear the cache and delete the dummy files. The **Updates** tab checks for new versions and shows the changelog.

### Updates

The app checks this repository's GitHub releases at startup and shows a notice when a new version is out. The **Updates** tab downloads it, verifies its SHA-256 checksum and replaces the app; **Restart now** starts the new version (running dummies are stopped). Nothing is installed without your click. On Linux the self-update replaces the binary in `~/.local/bin`; the menu entry and icons stay as they are.

## ⚙️ How it works

- The app downloads Discord's list of detectable games (`/api/applications/detectable`) and caches it. If the download fails, it tries the other source, then the cache.
- The mirror is a copy of that list on this repository's GitHub Pages, refreshed daily by `.github/workflows/pages.yaml`; the original project's mirror is the fallback.
- **Play** writes a dummy program under the executable's name and starts it. Discord detects games by the names of running processes.
- **Linux:** the dummy is a ~6 KB C program that just sleeps. No window is needed. Most games only list Windows executables; Discord on Linux accepts a native process with the Windows name (e.g. `hollow_knight.exe`), presumably because it detects games running through Wine/Proton the same way.
- **Windows:** the dummy is a small Win32 program without C runtime that shows a little window and tray icon.
- Dummies are started and stopped by process ID, so other processes with the same name are never touched.

### Where files go

| | Linux | Windows |
|---|---|---|
| Dummy games | `~/.local/share/discord-quest-completer/games/` | `games\` next to the app |
| Game list and icons (cache) | `~/.cache/discord-quest-completer/` | `%LOCALAPPDATA%\discord-quest-completer\` |
| Your games and settings | `~/.config/discord-quest-completer/state.json` | `%APPDATA%\discord-quest-completer\state.json` |

To uninstall, delete the app and these folders. On Linux:

```bash
rm -f ~/.local/bin/discord-quest-completer ~/.local/share/applications/discord-quest-completer.desktop
rm -f ~/.local/share/icons/hicolor/*/apps/discord-quest-completer.png
rm -rf ~/.local/share/licenses/discord-quest-completer ~/.local/share/discord-quest-completer \
       ~/.cache/discord-quest-completer ~/.config/discord-quest-completer
```

## 🧑‍💻 Development

Requirements:

- Rust via [rustup](https://rustup.rs/). The version is pinned in `rust-toolchain.toml` and installed automatically.
- **Linux:** a C compiler and the GPUI dependencies. On Fedora:
  `sudo dnf install gcc libxkbcommon-devel libxkbcommon-x11-devel wayland-devel libxcb-devel vulkan-loader-devel fontconfig-devel freetype-devel alsa-lib-devel libzstd-devel`.
  On image-based systems (Silverblue, Kinoite, Bazzite) build inside a `toolbox` or `distrobox` container.
- **Windows:** Visual Studio Build Tools with the C++ workload (MSVC). The dummy is compiled with `cl.exe`.

```bash
cargo run              # debug build
cargo test             # tests
cargo build --release  # release build
packaging/linux/package.sh   # Linux tarball in target/package/
```

**Releases:** set `version` in `Cargo.toml` (semantic versioning, `1.2.3`), add a `## [1.2.3] - date` section to `CHANGELOG.md` (it becomes the release notes and is shown in the app; a test fails without it), push, then run the *Release* workflow. It tags `v1.2.3` and publishes the release; a version like `1.3.0-beta.1` becomes a pre-release. `2026.12.20` was the last release with the original date-based scheme.

`build.rs` compiles the dummy runner (`runner/linux/main.c` or `runner/windows/main.cpp`) and embeds it into the app. CI (`.github/workflows/ci.yml`) checks formatting and runs Clippy and the tests on Linux and Windows; `release.yml` builds the packages and creates a draft release.

## Disclaimer

This tool is intended for educational purposes and personal use. Please respect Discord's Terms of Service and the rights of game publishers and advertisers.

The creators and maintainers of this project are not liable for any damages, account suspensions or other consequences that may arise from using this software. Use at your own risk.

Discord is a registered trademark of Discord Inc. It is referenced here for descriptive purposes only and does not imply any affiliation with, sponsorship by or endorsement by Discord Inc.

## Credits and license

Based on [Discord Quest Completer](https://github.com/markterence/discord-quest-completer) by Mark Terence Tiglao, who also publishes the game list mirror this app can use. If you want to support the original author: [GitHub Sponsors](https://github.com/sponsors/markterence) · [PayPal](https://paypal.me/MarkTerenceTiglao).

[MIT License](LICENSE) © Mark Terence Tiglao - 2025
