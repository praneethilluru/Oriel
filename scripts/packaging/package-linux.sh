#!/usr/bin/env bash
set -euo pipefail

ARCH="x86_64"
VERSION="0.3.0"
OUT_DIR="dist/linux"
UBO_DIR=""

while [[ $# -gt 0 ]]; do
  case "$1" in
    --arch) ARCH="$2"; shift 2 ;;
    --version) VERSION="$2"; shift 2 ;;
    --out) OUT_DIR="$2"; shift 2 ;;
    --ubo-dir) UBO_DIR="$2"; shift 2 ;;
    *) echo "Unknown flag: $1" >&2; exit 2 ;;
  esac
done

case "$ARCH" in
  x86_64|x64) TARGET="x86_64-unknown-linux-gnu"; DEB_ARCH="amd64"; ARCH="x86_64" ;;
  arm64|aarch64) TARGET="aarch64-unknown-linux-gnu"; DEB_ARCH="arm64"; ARCH="arm64" ;;
  *) echo "Unsupported Linux arch: $ARCH (use x86_64 or arm64)" >&2; exit 2 ;;
esac

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
OUT="$ROOT/$OUT_DIR"
STAGE="$OUT/stage-$ARCH"
mkdir -p "$OUT"
rm -rf "$STAGE"
mkdir -p "$STAGE/opt/oriel" "$STAGE/usr/bin" "$STAGE/usr/share/applications" "$STAGE/usr/share/metainfo" "$STAGE/usr/share/icons/hicolor"

if [[ ! -d "$ROOT/assets/branding/generated/linux/hicolor" ]]; then
  node "$ROOT/scripts/generate_icons.mjs"
fi

ARDIA_RELEASE_VERSION="$VERSION" cargo build --locked --release -p ardia-app-host --target "$TARGET"

cp -f "$ROOT/target/$TARGET/release/libardia_app_host.so" "$STAGE/opt/oriel/libardia_app.so"
cp -rf "$ROOT/assets/branding/generated/linux/hicolor/." "$STAGE/usr/share/icons/hicolor/"
cp -f "$ROOT/assets/branding/generated/linux/dev.praneethreddy.oriel.desktop" "$STAGE/usr/share/applications/dev.praneethreddy.oriel.desktop"

if [[ -z "$UBO_DIR" ]]; then
  UBO_DIR="$OUT/ubo/ubo/ext"
  if [[ ! -d "$UBO_DIR" ]]; then
    UBO_VENDOR_DIR="$OUT/ubo" UBO_LOCKED=1 bash "$ROOT/crates/ardia-app/resources/ubo.sh"
  fi
fi
if [[ -d "$UBO_DIR" ]]; then
  mkdir -p "$STAGE/opt/oriel/extensions/ublock-origin"
  cp -rf "$UBO_DIR/." "$STAGE/opt/oriel/extensions/ublock-origin/"
  echo "Bundled built-in uBlock Origin from $UBO_DIR"
else
  echo "error: built-in uBlock Origin directory missing at $UBO_DIR" >&2
  exit 1
fi

cat > "$STAGE/usr/bin/oriel" <<'EOF'
#!/usr/bin/env bash
exec /opt/oriel/oriel "$@"
EOF
chmod +x "$STAGE/usr/bin/oriel"

cat > "$STAGE/usr/share/metainfo/dev.praneethreddy.oriel.metainfo.xml" <<EOF
<?xml version="1.0" encoding="UTF-8"?>
<component type="desktop-application">
  <id>dev.praneethreddy.oriel</id>
  <name>Oriel</name>
  <summary>Fast, designer-grade Chromium browser with built-in uBlock Origin</summary>
  <developer id="dev.praneethreddy">
    <name>Praneeth Reddy</name>
  </developer>
  <metadata_license>CC0-1.0</metadata_license>
  <project_license>GPL-3.0-only</project_license>
  <url type="homepage">https://oriel.browser</url>
  <launchable type="desktop-id">dev.praneethreddy.oriel.desktop</launchable>
  <provides>
    <binary>oriel</binary>
  </provides>
</component>
EOF

TARBALL="$OUT/Oriel-$VERSION-linux-$ARCH.tar.gz"
tar -C "$STAGE" -czf "$TARBALL" .
echo "Created tarball: $TARBALL"

if command -v dpkg-deb >/dev/null 2>&1; then
  mkdir -p "$STAGE/DEBIAN"
  cat > "$STAGE/DEBIAN/control" <<EOF
Package: oriel
Version: $VERSION
Section: web
Priority: optional
Architecture: $DEB_ARCH
Maintainer: Praneeth Reddy <maintainer@oriel.browser>
Homepage: https://oriel.browser
Description: Oriel Browser — fast, designer-grade Chromium browser with GPUI and built-in uBlock Origin.
EOF
  DEB_PATH="$OUT/oriel_${VERSION}_${DEB_ARCH}.deb"
  dpkg-deb --build "$STAGE" "$DEB_PATH"
  echo "Created .deb: $DEB_PATH"
else
  echo "warning: dpkg-deb not installed; skipping .deb" >&2
fi

if command -v appimagetool >/dev/null 2>&1; then
  APPDIR="$OUT/Oriel-$ARCH.AppDir"
  rm -rf "$APPDIR"
  cp -a "$STAGE" "$APPDIR"
  cp -f "$STAGE/usr/share/applications/dev.praneethreddy.oriel.desktop" "$APPDIR/dev.praneethreddy.oriel.desktop"
  cp -f "$STAGE/usr/share/icons/hicolor/256x256/apps/dev.praneethreddy.oriel.png" "$APPDIR/dev.praneethreddy.oriel.png"
  cat > "$APPDIR/AppRun" <<'EOF'
#!/usr/bin/env bash
HERE="$(dirname "$(readlink -f "$0")")"
exec "$HERE/usr/bin/oriel" "$@"
EOF
  chmod +x "$APPDIR/AppRun"
  appimagetool "$APPDIR" "$OUT/Oriel-$VERSION-linux-$ARCH.AppImage"
  echo "Created AppImage: $OUT/Oriel-$VERSION-linux-$ARCH.AppImage"
else
  echo "warning: appimagetool not installed; skipping .AppImage" >&2
fi
