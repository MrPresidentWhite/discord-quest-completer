#!/usr/bin/env bash
# Packs a release build into a tarball with the usual prefix layout, so it can
# be installed for one user with:
#
#   tar -xzf discord-quest-completer-linux-x64.tar.gz -C ~/.local
#
# Usage: packaging/linux/package.sh [output-dir]   (after `cargo build --release`)
set -euo pipefail

root="$(cd "$(dirname "$0")/../.." && pwd)"
out="${1:-$root/target/package}"
name=discord-quest-completer
stage="$(mktemp -d)"
trap 'rm -rf "$stage"' EXIT

install -Dm755 "$root/target/release/$name" "$stage/bin/$name"
install -Dm644 "$root/packaging/linux/$name.desktop" "$stage/share/applications/$name.desktop"
install -Dm644 "$root/assets/icons/128x128.png" "$stage/share/icons/hicolor/128x128/apps/$name.png"
install -Dm644 "$root/assets/icons/icon.png" "$stage/share/icons/hicolor/512x512/apps/$name.png"
install -Dm644 "$root/LICENSE" "$stage/share/licenses/$name/LICENSE"

mkdir -p "$out"
tar -czf "$out/$name-linux-x64.tar.gz" --owner=0 --group=0 -C "$stage" bin share
echo "$out/$name-linux-x64.tar.gz"
