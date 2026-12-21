#!/usr/bin/env python3
"""Export Oriel platform icons from assets/branding/oriel-logo.svg.

Requires: Pillow, and one of cairosvg, rsvg-convert, or inkscape.
Fallback zero-dependency generator: node scripts/generate_icons.mjs
"""

import pathlib
import shutil
import subprocess
import sys

ROOT = pathlib.Path(__file__).resolve().parent.parent
BRAND = ROOT / "assets" / "branding"
SVG = BRAND / "oriel-logo.svg"
OUT = BRAND / "generated"

WIN_SIZES = [16, 24, 32, 48, 64, 128, 256]
LINUX_SIZES = [16, 24, 32, 48, 64, 128, 256, 512]
MAC_ICONSET = [
    ("icon_16x16.png", 16),
    ("icon_16x16@2x.png", 32),
    ("icon_32x32.png", 32),
    ("icon_32x32@2x.png", 64),
    ("icon_128x128.png", 128),
    ("icon_128x128@2x.png", 256),
    ("icon_256x256.png", 256),
    ("icon_256x256@2x.png", 512),
    ("icon_512x512.png", 512),
    ("icon_512x512@2x.png", 1024),
]


def render_svg(size: int, dst: pathlib.Path) -> None:
    dst.parent.mkdir(parents=True, exist_ok=True)
    if shutil.which("rsvg-convert"):
        subprocess.run(["rsvg-convert", "-w", str(size), "-h", str(size), str(SVG), "-o", str(dst)], check=True)
        return
    if shutil.which("inkscape"):
        subprocess.run(["inkscape", str(SVG), "--export-type=png", f"--export-filename={dst}", "-w", str(size), "-h", str(size)], check=True)
        return
    try:
        import cairosvg
        cairosvg.svg2png(url=str(SVG), write_to=str(dst), output_width=size, output_height=size)
        return
    except ImportError as exc:
        raise RuntimeError("Install rsvg-convert, inkscape, or cairosvg; or run `node scripts/generate_icons.mjs`.") from exc


def write_ico(out_path: pathlib.Path, pngs: dict[int, pathlib.Path]) -> None:
    from PIL import Image
    frames = [Image.open(pngs[s]).convert("RGBA") for s in WIN_SIZES]
    frames[-1].save(out_path, format="ICO", sizes=[(s, s) for s in WIN_SIZES], append_images=frames[:-1])


def write_desktop_entry(dst: pathlib.Path) -> None:
    dst.parent.mkdir(parents=True, exist_ok=True)
    dst.write_text(
        "[Desktop Entry]\n"
        "Version=1.0\n"
        "Name=Oriel\n"
        "GenericName=Web Browser\n"
        "Comment=Fast, designer-grade Chromium browser by Praneeth Reddy\n"
        "Exec=oriel %U\n"
        "Terminal=false\n"
        "Type=Application\n"
        "Icon=dev.praneethreddy.oriel\n"
        "Categories=Network;WebBrowser;\n"
        "MimeType=text/html;text/xml;application/xhtml+xml;x-scheme-handler/http;x-scheme-handler/https;\n"
        "StartupWMClass=Oriel\n",
        encoding="utf-8",
    )


def main() -> None:
    if not SVG.exists():
        sys.exit(f"Missing master SVG: {SVG}")
    cache = OUT / "png"
    pngs: dict[int, pathlib.Path] = {}
    for size in sorted(set(WIN_SIZES + LINUX_SIZES + [1024])):
        dst = cache / f"oriel-{size}.png"
        render_svg(size, dst)
        pngs[size] = dst

    win_dir = OUT / "windows"
    win_dir.mkdir(parents=True, exist_ok=True)
    write_ico(win_dir / "oriel.ico", pngs)

    linux_hicolor = OUT / "linux" / "hicolor"
    for size in LINUX_SIZES:
        d = linux_hicolor / f"{size}x{size}" / "apps"
        d.mkdir(parents=True, exist_ok=True)
        shutil.copy2(pngs[size], d / "dev.praneethreddy.oriel.png")
    scalable = linux_hicolor / "scalable" / "apps"
    scalable.mkdir(parents=True, exist_ok=True)
    shutil.copy2(SVG, scalable / "dev.praneethreddy.oriel.svg")
    write_desktop_entry(OUT / "linux" / "dev.praneethreddy.oriel.desktop")

    mac_iconset = OUT / "macos" / "Oriel.iconset"
    mac_iconset.mkdir(parents=True, exist_ok=True)
    for name, size in MAC_ICONSET:
        shutil.copy2(pngs[size], mac_iconset / name)
    if shutil.which("iconutil"):
        subprocess.run(["iconutil", "-c", "icns", str(mac_iconset), "-o", str(OUT / "macos" / "Oriel.icns")], check=True)

    print(f"Exported Oriel icons to {OUT}")


if __name__ == "__main__":
    main()
