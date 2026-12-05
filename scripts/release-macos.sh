#!/usr/bin/env bash
# Build the full release from a Mac: Windows installer (cross-compiled), macOS .dmg (universal)
# and latest.yml, then publish them as the GitHub release of the version in tauri.conf.json.
# Like release.ps1, an existing release with the same version is deleted and recreated.
#
# Usage: scripts/release-macos.sh [--dry-run]   (--dry-run builds everything but publishes nothing)
#
# One-time setup:
#   brew install gh nsis llvm && gh auth login
#   rustup target add aarch64-apple-darwin x86_64-apple-darwin x86_64-pc-windows-msvc
#   cargo install tauri-cli cargo-xwin --locked
set -euo pipefail

repo="1undra/anime-sama-fr-desktop"
dry_run=false
[[ "${1:-}" == "--dry-run" ]] && dry_run=true

# Homebrew's rustup keeps its cargo proxies out of PATH; cargo-xwin needs LLVM's tools.
export PATH="/opt/homebrew/opt/llvm/bin:/opt/homebrew/opt/rustup/bin:$HOME/.cargo/bin:$PATH"
# makensis crashes (std::bad_alloc) under the "C" locale.
export LC_ALL=en_US.UTF-8 LANG=en_US.UTF-8

root="$(cd "$(dirname "$0")/.." && pwd)"
src="$root/src-tauri"
out="$root/release"
version="$(python3 -c 'import json,sys;print(json.load(open(sys.argv[1]))["version"])' "$src/tauri.conf.json")"

for tool in cargo cargo-tauri cargo-xwin makensis python3; do
    command -v "$tool" >/dev/null || { echo "Outil manquant : $tool (voir l'en-tête du script)" >&2; exit 1; }
done
if ! $dry_run; then
    command -v gh >/dev/null || { echo "Outil manquant : gh" >&2; exit 1; }
    gh auth status >/dev/null 2>&1 || { echo "gh n'est pas connecté : lance gh auth login" >&2; exit 1; }
fi

echo "==> Version $version"
cd "$src"

echo "==> macOS (.dmg universel)"
cargo tauri build --target universal-apple-darwin --bundles dmg
dmg="$src/target/universal-apple-darwin/release/bundle/dmg/Anime Sama_${version}_universal.dmg"

echo "==> Windows (installeur NSIS)"
cargo tauri build --runner cargo-xwin --target x86_64-pc-windows-msvc --bundles nsis
setup="$src/target/x86_64-pc-windows-msvc/release/bundle/nsis/Anime Sama_${version}_x64-setup.exe"

for file in "$dmg" "$setup"; do
    [[ -f "$file" ]] || { echo "Fichier introuvable : $file" >&2; exit 1; }
done

rm -rf "$out"
mkdir -p "$out"
cp "$setup" "$out/Anime-Sama.exe"
cp "$dmg" "$out/Anime-Sama.dmg"

# Same latest.yml as release.ps1: base64 SHA-512 of the Windows installer.
python3 - "$out" "$version" <<'EOF'
import base64, datetime, hashlib, sys
out, version = sys.argv[1], sys.argv[2]
with open(f"{out}/Anime-Sama.exe", "rb") as file:
    digest = base64.b64encode(hashlib.sha512(file.read()).digest()).decode()
now = datetime.datetime.now(datetime.timezone.utc)
date = now.strftime("%Y-%m-%dT%H:%M:%S.") + f"{now.microsecond // 1000:03d}Z"
with open(f"{out}/latest.yml", "w", newline="\n") as file:
    file.write(
        f"version: {version}\nfiles:\n  - url: Anime-Sama.exe\n    sha512: {digest}\n"
        f"path: Anime-Sama.exe\nsha512: {digest}\nreleaseDate: '{date}'"
    )
EOF

ls -la "$out"

if $dry_run; then
    echo "==> Dry run : rien n'a été publié."
    exit 0
fi

echo "==> Publication de la release $version"
if gh release view "$version" --repo "$repo" >/dev/null 2>&1; then
    gh release delete "$version" --repo "$repo" --yes
fi
gh release create "$version" "$out/Anime-Sama.exe" "$out/Anime-Sama.dmg" "$out/latest.yml" \
    --repo "$repo" --title "$version" --generate-notes
