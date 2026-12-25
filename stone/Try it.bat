@echo off
rem Double-click: tries the launcher and the game that stone\build.ps1 made.
powershell -NoProfile -ExecutionPolicy Bypass -WindowStyle Hidden -File "%~dp0try.ps1"
