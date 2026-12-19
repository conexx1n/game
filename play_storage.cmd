@echo off
setlocal
cd /d "%~dp0"
if exist "target\debug\ryan_storage.exe" (
 "target\debug\ryan_storage.exe"
) else (
 call dev.cmd run
)
if errorlevel 1 pause
