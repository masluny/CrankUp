#!/bin/bash
# Builds CrankUp.app (universal: Apple Silicon + Intel) and a drag-to-install DMG in ../dist.
# Usage: macos/bundle.sh [version] [build-number]
set -euo pipefail
cd "$(dirname "$0")"
VERSION="${1:-2.8.2}"
BUILD="${2:-1}"
DIST="$(cd .. && pwd)/dist"
ARCHS=(--arch arm64 --arch x86_64)

swift build -c release "${ARCHS[@]}" --product CrankUp
BIN="$(swift build -c release "${ARCHS[@]}" --show-bin-path)/CrankUp"

APP="$DIST/CrankUp.app"
rm -rf "$APP"
mkdir -p "$APP/Contents/MacOS" "$APP/Contents/Resources"
cp "$BIN" "$APP/Contents/MacOS/CrankUp"
cp ../shared/catalog.xml Resources/AppIcon.icns Resources/Preset.icns "$APP/Contents/Resources/"
sed "s/__VERSION__/$VERSION/; s/__BUILD__/$BUILD/" Resources/Info.plist > "$APP/Contents/Info.plist"
plutil -lint "$APP/Contents/Info.plist" >/dev/null
# Ad-hoc signature: required for Apple Silicon. A Developer ID signature and
# notarisation would remove the Gatekeeper prompt on first launch.
codesign --force --sign - --timestamp=none "$APP"
codesign --verify --strict "$APP"
lipo -info "$APP/Contents/MacOS/CrankUp"

STAGE="$(mktemp -d)"
cp -R "$APP" "$STAGE/"
ln -s /Applications "$STAGE/Applications"
DMG="$DIST/CrankUp-$VERSION-macOS.dmg"
rm -f "$DMG"
hdiutil create -volname "CrankUp $VERSION" -srcfolder "$STAGE" -fs HFS+ -format UDZO -ov "$DMG" >/dev/null
rm -rf "$STAGE"
echo "Built $DMG"
