#!/usr/bin/env bash
set -euo pipefail

ARCH="x86_64"
VERSION="0.3.0"
OUT_DIR="dist/linux"
ENGINE_DIR=""
UBO_DIR=""

while [[ $# -gt 0 ]]; do
  case "$1" in
    --arch) ARCH="$2"; shift 2 ;;
    --version) VERSION="$2"; shift 2 ;;
    --out) OUT_DIR="$2"; shift 2 ;;
    --engine-dir) ENGINE_DIR="$2"; shift 2 ;;
    --ubo-dir) UBO_DIR="$2"; shift 2 ;;
    *) echo "Unknown flag: $1" >&2; exit 2 ;;
  esac
done

case "$ARCH" in
  x86_64|x64)
    TARGET="x86_64-unknown-linux-gnu"
    DEB_ARCH="amd64"
    ARCH="x86_64"
    ENGINE_TAG="engine-853a99a3467e"
    ENGINE_FILE="ArdiaCore-853a99a3467e-linux-x64.tar.xz"
    ENGINE_SHA256="a02cf97fbeca691e034f62636e3a66bd9443ae2a02cc0213d5dfb9077a2de408"
    ENGINE_SUBDIR="ardiacore-linux-x64"
    ;;
  arm64|aarch64)
    TARGET="aarch64-unknown-linux-gnu"
    DEB_ARCH="arm64"
    ARCH="arm64"
    ENGINE_TAG="engine-853a99a3467e"
    ENGINE_FILE="ArdiaCore-853a99a3467e-linux-arm64.tar.xz"
    ENGINE_SHA256="e91404519f1771a95548f0d2faeaeecd31daf9a5b06c86a77768e31535db75cd"
    ENGINE_SUBDIR="ardiacore-linux-arm64"
    ;;
  *) echo "Unsupported Linux arch: $ARCH (use x86_64 or arm64)" >&2; exit 2 ;;
esac

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
OUT="$ROOT/$OUT_DIR"
STAGE="$OUT/stage-$ARCH"
RUNTIME="$STAGE/opt/oriel/lib/ardia"
mkdir -p "$OUT"
rm -rf "$STAGE"
mkdir -p "$RUNTIME" "$STAGE/opt/oriel/bin" "$STAGE/usr/bin" "$STAGE/usr/share/applications" "$STAGE/usr/share/metainfo" "$STAGE/usr/share/icons/hicolor" "$STAGE/etc/apparmor.d"

if [[ ! -d "$ROOT/assets/branding/generated/linux/hicolor" ]]; then
  node "$ROOT/scripts/generate_icons.mjs"
fi

if [[ -n "$ENGINE_DIR" && -f "$ENGINE_DIR/chrome" ]]; then
  ENGINE_ROOT="$(cd "$ENGINE_DIR" && pwd)"
  echo "Using provided Linux Chromium engine at $ENGINE_ROOT"
else
  ENGINE_CACHE="$OUT/engine-cache-$ARCH"
  ENGINE_ROOT="$ENGINE_CACHE/$ENGINE_SUBDIR"
  if [[ ! -f "$ENGINE_ROOT/chrome" ]]; then
    mkdir -p "$ENGINE_CACHE"
    ENGINE_ARCHIVE="$ENGINE_CACHE/$ENGINE_FILE"
    if [[ ! -f "$ENGINE_ARCHIVE" ]]; then
      ENGINE_URL="https://github.com/ardia-browser/ardia/releases/download/$ENGINE_TAG/$ENGINE_FILE"
      echo "Downloading prebuilt Linux Chromium engine ($ARCH): $ENGINE_URL"
      curl -fL --retry 3 --progress-bar -o "$ENGINE_ARCHIVE" "$ENGINE_URL"
    fi
    ACTUAL_SHA="$(sha256sum "$ENGINE_ARCHIVE" | awk '{print $1}')"
    if [[ "$ACTUAL_SHA" != "$ENGINE_SHA256" ]]; then
      rm -f "$ENGINE_ARCHIVE"
      echo "error: SHA-256 mismatch for $ENGINE_FILE (got $ACTUAL_SHA, expected $ENGINE_SHA256)" >&2
      exit 1
    fi
    echo "Verified SHA-256 for $ENGINE_FILE"
    rm -rf "$ENGINE_ROOT"
    tar -xJf "$ENGINE_ARCHIVE" -C "$ENGINE_CACHE"
    rm -f "$ENGINE_ARCHIVE"
  fi
  if [[ ! -f "$ENGINE_ROOT/chrome" ]]; then
    echo "error: unpacked engine missing chrome binary at $ENGINE_ROOT/chrome" >&2
    exit 1
  fi
fi

CURRENT_RUSTFLAGS="${RUSTFLAGS:-}"
if [[ "$CURRENT_RUSTFLAGS" != *"--build-id"* ]]; then
  export RUSTFLAGS="${CURRENT_RUSTFLAGS:+$CURRENT_RUSTFLAGS }-C link-arg=-Wl,--build-id=sha1"
fi
ARDIA_RELEASE_VERSION="$VERSION" cargo build --locked --release -p ardia-app-host --target "$TARGET"

cp -a "$ENGINE_ROOT/." "$RUNTIME/"
find "$RUNTIME/locales" -name '*.info' -delete 2>/dev/null || true
if [[ -f "$RUNTIME/chrome_sandbox" ]]; then
  mv -f "$RUNTIME/chrome_sandbox" "$RUNTIME/chrome-sandbox"
  chmod 755 "$RUNTIME/chrome-sandbox"
fi
mv -f "$RUNTIME/chrome" "$RUNTIME/ardia"
chmod 755 "$RUNTIME/ardia"
cat > "$RUNTIME/chrome" <<'EOF'
#!/bin/sh
exec "$(dirname -- "$(readlink -f -- "$0")")/ardia" "$@"
EOF
chmod 755 "$RUNTIME/chrome"

cp -f "$ROOT/target/$TARGET/release/libardia_app_host.so" "$RUNTIME/libardia_app.so"
chmod 755 "$RUNTIME/libardia_app.so"
cp -f "$ROOT/scripts/linux/ardia-launch" "$RUNTIME/ardia-launch"
chmod 755 "$RUNTIME/ardia-launch"
printf '%s\n' "$VERSION" > "$RUNTIME/VERSION"

if [[ -z "$UBO_DIR" ]]; then
  UBO_DIR="$OUT/ubo/ubo/ext"
  if [[ ! -f "$UBO_DIR/manifest.json" ]]; then
    UBO_VENDOR_DIR="$OUT/ubo" UBO_LOCKED=1 bash "$ROOT/crates/ardia-app/resources/ubo.sh"
  fi
fi
if [[ -f "$UBO_DIR/manifest.json" ]]; then
  EXT_DIR="$RUNTIME/Resources/Extensions"
  mkdir -p "$EXT_DIR/ublock"
  cp -rf "$UBO_DIR/." "$EXT_DIR/ublock/"
  rm -rf "$EXT_DIR/ublock/_metadata"
  python3 - "$EXT_DIR/ublock" "$EXT_DIR/ublock.fingerprint" <<'PY'
import hashlib, pathlib, sys
root = pathlib.Path(sys.argv[1])
dest = pathlib.Path(sys.argv[2])
lines = []
for p in sorted(root.rglob("*")):
    if not p.is_file() or p.is_symlink():
        continue
    rel = p.relative_to(root).as_posix()
    if rel == "_metadata" or rel.startswith("_metadata/"):
        continue
    h = hashlib.sha256(p.read_bytes()).hexdigest()
    lines.append(f"{h}  ./{rel}\n")
dest.write_text(hashlib.sha256("".join(lines).encode("utf-8")).hexdigest() + "\n", encoding="utf-8")
PY
  if [[ -d "$ROOT/crates/ardia-app/resources/extensions/ublock-lite-settings" ]]; then
    cp -rf "$ROOT/crates/ardia-app/resources/extensions/ublock-lite-settings" "$EXT_DIR/ublock-lite-settings"
  fi
  echo "Bundled built-in uBlock Origin from $UBO_DIR"
else
  echo "error: built-in uBlock Origin directory missing at $UBO_DIR" >&2
  exit 1
fi

cat > "$STAGE/opt/oriel/bin/oriel" <<'EOF'
#!/usr/bin/env sh
exec /opt/oriel/lib/ardia/ardia-launch "$@"
EOF
chmod 755 "$STAGE/opt/oriel/bin/oriel"

cat > "$STAGE/usr/bin/oriel" <<'EOF'
#!/usr/bin/env sh
exec /opt/oriel/lib/ardia/ardia-launch "$@"
EOF
chmod 755 "$STAGE/usr/bin/oriel"

cp -rf "$ROOT/assets/branding/generated/linux/hicolor/." "$STAGE/usr/share/icons/hicolor/"
cp -f "$ROOT/assets/branding/generated/linux/dev.praneethreddy.oriel.desktop" "$STAGE/usr/share/applications/dev.praneethreddy.oriel.desktop"
cat > "$STAGE/etc/apparmor.d/oriel" <<'EOF'
abi <abi/4.0>,
include <tunables/global>

profile ardia /opt/oriel/lib/ardia/ardia flags=(unconfined) {
  userns,

  include if exists <local/oriel>
}
EOF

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
echo "Created standalone tarball: $TARBALL"

if command -v dpkg-deb >/dev/null 2>&1; then
  INSTALLED_KB="$(du -sk "$STAGE" | awk '{print $1}')"
  mkdir -p "$STAGE/DEBIAN"
  cat > "$STAGE/DEBIAN/control" <<EOF
Package: oriel
Version: $VERSION
Section: web
Priority: optional
Architecture: $DEB_ARCH
Installed-Size: $INSTALLED_KB
Depends: libasound2t64 | libasound2, libatk1.0-0t64 | libatk1.0-0, libatk-bridge2.0-0t64 | libatk-bridge2.0-0, libcairo2, libcups2t64 | libcups2, libdbus-1-3, libdrm2, libexpat1, libfontconfig1, libfreetype6, libgbm1, libgcc-s1, libgtk-3-0t64 | libgtk-3-0, libnspr4, libnss3, libpango-1.0-0, libstdc++6, libuuid1, libx11-6, libx11-xcb1, libxcb1, libxcomposite1, libxdamage1, libxext6, libxfixes3, libxkbcommon0, libxkbcommon-x11-0, libxrandr2, libxshmfence1, xdg-utils
Provides: www-browser
Maintainer: Praneeth Reddy <maintainer@oriel.browser>
Homepage: https://oriel.browser
Description: Oriel Browser — fast, designer-grade Chromium browser with GPUI and built-in uBlock Origin.
EOF
  cat > "$STAGE/DEBIAN/postinst" <<'EOF'
#!/bin/sh
set -e
if [ -f /opt/oriel/lib/ardia/chrome-sandbox ]; then
  chown root:root /opt/oriel/lib/ardia/chrome-sandbox || true
  chmod 4755 /opt/oriel/lib/ardia/chrome-sandbox || true
fi
if command -v apparmor_parser >/dev/null 2>&1 && [ -f /etc/apparmor.d/oriel ]; then
  apparmor_parser -r /etc/apparmor.d/oriel || true
fi
if command -v update-desktop-database >/dev/null 2>&1; then
  update-desktop-database -q /usr/share/applications || true
fi
if command -v gtk-update-icon-cache >/dev/null 2>&1; then
  gtk-update-icon-cache -q -t -f /usr/share/icons/hicolor || true
fi
EOF
  chmod 755 "$STAGE/DEBIAN/postinst"
  DEB_PATH="$OUT/oriel_${VERSION}_${DEB_ARCH}.deb"
  dpkg-deb --root-owner-group --build "$STAGE" "$DEB_PATH"
  echo "Created standalone .deb: $DEB_PATH"
else
  echo "warning: dpkg-deb not installed; skipping .deb" >&2
fi

if command -v appimagetool >/dev/null 2>&1; then
  APPDIR="$OUT/Oriel-$ARCH.AppDir"
  rm -rf "$APPDIR"
  cp -a "$STAGE" "$APPDIR"
  rm -rf "$APPDIR/DEBIAN"
  cp -f "$STAGE/usr/share/applications/dev.praneethreddy.oriel.desktop" "$APPDIR/dev.praneethreddy.oriel.desktop"
  cp -f "$STAGE/usr/share/icons/hicolor/256x256/apps/dev.praneethreddy.oriel.png" "$APPDIR/dev.praneethreddy.oriel.png"
  cat > "$APPDIR/AppRun" <<'EOF'
#!/usr/bin/env sh
HERE="$(dirname "$(readlink -f "$0")")"
exec "$HERE/opt/oriel/lib/ardia/ardia-launch" "$@"
EOF
  chmod 755 "$APPDIR/AppRun"
  appimagetool "$APPDIR" "$OUT/Oriel-$VERSION-linux-$ARCH.AppImage"
  echo "Created standalone AppImage: $OUT/Oriel-$VERSION-linux-$ARCH.AppImage"
else
  echo "warning: appimagetool not installed; skipping .AppImage" >&2
fi
