# Build and package daedalusIDEA for Windows (x64). Run in PowerShell on Windows
# with the Rust MSVC toolchain (Visual Studio Build Tools).
#   dist\daedalusIDEA-<ver>-windows-x64.zip           portable: exe + icon + README
#   dist\daedalusIDEA-<ver>-windows-x64-setup.exe     installer, when Inno Setup (iscc) is installed
# Signing (optional): $env:WINDOWS_SIGN_PFX = path to .pfx, $env:WINDOWS_SIGN_PASSWORD
# Usage: .\scripts\package-windows.ps1 [-NoBuild]
param([switch]$NoBuild)
$ErrorActionPreference = 'Stop'

$Root = Split-Path -Parent $PSScriptRoot
$App = 'daedalusIDEA'
$Cargo = Get-Content (Join-Path $Root 'Cargo.toml') -Raw
if ($Cargo -notmatch '(?ms)^\[workspace\.package\].*?^version\s*=\s*"([^"]+)"') { throw 'version not found in Cargo.toml' }
$Version = $Matches[1]
$Dist = Join-Path $Root 'dist'
New-Item -ItemType Directory -Force -Path $Dist | Out-Null

if (-not $NoBuild) {
    cargo build --profile dist -p daedalus-app --target x86_64-pc-windows-msvc
    if ($LASTEXITCODE -ne 0) { throw 'cargo build failed' }
}
$Exe = Join-Path $Root 'target\x86_64-pc-windows-msvc\dist\daedalus.exe'
if (-not (Test-Path $Exe)) { throw "missing $Exe (build first)" }

function Sign-File($Path) {
    if (-not $env:WINDOWS_SIGN_PFX) { return }
    $signtool = Get-Command signtool.exe -ErrorAction SilentlyContinue
    if (-not $signtool) { Write-Warning 'signtool.exe not found; not signed'; return }
    & $signtool.Source sign /f $env:WINDOWS_SIGN_PFX /p $env:WINDOWS_SIGN_PASSWORD `
        /fd SHA256 /tr http://timestamp.digicert.com /td SHA256 $Path
    if ($LASTEXITCODE -ne 0) { throw "signing $Path failed" }
}
Sign-File $Exe

# ---- portable zip ----------------------------------------------------------------
$Name = "$App-$Version-windows-x64"
$Stage = Join-Path ([System.IO.Path]::GetTempPath()) $Name
Remove-Item -Recurse -Force $Stage -ErrorAction SilentlyContinue
New-Item -ItemType Directory -Path $Stage | Out-Null
Copy-Item $Exe, (Join-Path $Root 'packaging\icons\daedalus.ico'), (Join-Path $Root 'README.md') $Stage
$Zip = Join-Path $Dist "$Name.zip"
Remove-Item $Zip -ErrorAction SilentlyContinue
Compress-Archive -Path (Join-Path $Stage '*') -DestinationPath $Zip
Remove-Item -Recurse -Force $Stage
Write-Host "built $Zip"

# ---- installer (Inno Setup) ------------------------------------------------------
$Iscc = (Get-Command iscc.exe -ErrorAction SilentlyContinue).Source
if (-not $Iscc) {
    $Default = "${env:ProgramFiles(x86)}\Inno Setup 6\ISCC.exe"
    if (Test-Path $Default) { $Iscc = $Default }
}
if ($Iscc) {
    $Iss = Join-Path $Root 'packaging\windows\daedalusIDEA.iss'
    & $Iscc /Q "/DAppVersion=$Version" "/DSourceExe=$Exe" "/DOutDir=$Dist" $Iss
    if ($LASTEXITCODE -ne 0) { throw 'Inno Setup failed' }
    $Setup = Join-Path $Dist "$Name-setup.exe"
    Sign-File $Setup
    Write-Host "built $Setup"
} else {
    Write-Host 'skipped installer (Inno Setup not found: winget install JRSoftware.InnoSetup)'
}
