@echo off
setlocal
cd /d "%~dp0"
if exist "%CD%\.tools\cargo\bin\cargo.exe" (
 set "CARGO_HOME=%CD%\.tools\cargo"
 set "RUSTUP_HOME=%CD%\.tools\rustup"
 set "PATH=%CD%\.tools\cargo\bin;%PATH%"
)
if exist ".tools\sdk" (
 set "PATH=%ProgramFiles(x86)%\Microsoft Visual Studio\Installer;%PATH%"
 call "%ProgramFiles%\Microsoft Visual Studio\18\Community\VC\Auxiliary\Build\vcvars64.bat" >nul
 call set "LIB=%CD%\.tools\sdk\c\um\x64;%CD%\.tools\sdk\c\ucrt\x64;%%LIB%%"
)
set CARGO_BUILD_JOBS=3
if "%~1"=="" (cargo run) else (cargo %*)
exit /b %errorlevel%
