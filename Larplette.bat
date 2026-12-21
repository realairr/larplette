@echo off
cd /d "%~dp0"
if not exist "larplette.exe" (
  if exist "target\release\larplette.exe" (
    copy /Y target\release\larplette.exe larplette.exe >nul
  ) else (
    echo larplette.exe not found. Run build.bat first.
    pause
    exit /b 1
  )
)
start "" "%~dp0larplette.exe"
