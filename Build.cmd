@echo off
setlocal
cd /d "%~dp0"
if exist ".cache\cargo\registry\index" set "CARGO_HOME=%cd%\.cache\cargo"
if not exist node_modules\.bin\vite.cmd call npm.cmd ci --no-audit --no-fund || exit /b 1
call npm.cmd run build || exit /b 1
cargo build --locked --release --manifest-path src-tauri\Cargo.toml || exit /b 1
powershell.exe -NoProfile -File scripts\package.ps1 || exit /b 1
echo %CD%\release\Echo-1.0.0-x64-Setup.exe

