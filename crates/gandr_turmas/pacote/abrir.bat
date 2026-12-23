@echo off
chcp 65001 >nul
title Turmas do Gandr
cd /d "%~dp0"
gandr.exe turmas iniciar
echo.
pause
