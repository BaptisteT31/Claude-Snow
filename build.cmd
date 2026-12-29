@echo off
cd /d "%~dp0"
rustc --edition 2021 -C opt-level=3 -C lto=fat -C panic=abort -C codegen-units=1 -C strip=symbols -C target-feature=+crt-static -C link-args="/MANIFEST:EMBED /MANIFESTINPUT:app.manifest" main.rs -o Neige.exe
