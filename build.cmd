@echo off
setlocal
cd /d "%~dp0"
set "snow_rc=rc.exe"
where rc.exe >nul 2>nul
if errorlevel 1 (
    for /d %%K in ("%ProgramFiles(x86)%\Windows Kits\10\bin\10.*") do (
        if exist "%%~fK\x64\rc.exe" set "snow_rc=%%~fK\x64\rc.exe"
    )
)
"%snow_rc%" /nologo /fo snow.res app.rc
if errorlevel 1 exit /b 1
rustc --edition 2021 -C opt-level=3 -C lto=fat -C panic=abort -C codegen-units=1 -C strip=symbols -C target-feature=+crt-static -C link-arg=snow.res -C link-args="/MANIFEST:EMBED /MANIFESTINPUT:app.manifest" main.rs -o Claude-Snow.exe
exit /b %errorlevel%
