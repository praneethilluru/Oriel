# Oriel Build & Packaging Matrix

Authored and maintained by **Praneeth Reddy**.

## Platform & Engine Support

| Platform | Rust Target | Chromium Engine (`OrielCore` / `ArdiaCore` ABI) | Packaging Formats | Status |
| --- | --- | --- | --- | --- |
| Windows x64 | `x86_64-pc-windows-msvc` | Supported (`win-x64`, Chromium `159.0.8154.112`) | Portable `.zip`, Installer (Inno Setup / NSIS) | **Supported** |
| Windows Arm64 | `aarch64-pc-windows-msvc` | Supported (`win-arm64`, Chromium `159.0.8154.112`) | Portable `.zip`, Installer (Inno Setup / NSIS) | **Supported** |
| Windows x86 (32-bit) | `i686-pc-windows-msvc` | **NOT supported** in pinned engine | Launcher scaffold only | **Blocked by engine** |
| Linux x86_64 | `x86_64-unknown-linux-gnu` | Supported (`linux-x64`) | `.AppImage`, `.deb`, `.tar.gz`, `.tar.xz`, `.rpm` | **Supported** |
| Linux arm64 | `aarch64-unknown-linux-gnu` | Supported (`linux-arm64`) | `.AppImage`, `.deb`, `.tar.gz`, `.tar.xz`, `.rpm` | **Supported** |
| macOS Apple Silicon | `aarch64-apple-darwin` | Supported (`mac-arm64`) | `.app`, `.dmg` | **Supported** |
| macOS Intel | `x86_64-apple-darwin` | Supported (`mac-x64`) | `.app`, `.dmg` | **Supported** |

## Windows x86 (32-bit) Engine Constraint

Inspected repository engine manifests:

- `scripts/windows/engine/prebuilt.json` pins Chromium **`159.0.8154.112`** (`windows-engine-1e909e56fd98`) with prebuilt assets exclusively for **`x64`** (`ardia-chromium-win-x64.zip`) and **`arm64`** (`ardia-chromium-win-arm64.zip`).
- `engine/patches/build/target_config.py` and `AGENTS.md` define desktop engine targets exclusively as `mac-arm64`, `mac-x64`, `linux-x64`, `linux-arm64`, `win-x64`, and `win-arm64`.
- `scripts/windows/engine/inputs/EngineApi.h` declares 64-bit pointer ABI static assertions for the v2 engine table (`sizeof(ArdiaEngineApi) == 104`).

Because modern pinned Chromium (`159.x`) in this repository has no 32-bit `win-x86` engine artifact or build target, **Oriel does not fake or silently substitute an incompatible binary for x86**. The `i686-pc-windows-msvc` Rust launcher target branch is scaffolded in `scripts/packaging/package-windows.ps1 -Arch x86` and `.github/workflows/release-oriel.yml` so the limitation is explicit and documented. For 32-bit Windows machines, users should be directed to a 64-bit Windows build on x64 hardware.

## Built-in uBlock Origin

Every desktop packaging script (`package-windows.ps1`, `package-linux.sh`, `package-macos.sh`) and `.github/workflows/release-oriel.yml` bundles the pinned **uBlock Origin `1.77.4-5`** (MV2, `webRequestBlocking`, SHA-256 verified) using `crates/ardia-app/resources/ubo.sh` / `./.github/actions/ubo`.

## Exact Build & Packaging Commands

### 1. Export Brand Icons (Any OS, zero extra dependencies)

```sh
node scripts/generate_icons.mjs
```

Optional SVG-direct export (requires `rsvg-convert`/`inkscape`/`cairosvg` + `Pillow`):

```sh
python3 scripts/generate_icons.py
```

### 2. Windows x64

```powershell
rustup target add x86_64-pc-windows-msvc
cargo build --locked --release -p ardia-app-host --target x86_64-pc-windows-msvc
pwsh scripts/packaging/package-windows.ps1 -Arch x64 -Version 0.3.0
```

Outputs:
- `dist/windows/Oriel-0.3.0-windows-x64-portable.zip`
- `dist/windows/Oriel-Setup-x64.exe` (when Inno Setup `ISCC.exe` is installed)

### 3. Windows x86 (32-bit launcher check / documented fallback)

```powershell
rustup target add i686-pc-windows-msvc
pwsh scripts/packaging/package-windows.ps1 -Arch x86 -Version 0.3.0
```

Explicitly reports the missing 32-bit Chromium engine artifact and skips fake installer generation unless `-AllowLauncherOnly` is passed.

### 4. Linux (`x86_64` & `arm64`)

```sh
scripts/packaging/package-linux.sh --arch x86_64 --version 0.3.0
scripts/packaging/package-linux.sh --arch arm64 --version 0.3.0
```

Outputs:
- `dist/linux/Oriel-0.3.0-linux-<arch>.tar.gz`
- `dist/linux/oriel_0.3.0_<deb_arch>.deb` (when `dpkg-deb` is available)
- `dist/linux/Oriel-0.3.0-linux-<arch>.AppImage` (when `appimagetool` is available)

### 5. macOS (`arm64` & `x64`)

```sh
scripts/packaging/package-macos.sh --arch arm64 --version 0.3.0
scripts/packaging/package-macos.sh --arch x64 --version 0.3.0
```

Outputs:
- `dist/macos/Oriel.app`
- `dist/macos/Oriel-0.3.0-macos-<arch>.dmg` (when `hdiutil` is available on macOS)

## Prerequisites

- **Rust:** pinned toolchain from `rust-toolchain.toml` (`1.100.0` via `rustup`) with `rustfmt` and `clippy`.
- **Node:** Node 24+ and `pnpm` 12+.
- **Windows:** Visual Studio Build Tools (MSVC + Windows SDK), LLVM/LLD, PowerShell 7+, Inno Setup 6.7+ (or NSIS for alternate installer), optional Authenticode signing cert.
- **Linux:** `libxcb1-dev`, `libx11-dev`, `libxkbcommon-dev`, `libwayland-dev`, `libfontconfig-dev`, `libfreetype-dev`, `libasound2-dev`, `libssl-dev`, `pkg-config`, `dpkg-deb`, optional `appimagetool`.
- **macOS:** Xcode 26+, Command Line Tools, Apple Developer ID cert + `notarytool` for public notarized DMGs.
- **Engine Binaries:** Fetch matching prebuilt `win-x64`/`win-arm64`/`linux-x64`/`linux-arm64`/`mac-arm64`/`mac-x64` engine packages via the repo's fetch scripts (note: ABI entry symbols remain `ArdiaAppStart` / `ArdiaApp.dll` / `libardia_app.so` for prebuilt compatibility).
