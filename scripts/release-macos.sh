#!/usr/bin/env bash
# Build the macOS .dmg and attach it to the GitHub release of the current version.
# Run scripts/release.ps1 on Windows first: it creates the release this script uploads to.
# Needs: rustup targets aarch64-apple-darwin + x86_64-apple-darwin, `cargo install tauri-cli`, gh.
set -euo pipefail

root="$(cd "$(dirname "$0")/.." && pwd)"
src="$root/src-tauri"
version="$(python3 -c 'import json,sys;print(json.load(open(sys.argv[1]))["version"])' "$src/tauri.conf.json")"

cd "$src"
cargo tauri build --target universal-apple-darwin --bundles dmg

dmg="$(ls "$src"/target/universal-apple-darwin/release/bundle/dmg/*_"$version"_*.dmg | head -n 1)"
mkdir -p "$root/release"
cp "$dmg" "$root/release/Anime-Sama.dmg"

gh release upload "$version" "$root/release/Anime-Sama.dmg" --repo 1undra/anime-sama-fr-desktop --clobber
