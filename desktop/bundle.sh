#!/bin/bash
# Builds "CrankUp Rune.app" (the Rune interface over the same engine) into ../dist.
# It shares the Swift app's session, device choice and My Presets in
# ~/Library/Application Support/CrankUp, but has its own bundle id, so both can be installed.
# Usage: desktop/bundle.sh [version] [build-number]
set -euo pipefail
cd "$(dirname "$0")"
VERSION="${1:-3.0.0}"
BUILD="${2:-1}"
DIST="$(cd .. && pwd)/dist"

cargo build --release
APP="$DIST/CrankUp Rune.app"
rm -rf "$APP"
mkdir -p "$APP/Contents/MacOS" "$APP/Contents/Resources"
cp target/release/CrankUp "$APP/Contents/MacOS/CrankUp"
cp ../macos/Resources/AppIcon.icns "$APP/Contents/Resources/"
sed "s/__VERSION__/$VERSION/; s/__BUILD__/$BUILD/" Resources/Info.plist > "$APP/Contents/Info.plist"
plutil -lint "$APP/Contents/Info.plist" >/dev/null
# Ad-hoc signature, as the Swift app: Gatekeeper asks once on first launch.
codesign --force --sign - --timestamp=none "$APP"
codesign --verify --strict "$APP"
echo "Built $APP"
