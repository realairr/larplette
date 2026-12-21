@echo off
rem Run this yourself, as administrator, once per NVIDIA driver install.
rem It only runs "larplette-core.exe nvprofile". Nothing is downloaded.
cd /d "%~dp0"
if not exist larplette-core.exe (
  echo larplette-core.exe not found next to this file. Run build.bat first.
  pause
  exit /b 1
)
larplette-core.exe nvprofile
set CODE=%ERRORLEVEL%
if "%CODE%"=="0" echo Done: the NVIDIA shader heap setting is set.
if "%CODE%"=="2" echo Needs administrator rights: right-click this file and choose Run as administrator.
if "%CODE%"=="3" echo Nothing to set here: no NVIDIA driver was found.
pause
exit /b %CODE%
