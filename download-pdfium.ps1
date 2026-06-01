# download-pdfium.ps1
# Download pdfium.dll from bblanchon/pdfium-binaries.
# Usage: powershell -ExecutionPolicy Bypass -File .\download-pdfium.ps1 -OutDir dist\pdf-reader

param(
    [string]$Platform = "win-x64",
    [string]$OutDir = "dist\pdf-reader",
    [switch]$Force
)

$ErrorActionPreference = "Stop"

Write-Host "Preparing pdfium.dll ($Platform)..." -ForegroundColor Cyan

if (-not (Test-Path $OutDir)) {
    New-Item -ItemType Directory -Path $OutDir -Force | Out-Null
}

$targetDll = Join-Path $OutDir "pdfium.dll"

if ((Test-Path $targetDll) -and -not $Force) {
    Write-Host "pdfium.dll already exists at $targetDll; skipping download." -ForegroundColor Yellow
    exit 0
}

$tempDir = $null

try {
    $rootDll = Join-Path $PSScriptRoot "pdfium.dll"
    if (Test-Path $rootDll) {
        Copy-Item -LiteralPath $rootDll -Destination $targetDll -Force
        Write-Host "Copied existing project pdfium.dll to $targetDll" -ForegroundColor Green
        exit 0
    }

    $repo = "bblanchon/pdfium-binaries"
    Write-Host "Querying latest release from $repo..."
    $latest = Invoke-RestMethod -Uri "https://api.github.com/repos/$repo/releases/latest" -UseBasicParsing

    $assetName = "pdfium-$Platform.tgz"
    $asset = $latest.assets | Where-Object { $_.name -eq $assetName } | Select-Object -First 1

    if (-not $asset) {
        throw "Asset not found: $assetName"
    }

    $tempDir = Join-Path $env:TEMP "pdfium-download-$([guid]::NewGuid().ToString('N'))"
    New-Item -ItemType Directory -Path $tempDir -Force | Out-Null

    $tgzPath = Join-Path $tempDir "pdfium.tgz"
    Write-Host "Downloading $assetName..."
    Invoke-WebRequest -Uri $asset.browser_download_url -OutFile $tgzPath -UseBasicParsing

    Write-Host "Extracting..."
    tar -xzf $tgzPath -C $tempDir

    $dllFile = Get-ChildItem -Path $tempDir -Recurse -Filter "pdfium.dll" | Select-Object -First 1
    if (-not $dllFile) {
        throw "pdfium.dll was not found in the extracted archive."
    }

    Copy-Item -LiteralPath $dllFile.FullName -Destination $targetDll -Force
    Write-Host "pdfium.dll ready: $targetDll" -ForegroundColor Green
} catch {
    Write-Host "pdfium.dll setup failed: $($_.Exception.Message)" -ForegroundColor Red
    exit 1
} finally {
    if ($tempDir -and (Test-Path $tempDir)) {
        Remove-Item -LiteralPath $tempDir -Recurse -Force -ErrorAction SilentlyContinue
    }
}
