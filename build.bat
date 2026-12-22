@echo off
cd /d "%~dp0"
echo Compilazione di Sum Connex in corso...
cargo build --release
if errorlevel 1 goto fine
copy /Y target\release\SumConnex.exe SumConnex.exe >nul
echo Fatto: SumConnex.exe
:fine
pause
