<p align="center">
  <img src="assets/branding/oriel-logo.svg" width="108" height="108" alt="Oriel logo">
</p>

<h1 align="center">Oriel</h1>

<p align="center">
  <strong>A fast, designer-grade, open-source Chromium browser.</strong><br>
  Native Rust &amp; GPUI frontend · Built-in uBlock Origin · Zero bloat · Authored by <strong>Praneeth Reddy</strong>
</p>

<p align="center">
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-GPLv3-blue.svg" alt="License: GPLv3"></a>
  <img src="https://img.shields.io/badge/Rust-1.100.0-0E1116.svg" alt="Rust 1.100.0">
  <img src="https://img.shields.io/badge/UI-GPUI-3B82F6.svg" alt="UI: GPUI">
  <img src="https://img.shields.io/badge/Engine-Chromium%20159-1D4ED8.svg" alt="Engine: Chromium 159">
  <img src="https://img.shields.io/badge/Adblock-uBlock%20Origin%201.77.4-991B1B.svg" alt="uBlock Origin 1.77.4">
</p>

<p align="center">
  <a href="#features">Features</a> ·
  <a href="#platforms">Platforms</a> ·
  <a href="#build-it-yourself">Build</a> ·
  <a href="BUILD_MATRIX.md">Build Matrix</a> ·
  <a href="CODE_OF_CONDUCT.md">Code of Conduct</a> ·
  <a href="#license--attribution">License</a>
</p>

---

## Why Oriel?

Oriel combines a **native Rust + GPUI** interface with a hardened **Chromium `159`** engine and **built-in uBlock Origin `1.77.4` (MV2 `webRequestBlocking`)** — without Electron, without WebView wrappers, without background polling loops, and without built-in AI daemons.

- **Fast cold launch & low idle CPU** — aggressive background tab freezing/sleeping and compiled-out Google pings.
- **Built-in uBlock Origin** — full MV2 content blocking bundled automatically across Windows, Linux, and macOS packages.
- **Designer-grade visual craft** — precision optical-aperture identity, hairline borders, tabular numerals, and curated OKLab procedural-grain gradient presets.

---

## Features

### Core Browser
- Arc-style collapsible vertical sidebar with integrated address bar, pinned tiles, folders, and spaces
- 3-pane Split View (side-by-side & stacked) with translucent dividers
- Auto Picture-in-Picture on tab switch
- Swipeable profiles with OKLab procedural-grain gradient themes
- Full Chrome Web Store extension support (`Add to Oriel`)
- Quick Oriel mini launcher, Peek link previews, drag-to-group tabs, tab tidy/sweep, clean links
- Multi-browser importer, end-to-end encrypted folder sync, and the `oriel` CLI

### Designer Theme Presets (`crates/ardia-theme/src/oriel_presets.rs`)
- *Obsidian Glass* · *Alabaster Light* · *Nordic Mist* · *Midnight Slate* · *Warm Paper*
- Custom **About Oriel** modal and instant zero-network minimalist New Tab Page (`crates/ardia-ui/src/oriel_ui.rs`)

### Zero-Bloat Power Utilities (`crates/ardia-ui/src/oriel_features/`)
Every utility is **event-driven, lazy-loaded, or pure Rust/GPUI** with zero background timers:

| Utility | Module | Purpose |
| --- | --- | --- |
| **Sidebar Performance Pill** | `perf_pill.rs` | Live sleeping-tab count & estimated RAM saved, wired into the sidebar footer |
| **Command Bar Power Utilities** | `command_utils.rs` | Unit conversions, `b64`/`b64d`, `url`/`urld`, `#hex`/`rgb(...)` → OKLab preview, `uuid` v4, `@tabs`/`@history`/`@spaces`/`@commands` filters |
| **Instant Link X-Ray** | `link_xray.rs` | Unwraps redirects (`google.com/url`, `l.facebook.com/l.php`, SafeLinks), strips tracking params, flags `http://` & punycode hosts (`xn--`) |
| **Tab Time-Capsule** | `time_capsule.rs` | 0 MB / 0% CPU offline tab hibernation queue (`Manual`, `NextSession`, `Tomorrow`, `Weekend`) |
| **Bloat Budget Guard** | `bloat_guard.rs` | Event-driven `A+`–`F` page efficiency grade with live uBlock Origin block count |
| **Clipboard Magic Paste** | `smart_paste.rs` | User-triggered classifier for URL batches, JSON pretty-print, local JWT payload decode, Base64, and Unix timestamps |
| **Deterministic Domain Rules** | `domain_rules.rs` | `O(log n)` per-domain rules for Focus Mode, Clean Links, autoplay blocking, split-view pairs, and preferred spaces |
| **Workspace Session Snapshots** | `snapshots.rs` | Atomic JSON save/restore for pinned tiles, open tabs, split layout, and theme preset |
| **Focus / Reading Shield Mode** | `focus_mode.rs` | `Alt+Shift+F` / `⌥⇧F` distraction-free viewport with edge-hover sidebar peek |
| **Quick Scratchpad Drawer** | `scratchpad.rs` | Lazy-loaded per-profile offline Markdown note drawer |
| **Cross-Platform Encrypted Sync** | `crates/ardia-sync/src/custom_folder.rs` | Supports iCloud Drive (macOS) plus any local/cloud folder (OneDrive, Google Drive, Dropbox, Syncthing, Nextcloud) |

---

## Platforms

See [BUILD_MATRIX.md](BUILD_MATRIX.md) for full architecture details, engine constraints, and prerequisites.

| Platform | Architecture | Packaging Formats | Status |
| --- | --- | --- | --- |
| Windows | `x64`, `arm64` | `.exe` installer (Inno Setup), portable `.zip` | Supported |
| Windows | `x86` (32-bit) | Launcher target scaffold only | Engine is x64/arm64 only |
| Linux | `x86_64`, `arm64` | `.AppImage`, `.deb`, `.tar.gz`, `.tar.xz`, `.rpm` | Supported |
| macOS | `arm64` (Apple Silicon), `x64` (Intel) | `.app`, `.dmg` | Supported |

---

## Build It Yourself

### Prerequisites
- Rust `1.100.0` via `rustup` (pinned in [rust-toolchain.toml](rust-toolchain.toml)) with `rustfmt` and `clippy`
- Node `24+` and `pnpm` `12+`
- Platform build tools:
  - **Windows:** Visual Studio 2022 Build Tools (Desktop development with C++), Inno Setup `6.7+`, Python `3.12+`
  - **Linux:** X11/Wayland/fontconfig/freetype/ALSA/OpenSSL dev packages, `dpkg-deb`, optional `appimagetool`
  - **macOS:** Xcode `26+`

### 1. Generate Brand Icons (Zero Extra Dependencies)

```sh
node scripts/generate_icons.mjs
```

### 2. Run Oriel Unit Tests

```sh
cargo test -p ardia-theme --lib oriel_presets
cargo test -p ardia-sync --lib custom_folder
cargo test -p ardia-ui --lib -- oriel_ sidebar::footer::tests
```

### 3. Package Per Platform

**Windows x64**
```powershell
pwsh scripts/packaging/package-windows.ps1 -Arch x64 -Version 0.3.0
```

**Linux (`x86_64` / `arm64`)**
```sh
scripts/packaging/package-linux.sh --arch x86_64 --version 0.3.0
```

**macOS (`arm64` / `x64`)**
```sh
scripts/packaging/package-macos.sh --arch arm64 --version 0.3.0
```

Every packaging script and [.github/workflows/release-oriel.yml](.github/workflows/release-oriel.yml) bundles pinned **uBlock Origin `1.77.4-5`** (SHA-256 verified) via [crates/ardia-app/resources/ubo.sh](crates/ardia-app/resources/ubo.sh).

---

## Contributing & Community

Please read our [Code of Conduct](CODE_OF_CONDUCT.md) and [CONTRIBUTING.md](CONTRIBUTING.md) before opening issues or pull requests.

## Brand Assets

Original vector masters live in `assets/branding/`:
- `oriel-logo.svg` — primary machined optical-aperture mark
- `oriel-logo-mono-light.svg` / `oriel-logo-mono-dark.svg` — monochrome UI marks
- `oriel-wordmark.svg` — horizontal wordmark lockup

---

## License & Attribution

**Oriel** is authored and maintained by **Praneeth Reddy**.

- **Distributed browser bundle:** [GNU General Public License v3.0 (GPL-3.0)](LICENSE) — required because the Chromium engine integrates Helium's GPL-3.0 patch series.
- **Oriel and Ardia first-party source files:** [Apache License 2.0](LICENSE.Apache-2.0).
- **Upstream base & third-party notices:** Oriel is a fork of `ardia-browser/ardia` (Copyright 2026 Mantra Patel). See [NOTICE](NOTICE) for full attributions including Chromium (BSD-3-Clause), Helium (GPL-3.0), ungoogled-chromium (BSD-3-Clause), uBlock Origin (GPL-3.0), and all other third-party components.
