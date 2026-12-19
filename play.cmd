@echo off
setlocal
cd /d "%~dp0"
rem Check the current build and load external audio relative to this folder.
call dev.cmd run --locked --offline
if errorlevel 1 pause
