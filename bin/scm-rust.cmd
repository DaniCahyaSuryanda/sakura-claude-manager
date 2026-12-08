@echo off
if "%~1"=="stop" (
    powershell.exe -NoProfile -ExecutionPolicy Bypass -File "%~dp0scm-rust.ps1" -Action stop
    exit /b
)
if "%~1"=="status" (
    powershell.exe -NoProfile -ExecutionPolicy Bypass -File "%~dp0scm-rust.ps1" -Action status
    exit /b
)
if "%~1"=="restart" (
    powershell.exe -NoProfile -ExecutionPolicy Bypass -File "%~dp0scm-rust.ps1" -Action restart
    exit /b
)
if "%~1"=="build" (
    powershell.exe -NoProfile -ExecutionPolicy Bypass -File "%~dp0scm-rust.ps1" -Action build
    exit /b
)
if "%~1"=="foreground" (
    powershell.exe -NoProfile -ExecutionPolicy Bypass -File "%~dp0scm-rust.ps1" -Action foreground
    exit /b
)
powershell.exe -NoProfile -ExecutionPolicy Bypass -File "%~dp0scm-rust.ps1" -Action open %*
