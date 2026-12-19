@echo off
setlocal
cd /d "%~dp0"
if exist "target\debug\ryan_wrecks.exe" (
 "target\debug\ryan_wrecks.exe"
) else (
 call play.cmd
)
if errorlevel 1 pause
