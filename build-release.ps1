# build-release.ps1
# Build the release executable and place pdfium.dll next to it.
# Usage: powershell -ExecutionPolicy Bypass -File .\build-release.ps1

$ErrorActionPreference = "Stop"

Write-Host "========================================" -ForegroundColor Cyan
Write-Host "   PDF Reader - Release Build" -ForegroundColor Cyan
Write-Host "========================================" -ForegroundColor Cyan
Write-Host ""

$distRoot = "dist"
$distDir = Join-Path $distRoot "pdf-reader"

if (-not (Test-Path $distRoot)) {
    New-Item -ItemType Directory -Path $distRoot | Out-Null
}

# Clean only the app output folder. Keep other files under dist, such as skill packages.
if (Test-Path $distDir) {
    Write-Host "Cleaning old app output folder..." -ForegroundColor Yellow
    Remove-Item $distDir -Recurse -Force
}
New-Item -ItemType Directory -Path $distDir | Out-Null

Write-Host "[1/3] Building release binary..." -ForegroundColor Cyan
cargo build --release -p pdf_gui

if ($LASTEXITCODE -ne 0) {
    Write-Host "Build failed. Check the Rust compiler output above." -ForegroundColor Red
    exit 1
}

Write-Host "[2/3] Copying executable..." -ForegroundColor Cyan
Copy-Item "target\release\pdf_gui.exe" -Destination $distDir -Force

Write-Host "[3/3] Ensuring pdfium.dll is present..." -ForegroundColor Cyan
& "$PSScriptRoot\download-pdfium.ps1" -OutDir $distDir -Force

if ($LASTEXITCODE -ne 0) {
    Write-Host "Failed to prepare pdfium.dll." -ForegroundColor Red
    exit 1
}

Write-Host ""
Write-Host "========================================" -ForegroundColor Green
Write-Host "   Build complete" -ForegroundColor Green
Write-Host "========================================" -ForegroundColor Green
Write-Host ""
Write-Host "Output: $(Resolve-Path $distDir)" -ForegroundColor Yellow
Write-Host ""
Write-Host "Files:" -ForegroundColor Yellow
Get-ChildItem $distDir | ForEach-Object { Write-Host "  - $($_.Name)" }

Write-Host ""
Write-Host "Run:" -ForegroundColor Cyan
Write-Host "  cd dist\pdf-reader" -ForegroundColor White
Write-Host "  .\pdf_gui.exe" -ForegroundColor White
