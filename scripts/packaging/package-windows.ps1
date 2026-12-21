param(
    [ValidateSet("x64", "arm64", "x86")]
    [string]$Arch = "x64",
    [string]$Version = "0.3.0",
    [string]$OutDir = "dist\windows",
    [string]$UboDir = "",
    [switch]$AllowLauncherOnly
)

$ErrorActionPreference = "Stop"
$RepoRoot = Resolve-Path (Join-Path $PSScriptRoot "..\..")
$IconPath = Join-Path $RepoRoot "assets\branding\generated\windows\oriel.ico"
$OutPath = Join-Path $RepoRoot $OutDir
New-Item -ItemType Directory -Force -Path $OutPath | Out-Null

if ($Arch -eq "x86") {
    Write-Warning "Oriel Windows x86 (32-bit): the pinned Chromium engine in scripts/windows/engine/prebuilt.json (159.0.8154.112) provides x64 and arm64 artifacts ONLY."
    Write-Warning "See BUILD_MATRIX.md for exact compatibility details."
    if (-not $AllowLauncherOnly) {
        Write-Host "Skipping x86 browser package to avoid producing a broken installer. Re-run with -AllowLauncherOnly to test-compile the Rust crate target only."
        exit 0
    }
    Push-Location $RepoRoot
    try {
        cargo check --locked -p ardia-ui --target i686-pc-windows-msvc
    } finally {
        Pop-Location
    }
    exit 0
}

$Target = if ($Arch -eq "arm64") { "aarch64-pc-windows-msvc" } else { "x86_64-pc-windows-msvc" }
$AllowedInno = if ($Arch -eq "arm64") { "arm64" } else { "x64compatible" }

if (-not (Test-Path $IconPath)) {
    node (Join-Path $RepoRoot "scripts\generate_icons.mjs")
}

Push-Location $RepoRoot
try {
    $env:ARDIA_RELEASE_VERSION = $Version
    cargo build --locked --release -p ardia-app-host --target $Target
} finally {
    Pop-Location
}

$Stage = Join-Path $OutPath "stage-$Arch"
if (Test-Path $Stage) { Remove-Item -Recurse -Force $Stage }
New-Item -ItemType Directory -Force -Path $Stage | Out-Null

$BuiltDll = Join-Path $RepoRoot "target\$Target\release\ardia_app_host.dll"
if (Test-Path $BuiltDll) {
    Copy-Item -Force $BuiltDll (Join-Path $Stage "ArdiaApp.dll")
}
Copy-Item -Force $IconPath (Join-Path $Stage "oriel.ico")

$ResolvedUbo = if ($UboDir -and (Test-Path $UboDir)) {
    $UboDir
} else {
    Join-Path $RepoRoot "packages\ardiacore\vendor\ubo\ext"
}
if (-not (Test-Path $ResolvedUbo)) {
    Write-Host "Fetching built-in uBlock Origin via crates/ardia-app/resources/ubo.sh..."
    $Bash = Get-Command bash -ErrorAction SilentlyContinue
    if ($Bash) {
        $UboVendor = Join-Path $OutPath "ubo"
        $env:UBO_VENDOR_DIR = $UboVendor
        $env:UBO_LOCKED = "1"
        & $Bash.Source (Join-Path $RepoRoot "crates\ardia-app\resources\ubo.sh")
        $ResolvedUbo = Join-Path $UboVendor "ubo\ext"
    }
}
if (Test-Path $ResolvedUbo) {
    $UboDst = Join-Path $Stage "resources\extensions\ublock-origin"
    New-Item -ItemType Directory -Force -Path $UboDst | Out-Null
    Copy-Item -Recurse -Force (Join-Path $ResolvedUbo "*") $UboDst
    Write-Host "Bundled built-in uBlock Origin from $ResolvedUbo"
} else {
    Write-Warning "Built-in uBlock Origin not prepared at $ResolvedUbo. Run 'UBO_VENDOR_DIR=packages/ardiacore/vendor bash crates/ardia-app/resources/ubo.sh' before packaging to bundle uBlock Origin 1.77.4-5."
}

$ZipPath = Join-Path $OutPath "Oriel-$Version-windows-$Arch-portable.zip"
if (Test-Path $ZipPath) { Remove-Item -Force $ZipPath }
Compress-Archive -Path (Join-Path $Stage "*") -DestinationPath $ZipPath
Write-Host "Created portable package: $ZipPath"

$Iscc = Get-Command ISCC.exe -ErrorAction SilentlyContinue
if ($Iscc) {
    $Iss = Join-Path $RepoRoot "scripts\windows\installer\Ardia.iss"
    & $Iscc.Source "/DVersion=$Version" "/DCpu=$Arch" "/DAllowed=$AllowedInno" "/DSource=$Stage" "/DIcon=$IconPath" "/DOut=$OutPath" $Iss
    Write-Host "Created installer in $OutPath"
} else {
    Write-Warning "ISCC.exe (Inno Setup) not found; portable .zip created. Install Inno Setup 6.7+ to produce Oriel-Setup-$Arch.exe."
}
