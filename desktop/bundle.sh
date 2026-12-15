#!/bin/bash
# Builds "CrankUp Rune.app" (the Rune interface over the same engine) and its installer,
# CrankUp-Rune-<version>-macOS.dmg, into ../dist.
# It shares the Swift app's session, device choice and My Presets in
# ~/Library/Application Support/CrankUp, but has its own bundle id, so both can be installed.
# Usage: desktop/bundle.sh [version] [build-number]
# UNIVERSAL=1 builds for Apple Silicon and Intel in one binary (needs both Rust targets).
set -euo pipefail
cd "$(dirname "$0")"
VERSION="${1:-3.0.0}"
BUILD="${2:-1}"
DIST="$(cd .. && pwd)/dist"
export MACOSX_DEPLOYMENT_TARGET="${MACOSX_DEPLOYMENT_TARGET:-14.0}"

if [ "${UNIVERSAL:-0}" = 1 ]; then
  cargo build --release --locked --target aarch64-apple-darwin
  cargo build --release --locked --target x86_64-apple-darwin
  mkdir -p target/universal
  BIN=target/universal/CrankUp
  lipo -create -output "$BIN" target/aarch64-apple-darwin/release/CrankUp target/x86_64-apple-darwin/release/CrankUp
else
  cargo build --release
  BIN=target/release/CrankUp
fi

APP="$DIST/CrankUp Rune.app"
rm -rf "$APP"
mkdir -p "$APP/Contents/MacOS" "$APP/Contents/Resources"
cp "$BIN" "$APP/Contents/MacOS/CrankUp"
cp ../macos/Resources/AppIcon.icns "$APP/Contents/Resources/"
sed "s/__VERSION__/$VERSION/; s/__BUILD__/$BUILD/" Resources/Info.plist > "$APP/Contents/Info.plist"
plutil -lint "$APP/Contents/Info.plist" >/dev/null
# Ad-hoc signature, as the Swift app: Gatekeeper asks once on first launch.
codesign --force --sign - --timestamp=none "$APP"
codesign --verify --strict "$APP"
lipo -info "$APP/Contents/MacOS/CrankUp"
echo "Built $APP"

# The installer: the app beside a link to Applications, to drag across.
STAGE="$(mktemp -d)"
cp -R "$APP" "$STAGE/"
ln -s /Applications "$STAGE/Applications"
DMG="$DIST/CrankUp-Rune-$VERSION-macOS.dmg"
rm -f "$DMG"
hdiutil create -volname "CrankUp Rune $VERSION" -srcfolder "$STAGE" -fs HFS+ -format UDZO -ov "$DMG" >/dev/null
rm -rf "$STAGE"
echo "Built $DMG"
