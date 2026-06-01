@echo off
setlocal enabledelayedexpansion

echo ============================================
echo   Building Release Executable (pdf-reader)
echo ============================================
echo.

:: Clean previous app output only. Keep other files under dist, such as skill packages.
if not exist dist mkdir dist
if exist dist\pdf-reader rmdir /s /q dist\pdf-reader
mkdir dist\pdf-reader

echo [1/3] Building release binary...
cargo build --release -p pdf_gui

if errorlevel 1 (
    echo.
    echo [ERROR] Build failed! Please check the errors above.
    pause
    exit /b 1
)

echo.
echo [2/3] Copying executable...
copy /Y target\release\pdf_gui.exe dist\pdf-reader\ >nul

:: Copy pdfium.dll if it exists in the project root
if exist pdfium.dll (
    echo [3/3] Copying pdfium.dll...
    copy /Y pdfium.dll dist\pdf-reader\ >nul
    echo       - pdfium.dll copied successfully
) else (
    echo [3/3] WARNING: pdfium.dll not found in project root!
    echo       You must manually download pdfium.dll and place it in the dist folder.
    echo       Download: https://github.com/bblanchon/pdfium-binaries/releases
)

echo.
echo ============================================
echo   Build completed successfully!
echo ============================================
echo.
echo Output location: %cd%\dist\pdf-reader\
echo.
echo Files in dist:
dir /b dist\pdf-reader
echo.
echo To run the program:
echo   cd dist\pdf-reader
echo   pdf_gui.exe
echo.
pause
