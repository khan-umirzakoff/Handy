#!/usr/bin/env bash
# Builds the native GPUI pill (desktop/pill) and stages it where Tauri's
# bundle.externalBin expects it: src-tauri/binaries/shivir-pill-<target triple>.
# Run by beforeDevCommand / beforeBuildCommand on macOS (tauri.macos.conf.json).
set -euo pipefail

root="$(cd "$(dirname "$0")/.." && pwd)"
host="$(rustc -vV | awk '/^host:/ {print $2}')"
triple="${TAURI_ENV_TARGET_TRIPLE:-$host}"
# shortcut: no universal-apple-darwin (would need both arches plus lipo); add it if CI ever builds universal.
target_dir="${PILL_TARGET_DIR:-$root/pill/target}"

args=(build --release --no-default-features --manifest-path "$root/pill/Cargo.toml")
out="$target_dir/release/shivir-pill"
if [ "$triple" != "$host" ]; then
  args+=(--target "$triple")
  out="$target_dir/$triple/release/shivir-pill"
fi

CARGO_TARGET_DIR="$target_dir" cargo "${args[@]}"
mkdir -p "$root/src-tauri/binaries"
cp "$out" "$root/src-tauri/binaries/shivir-pill-$triple"
