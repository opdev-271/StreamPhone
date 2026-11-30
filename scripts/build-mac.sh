#!/bin/bash
# Builds StreamPhone for macOS on a Mac: StreamPhone.app and a .dmg to install it.
#
#   ./scripts/build-mac.sh             for this Mac's processor (Apple silicon or Intel)
#   ./scripts/build-mac.sh universal   one app for both (takes about twice as long)
#
# Needs: Xcode Command Line Tools (xcode-select --install), Rust
# (https://rustup.rs) and Node.js 20 or newer (https://nodejs.org).
# The result is in the folder `vydani` and is not signed: see the README,
# "macOS", for opening it the first time.

set -euo pipefail
cd "$(dirname "$0")/.."
ROOT="$(pwd)"
MODE="${1:-native}"

missing() {
  echo "Missing: $1" >&2
  echo "  $2" >&2
  exit 1
}

[ "$(uname -s)" = "Darwin" ] || missing "a Mac" "This script builds the macOS app and has to run on macOS."
xcode-select -p >/dev/null 2>&1 || missing "Xcode Command Line Tools" "Run: xcode-select --install"
command -v cargo >/dev/null 2>&1 || missing "Rust" "Install it from https://rustup.rs, then open a new Terminal window."
command -v npm >/dev/null 2>&1 || missing "Node.js" "Install version 20 or newer from https://nodejs.org"

VERSION="$(sed -n 's/^version = "\(.*\)"/\1/p' crates/app/Cargo.toml | head -1)"
echo "== StreamPhone $VERSION for macOS ($MODE)"

echo "== 1/3 The interface"
(cd ui && npm ci --no-audit --no-fund && npm run build)

echo "== 2/3 The agent"
mkdir -p crates/app/bin
if [ "$MODE" = "universal" ]; then
  rustup target add aarch64-apple-darwin x86_64-apple-darwin
  cargo build --release -p streamphone-agent --target aarch64-apple-darwin
  cargo build --release -p streamphone-agent --target x86_64-apple-darwin
  # The app carries the agent's command-line program next to itself (for the
  # hooks of AI tools); Tauri looks for it under the build's target name.
  lipo -create -output crates/app/bin/streamphone-agent-universal-apple-darwin \
    target/aarch64-apple-darwin/release/streamphone-agent target/x86_64-apple-darwin/release/streamphone-agent
  BUNDLE_ARGS=(--target universal-apple-darwin)
  OUT="target/universal-apple-darwin/release/bundle"
else
  TRIPLE="$(rustc -vV | sed -n 's/^host: //p')"
  cargo build --release -p streamphone-agent
  cp target/release/streamphone-agent "crates/app/bin/streamphone-agent-$TRIPLE"
  BUNDLE_ARGS=()
  OUT="target/release/bundle"
fi

echo "== 3/3 The app and the .dmg"
(cd crates/app && npx --yes @tauri-apps/cli@2 build --bundles app,dmg "${BUNDLE_ARGS[@]+"${BUNDLE_ARGS[@]}"}")

mkdir -p vydani
DMG="$(ls -t "$OUT"/dmg/*.dmg | head -1)"
cp "$DMG" vydani/
echo
echo "Done: $ROOT/vydani/$(basename "$DMG")"
echo "The app itself: $ROOT/$OUT/macos/StreamPhone.app"
