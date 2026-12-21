@echo off
cd /d "%~dp0"
cargo build --release -p larp --offline
if errorlevel 1 (
  echo Build failed: larplette-core.exe
  pause
  exit /b 1
)
copy /Y target\release\larplette-core.exe larplette-core.exe >nul
if exist shader-replace rmdir /S /Q shader-replace
xcopy /E /I /Y /Q target\release\shader-replace shader-replace >nul
cargo build --release -p larplette --offline
if errorlevel 1 (
  echo Build failed: larplette.exe
  pause
  exit /b 1
)
copy /Y target\release\larplette.exe larplette.exe >nul
echo Build OK: larplette-core.exe, larplette.exe
pause
