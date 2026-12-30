# usage: tests/photos.sh <port> <lat> <lng> <utc offset>
cd "$(dirname "$0")/.."; source tools/env.sh; rm -rf test-out/ph; /c/Users/Admin/AppData/Local/Python/pythoncore-3.14-64/python.exe -I tests/photos.py test-out/ph $2 $3 $4; A="$ADB -s emulator-$1"; $A shell mkdir -p /sdcard/DCIM/Camera /sdcard/Pictures/Screenshots
$A push test-out/ph/IMG_place.jpg /sdcard/DCIM/Camera/ >/dev/null; $A push test-out/ph/IMG_time.jpg /sdcard/DCIM/Camera/ >/dev/null; $A push test-out/ph/Screenshot_1.jpg /sdcard/Pictures/Screenshots/ >/dev/null
$A shell content call --uri content://media --method scan_volume --arg external_primary >/dev/null; $A shell content query --uri content://media/external/images/media --projection _display_name:datetaken
