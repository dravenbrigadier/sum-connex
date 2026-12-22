@echo off
setlocal
cd /d "%~dp0"
for /f "tokens=2 delims== " %%v in ('findstr /b "version" Cargo.toml') do if not defined VER set VER=%%~v
set NSIS=%ProgramFiles(x86)%\NSIS\makensis.exe
if not exist "%NSIS%" echo Manca NSIS: winget install NSIS.NSIS & goto fine
cargo build --release
if errorlevel 1 goto fine
"%NSIS%" /DVERSIONE=%VER% "/DDA=%~dp0target\release" installer\SumConnex.nsi
:fine
pause
