#!/usr/bin/env bash
set -euo pipefail

ARCH="arm64"
VERSION="0.3.0"
BUILD="1"
OUT_DIR="dist/macos"
UBO_DIR=""

while [[ $# -gt 0 ]]; do
  case "$1" in
    --arch) ARCH="$2"; shift 2 ;;
    --version) VERSION="$2"; shift 2 ;;
    --build) BUILD="$2"; shift 2 ;;
    --out) OUT_DIR="$2"; shift 2 ;;
    --ubo-dir) UBO_DIR="$2"; shift 2 ;;
    *) echo "Unknown flag: $1" >&2; exit 2 ;;
  esac
done

case "$ARCH" in
  arm64|aarch64) TARGET="aarch64-apple-darwin"; ARCH="arm64" ;;
  x64|x86_64) TARGET="x86_64-apple-darwin"; ARCH="x64" ;;
  *) echo "Unsupported macOS arch: $ARCH (use arm64 or x64)" >&2; exit 2 ;;
esac

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
OUT="$ROOT/$OUT_DIR"
APP="$OUT/Oriel.app"
mkdir -p "$OUT"
rm -rf "$APP"
mkdir -p "$APP/Contents/MacOS" "$APP/Contents/Resources"

if [[ ! -f "$ROOT/assets/branding/generated/macos/Oriel.icns" ]]; then
  node "$ROOT/scripts/generate_icons.mjs"
fi

ARDIA_RELEASE_VERSION="$VERSION" cargo build --locked --release -p ardia-app --bin ardia --target "$TARGET"

cp -f "$ROOT/target/$TARGET/release/ardia" "$APP/Contents/MacOS/oriel"
chmod +x "$APP/Contents/MacOS/oriel"
cp -f "$ROOT/assets/branding/generated/macos/Oriel.icns" "$APP/Contents/Resources/Oriel.icns"
if [[ -z "$UBO_DIR" ]]; then
  UBO_DIR="$OUT/ubo/ubo/ext"
  if [[ ! -d "$UBO_DIR" ]]; then
    UBO_VENDOR_DIR="$OUT/ubo" UBO_LOCKED=1 bash "$ROOT/crates/ardia-app/resources/ubo.sh"
  fi
fi
if [[ -d "$UBO_DIR" ]]; then
  mkdir -p "$APP/Contents/Resources/extensions/ublock-origin"
  cp -rf "$UBO_DIR/." "$APP/Contents/Resources/extensions/ublock-origin/"
  echo "Bundled built-in uBlock Origin from $UBO_DIR"
else
  echo "error: built-in uBlock Origin directory missing at $UBO_DIR" >&2
  exit 1
fi
sed -e "s/@VERSION@/$VERSION/g" -e "s/@BUILD@/$BUILD/g" \
  "$ROOT/crates/ardia-app/resources/Info.plist" > "$APP/Contents/Info.plist"

echo "Created macOS bundle: $APP"

if command -v hdiutil >/dev/null 2>&1; then
  DMG="$OUT/Oriel-$VERSION-macos-$ARCH.dmg"
  rm -f "$DMG"
  hdiutil create -volname "Oriel" -srcfolder "$APP" -ov -format UDZO "$DMG"
  echo "Created DMG: $DMG"
else
  echo "warning: hdiutil not available (run on macOS to package .dmg)" >&2
fi
