@echo off
rem  vn-launcher - build and open the window, in a double-click.
rem
rem  Builds the release binary and starts it: the same two commands as
rem      cargo build --release -p vn-launcher
rem      .\target\release\vn-launcher.exe
rem
rem  There is nothing to install. The catalog and the release cache are created on
rem  first launch, and closing the window quits.

setlocal EnableExtensions
chcp 65001 >nul
title vn-launcher
cd /d "%~dp0.."

where cargo >nul 2>&1
if errorlevel 1 (
  echo.
  echo   Cargo was not found on PATH.
  echo   Install Rust 1.95 or newer: https://rustup.rs/
  echo.
  pause
  exit /b 1
)

echo.
echo   Building vn-launcher for release...
echo.

cargo build --release -p vn-launcher
if errorlevel 1 (
  echo.
  echo   The build failed. The error is above.
  echo.
  pause
  exit /b 1
)

echo.
echo   Opening the window. Close it to quit.
echo.

start "" "%~dp0..\target\release\vn-launcher.exe" %*
exit /b 0
