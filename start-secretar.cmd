@echo off
setlocal
cd /d "%~dp0"
set "RUST_LOG=secretar_bot=info,secretar_core=info"

if exist "%~dp0target\release\secretar-bot.exe" (
    set "BOT_EXE=%~dp0target\release\secretar-bot.exe"
) else if exist "%~dp0target\debug\secretar-bot.exe" (
    set "BOT_EXE=%~dp0target\debug\secretar-bot.exe"
) else (
    echo [Secretar] Binary not found. Build it first with: cargo build -p secretar-bot
    pause
    exit /b 1
)

echo [Secretar] Starting %BOT_EXE% with secretar.toml ...
"%BOT_EXE%" "%~dp0secretar.toml"
set "EXIT_CODE=%ERRORLEVEL%"
if not "%EXIT_CODE%"=="0" (
    echo.
    echo [Secretar] Exited with code %EXIT_CODE%.
    pause
)
exit /b %EXIT_CODE%
