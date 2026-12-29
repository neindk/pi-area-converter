# Build a release Windows executable and zip it for distribution.
#
# Usage (from the repository root, in PowerShell):
#   powershell -ExecutionPolicy Bypass -File scripts\build-windows.ps1
$ErrorActionPreference = "Stop"
Set-Location (Join-Path $PSScriptRoot "..")

$AppName = "PI Area Converter"
$Version = (Select-String -Path "Cargo.toml" -Pattern '^version = "(.+)"').Matches[0].Groups[1].Value
$Arch = if ($env:PROCESSOR_ARCHITECTURE -eq "ARM64") { "arm64" } else { "x64" }

cargo build --release
if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }

$dist = "dist"
$stage = Join-Path $dist $AppName
New-Item -ItemType Directory -Force -Path $stage | Out-Null

$exe = Join-Path $stage "$AppName.exe"
Copy-Item "target\release\pi-area-converter.exe" $exe -Force

$zip = Join-Path $dist "PI-Area-Converter-$Version-Windows-$Arch.zip"
if (Test-Path $zip) { Remove-Item $zip -Force }
Compress-Archive -Path $exe -DestinationPath $zip

Write-Host "Created $exe"
Write-Host "Created $zip"
