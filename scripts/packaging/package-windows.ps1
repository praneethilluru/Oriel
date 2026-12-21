param(
    [ValidateSet("x64", "arm64", "x86")]
    [string]$Arch = "x64",
    [string]$Version = "0.3.0",
    [int]$Build = 168,
    [string]$OutDir = "dist\windows",
    [string]$EngineDir = "",
    [string]$UboDir = "",
    [switch]$AllowLauncherOnly
)

$ErrorActionPreference = "Stop"
$RepoRoot = Resolve-Path (Join-Path $PSScriptRoot "..\..")
$IconPath = Join-Path $RepoRoot "assets\branding\generated\windows\oriel.ico"
$OutPath = if ([System.IO.Path]::IsPathRooted($OutDir)) { $OutDir } else { Join-Path $RepoRoot $OutDir }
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

if (-not (Test-Path -LiteralPath $IconPath)) {
    node (Join-Path $RepoRoot "scripts\generate_icons.mjs")
}

$PrebuiltJson = Get-Content -Raw (Join-Path $RepoRoot "scripts\windows\engine\prebuilt.json") | ConvertFrom-Json
$EngineRelease = $PrebuiltJson.release
$EngineMeta = $PrebuiltJson.$Arch
if (-not $EngineMeta) {
    throw "No prebuilt Windows engine entry for arch '$Arch' in scripts/windows/engine/prebuilt.json"
}

$ResolvedEngine = ""
if ($EngineDir -and (Test-Path -LiteralPath (Join-Path $EngineDir "chrome.exe") -PathType Leaf)) {
    $ResolvedEngine = (Resolve-Path -LiteralPath $EngineDir).Path
    Write-Host "Using provided Windows Chromium engine at $ResolvedEngine"
} else {
    $EngineCache = Join-Path $OutPath "engine-$Arch"
    if (-not (Test-Path -LiteralPath (Join-Path $EngineCache "chrome.exe") -PathType Leaf)) {
        $AssetZip = Join-Path $OutPath $EngineMeta.asset
        if (-not (Test-Path -LiteralPath $AssetZip -PathType Leaf)) {
            $EngineUrl = "https://github.com/ardia-browser/ardia/releases/download/$EngineRelease/$($EngineMeta.asset)"
            Write-Host "Downloading prebuilt Chromium engine ($Arch): $EngineUrl"
            & curl.exe -fL --retry 3 --progress-bar -o $AssetZip $EngineUrl
            if ($LASTEXITCODE -ne 0) {
                throw "Failed to download Windows Chromium engine from $EngineUrl"
            }
        }
        $ActualHash = (Get-FileHash -LiteralPath $AssetZip -Algorithm SHA256).Hash.ToLowerInvariant()
        if ($ActualHash -ne $EngineMeta.sha256.ToLowerInvariant()) {
            Remove-Item -Force -ErrorAction SilentlyContinue $AssetZip
            throw "SHA-256 mismatch for $($EngineMeta.asset): got $ActualHash, expected $($EngineMeta.sha256)"
        }
        Write-Host "Verified SHA-256 for $($EngineMeta.asset)"
        $UnpackTmp = Join-Path $OutPath "engine-unpack-$Arch"
        if (Test-Path -LiteralPath $UnpackTmp) { Remove-Item -Recurse -Force $UnpackTmp }
        New-Item -ItemType Directory -Force -Path $UnpackTmp | Out-Null
        & tar.exe -xf $AssetZip -C $UnpackTmp
        if ($LASTEXITCODE -ne 0) {
            throw "Failed to unpack $AssetZip"
        }
        $FoundExe = Get-ChildItem -LiteralPath $UnpackTmp -Recurse -Filter "chrome.exe" -File | Select-Object -First 1
        if (-not $FoundExe) {
            throw "Unpacked engine archive $AssetZip does not contain chrome.exe"
        }
        if (Test-Path -LiteralPath $EngineCache) { Remove-Item -Recurse -Force $EngineCache }
        Move-Item -LiteralPath $FoundExe.Directory.FullName -Destination $EngineCache
        if (Test-Path -LiteralPath $UnpackTmp) { Remove-Item -Recurse -Force $UnpackTmp }
    }
    $ResolvedEngine = (Resolve-Path -LiteralPath $EngineCache).Path
    Write-Host "Using cached Windows Chromium engine at $ResolvedEngine"
}

Push-Location $RepoRoot
try {
    $env:ARDIA_RELEASE_VERSION = $Version
    cargo build --locked --release -p ardia-app-host --target $Target
    if ($LASTEXITCODE -ne 0) {
        throw "cargo build failed for ardia-app-host ($Target)"
    }
} finally {
    Pop-Location
}

$BuiltDll = Join-Path $RepoRoot "target\$Target\release\ardia_app_host.dll"
if (-not (Test-Path -LiteralPath $BuiltDll -PathType Leaf)) {
    throw "Expected DLL not found at $BuiltDll"
}

$ResolvedUbo = if ($UboDir -and (Test-Path -LiteralPath (Join-Path $UboDir "manifest.json") -PathType Leaf)) {
    (Resolve-Path -LiteralPath $UboDir).Path
} else {
    Join-Path $RepoRoot "packages\ardiacore\vendor\ubo\ext"
}
if (-not (Test-Path -LiteralPath (Join-Path $ResolvedUbo "manifest.json") -PathType Leaf)) {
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
if (-not (Test-Path -LiteralPath (Join-Path $ResolvedUbo "manifest.json") -PathType Leaf)) {
    throw "Built-in uBlock Origin directory missing at $ResolvedUbo"
}

$AppOut = Join-Path $OutPath "Oriel-$Arch"
if (Test-Path -LiteralPath $AppOut) { Remove-Item -Recurse -Force $AppOut }

$AssembleScript = Join-Path $RepoRoot "scripts\windows\assemble-gpui.ps1"
$global:LASTEXITCODE = 0
& $AssembleScript `
    -Engine $ResolvedEngine `
    -AppDll $BuiltDll `
    -Out $AppOut `
    -UboDir $ResolvedUbo `
    -LauncherName "Ardia.exe" `
    -Version $Version `
    -Build $Build `
    -AppIcon $IconPath
Copy-Item -Force $IconPath (Join-Path $AppOut "oriel.ico")

$FullZipPath = Join-Path $OutPath "Oriel-$Version-windows-$Arch-full-portable.zip"
if (Test-Path -LiteralPath $FullZipPath) { Remove-Item -Force $FullZipPath }
Write-Host "Creating full standalone portable archive: $FullZipPath"
& tar.exe -a -cf $FullZipPath -C $AppOut .
if ($LASTEXITCODE -ne 0) {
    Compress-Archive -Path (Join-Path $AppOut "*") -DestinationPath $FullZipPath
}
Write-Host "Created full portable package: $FullZipPath"

$IsccCandidates = @(
    (Get-Command ISCC.exe -ErrorAction SilentlyContinue | Select-Object -ExpandProperty Source -ErrorAction SilentlyContinue),
    (Join-Path $env:LOCALAPPDATA "Programs\Inno Setup 6\ISCC.exe"),
    (Join-Path ${env:ProgramFiles(x86)} "Inno Setup 6\ISCC.exe"),
    (Join-Path $env:ProgramFiles "Inno Setup 6\ISCC.exe")
) | Where-Object { $_ -and (Test-Path -LiteralPath $_ -PathType Leaf) }

$Iscc = $IsccCandidates | Select-Object -First 1
if ($Iscc) {
    $Iss = Join-Path $RepoRoot "scripts\windows\installer\Ardia.iss"
    Write-Host "Building installer with Inno Setup: $Iscc"
    & $Iscc "/DVersion=$Version" "/DCpu=$Arch" "/DAllowed=$AllowedInno" "/DSource=$AppOut" "/DIcon=$IconPath" "/DOut=$OutPath" $Iss
    if ($LASTEXITCODE -ne 0) {
        throw "ISCC.exe failed with exit code $LASTEXITCODE"
    }
    Write-Host "Created installer: $(Join-Path $OutPath "Oriel-Setup-$Arch.exe")"
} else {
    Write-Warning "ISCC.exe (Inno Setup) not found; full portable .zip created. Install Inno Setup 6.7+ to produce Oriel-Setup-$Arch.exe."
}
