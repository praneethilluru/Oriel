#!/usr/bin/env bash
set -euo pipefail

ARCH="arm64"
VERSION="0.3.0"
BUILD="168"
OUT_DIR="dist/macos"
FRAMEWORK_DIR=""
UBO_DIR=""

while [[ $# -gt 0 ]]; do
  case "$1" in
    --arch) ARCH="$2"; shift 2 ;;
    --version) VERSION="$2"; shift 2 ;;
    --build) BUILD="$2"; shift 2 ;;
    --out) OUT_DIR="$2"; shift 2 ;;
    --framework) FRAMEWORK_DIR="$2"; shift 2 ;;
    --ubo-dir) UBO_DIR="$2"; shift 2 ;;
    *) echo "Unknown flag: $1" >&2; exit 2 ;;
  esac
done

case "$ARCH" in
  arm64|aarch64)
    TARGET="aarch64-apple-darwin"
    ARCH="arm64"
    ENGINE_TAG="engine-d0c9ed454901"
    ENGINE_FILE="ArdiaCore-d0c9ed454901.tar.xz"
    ENGINE_SHA256="43662f176ceea2fd89b9e8b663a9c2cbc8bafcde22b2018c9f5c798a93df1244"
    ;;
  x64|x86_64)
    TARGET="x86_64-apple-darwin"
    ARCH="x64"
    ENGINE_TAG="engine-d0c9ed454901"
    ENGINE_FILE="ArdiaCore-d0c9ed454901-mac-x64.tar.xz"
    ENGINE_SHA256="2fa0597cac50fff19a951295d5dbd616cdba6ba284d0336bc211144140d24cd6"
    ;;
  *) echo "Unsupported macOS arch: $ARCH (use arm64 or x64)" >&2; exit 2 ;;
esac

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
OUT="$ROOT/$OUT_DIR"
APP="$OUT/Oriel.app"
CONTENTS="$APP/Contents"
mkdir -p "$OUT"
rm -rf "$APP"
mkdir -p "$CONTENTS/MacOS" "$CONTENTS/Frameworks" "$CONTENTS/Resources"

if [[ ! -f "$ROOT/assets/branding/generated/macos/Oriel.icns" ]]; then
  node "$ROOT/scripts/generate_icons.mjs"
fi

if [[ -n "$FRAMEWORK_DIR" && -d "$FRAMEWORK_DIR" ]]; then
  FRAMEWORK="$(cd "$FRAMEWORK_DIR" && pwd)"
  echo "Using provided Chromium Framework at $FRAMEWORK"
else
  ENGINE_CACHE="$OUT/engine-cache-$ARCH"
  FRAMEWORK="$ENGINE_CACHE/Chromium Framework.framework"
  if [[ ! -f "$FRAMEWORK/Versions/Current/Chromium Framework" ]]; then
    mkdir -p "$ENGINE_CACHE"
    ENGINE_ARCHIVE="$ENGINE_CACHE/$ENGINE_FILE"
    if [[ ! -f "$ENGINE_ARCHIVE" ]]; then
      ENGINE_URL="https://github.com/ardia-browser/ardia/releases/download/$ENGINE_TAG/$ENGINE_FILE"
      echo "Downloading prebuilt macOS Chromium engine ($ARCH): $ENGINE_URL"
      curl -fL --retry 3 --progress-bar -o "$ENGINE_ARCHIVE" "$ENGINE_URL"
    fi
    ACTUAL_SHA="$(shasum -a 256 "$ENGINE_ARCHIVE" | awk '{print $1}')"
    if [[ "$ACTUAL_SHA" != "$ENGINE_SHA256" ]]; then
      rm -f "$ENGINE_ARCHIVE"
      echo "error: SHA-256 mismatch for $ENGINE_FILE (got $ACTUAL_SHA, expected $ENGINE_SHA256)" >&2
      exit 1
    fi
    echo "Verified SHA-256 for $ENGINE_FILE"
    rm -rf "$FRAMEWORK"
    tar -xJf "$ENGINE_ARCHIVE" -C "$ENGINE_CACHE"
    rm -f "$ENGINE_ARCHIVE"
  fi
  if [[ ! -f "$FRAMEWORK/Versions/Current/Chromium Framework" ]]; then
    echo "error: unpacked archive missing Chromium Framework.framework at $FRAMEWORK" >&2
    exit 1
  fi
fi

export MACOSX_DEPLOYMENT_TARGET="${MACOSX_DEPLOYMENT_TARGET:-14.0}"
export ARDIA_LINK_CHROMIUM_FRAMEWORK="$FRAMEWORK/Chromium Framework"
export ARDIA_RELEASE_VERSION="$VERSION"
cargo build --locked --release -p ardia-app --bin ardia --target "$TARGET"

BUILT_BIN="$ROOT/target/$TARGET/release/ardia"
cp -f "$BUILT_BIN" "$CONTENTS/MacOS/oriel"
chmod 755 "$CONTENTS/MacOS/oriel"

for shim in libardia_translate.dylib libardia_popovers.dylib; do
  SHIM_PATH="$ROOT/target/$TARGET/release/$shim"
  if [[ -f "$SHIM_PATH" ]]; then
    cp -f "$SHIM_PATH" "$CONTENTS/Frameworks/$shim"
  fi
done

if ! cp -cR "$FRAMEWORK" "$CONTENTS/Frameworks/Chromium Framework.framework" 2>/dev/null; then
  rm -rf "$CONTENTS/Frameworks/Chromium Framework.framework"
  cp -R "$FRAMEWORK" "$CONTENTS/Frameworks/Chromium Framework.framework"
fi

for helper in "$CONTENTS/Frameworks/Chromium Framework.framework"/Versions/Current/Helpers/*"Alerts).app"; do
  [[ -f "$helper/Contents/Info.plist" ]] || continue
  plutil -replace CFBundleName -string "Oriel" "$helper/Contents/Info.plist"
  plutil -replace CFBundleDisplayName -string "Oriel" "$helper/Contents/Info.plist"
done

cp -f "$ROOT/assets/branding/generated/macos/Oriel.icns" "$CONTENTS/Resources/Oriel.icns"
if [[ -f "$ROOT/crates/ardia-app/resources/Ardia.sdef" ]]; then
  cp -f "$ROOT/crates/ardia-app/resources/Ardia.sdef" "$CONTENTS/Resources/Oriel.sdef"
fi

if [[ -z "$UBO_DIR" ]]; then
  UBO_DIR="$OUT/ubo/ubo/ext"
  if [[ ! -f "$UBO_DIR/manifest.json" ]]; then
    UBO_VENDOR_DIR="$OUT/ubo" UBO_LOCKED=1 bash "$ROOT/crates/ardia-app/resources/ubo.sh"
  fi
fi
if [[ -f "$UBO_DIR/manifest.json" ]]; then
  EXT_DIR="$CONTENTS/Resources/Extensions"
  mkdir -p "$EXT_DIR/ublock"
  cp -rf "$UBO_DIR/." "$EXT_DIR/ublock/"
  rm -rf "$EXT_DIR/ublock/_metadata"
  (cd "$EXT_DIR/ublock" && find . -type f ! -path './_metadata/*' -print0 | LC_ALL=C sort -z \
    | xargs -0 shasum -a 256 | shasum -a 256 | cut -d' ' -f1) > "$EXT_DIR/ublock.fingerprint"
  if [[ -d "$ROOT/crates/ardia-app/resources/extensions/ublock-lite-settings" ]]; then
    cp -rf "$ROOT/crates/ardia-app/resources/extensions/ublock-lite-settings" "$EXT_DIR/ublock-lite-settings"
  fi
  echo "Bundled built-in uBlock Origin from $UBO_DIR"
else
  echo "error: built-in uBlock Origin directory missing at $UBO_DIR" >&2
  exit 1
fi

sed -e "s/@VERSION@/$VERSION/g" -e "s/@BUILD@/$BUILD/g" \
  "$ROOT/crates/ardia-app/resources/Info.plist" > "$CONTENTS/Info.plist"
plutil -lint "$CONTENTS/Info.plist" >/dev/null
printf 'APPL????' > "$CONTENTS/PkgInfo"

if ! otool -l "$CONTENTS/MacOS/oriel" | grep -q "@executable_path/../Frameworks"; then
  install_name_tool -add_rpath "@executable_path/../Frameworks" "$CONTENTS/MacOS/oriel"
fi

echo "Signing Oriel.app ad hoc with Chromium entitlements..."
codesign --force --deep --sign - "$APP"
if [[ -f "$ROOT/crates/ardia-app/resources/Ardia.entitlements" ]]; then
  codesign --force --sign - --entitlements "$ROOT/crates/ardia-app/resources/Ardia.entitlements" "$APP"
fi
codesign --verify --deep --strict "$APP"

echo "Created standalone macOS bundle: $APP"

if command -v hdiutil >/dev/null 2>&1; then
  DMG="$OUT/Oriel-$VERSION-macos-$ARCH.dmg"
  DMG_LOG="$OUT/hdiutil-$ARCH.log"
  DMG_OK=0
  for attempt in 1 2 3 4 5; do
    rm -f "$DMG"
    sync || true
    status=0
    hdiutil create -volname "Oriel" -srcfolder "$APP" -ov -format UDZO "$DMG" 2>&1 | tee "$DMG_LOG" || status=${PIPESTATUS[0]}
    if [[ $status -eq 0 && -f "$DMG" ]]; then
      DMG_OK=1
      break
    fi
    if [[ $attempt -lt 5 ]] && ([[ $status -eq 16 ]] || grep -qi "Resource busy" "$DMG_LOG"); then
      echo "hdiutil create hit Resource busy (attempt $attempt/5); retrying in $((attempt * 5))s..." >&2
      hdiutil detach -force "/Volumes/Oriel" >/dev/null 2>&1 || true
      sleep $((attempt * 5))
      continue
    fi
    rm -f "$DMG_LOG"
    exit "$status"
  done
  rm -f "$DMG_LOG"
  if [[ $DMG_OK -ne 1 ]]; then
    echo "error: hdiutil create failed after 5 attempts" >&2
    exit 1
  fi
  echo "Created standalone DMG: $DMG"
else
  echo "warning: hdiutil not available (run on macOS to package .dmg)" >&2
fi
