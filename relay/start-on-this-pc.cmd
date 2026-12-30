@echo off
rem Runs the relay on this PC, for phones on the same Wi-Fi. Keep this window open.
cd /d "%~dp0"
set WRANGLER_SEND_METRICS=false
if not exist node_modules call npm ci
call npx wrangler d1 migrations apply our-days --local
echo.
echo Type this address in the app, with your PC's own number (look for IPv4 below):  http://IPv4-number:8787
ipconfig | findstr /c:"IPv4"
call npx wrangler dev --local --ip 0.0.0.0 --port 8787
