#!/usr/bin/env bash
# Pairs the app with the server running on the runner, so the tab screenshots
# show the app's screens instead of the unpaired Connect form.
#
# Nothing here trusts a fixed attribute order or a fixed number of milliseconds:
# every step waits for the thing it needs, taps by visible label, and the script
# only reports success once the app shows its Files heading.
set -euo pipefail

PKG=com.kokofiles.app.debug
BASE=http://127.0.0.1:8787
OUT="${RUNNER_TEMP:-/tmp}/shots"
UI="$OUT/ui.xml"
mkdir -p "$OUT"

COOKIE=$(curl -s -i -X POST -H 'content-type: application/json' -d '{"password":"benchpass"}' "$BASE/api/auth/login" \
  | awk 'tolower($1)=="set-cookie:"{print $2}' | cut -d';' -f1)
CODE=$(curl -s -b "$COOKIE" -X POST "$BASE/api/pair/qr" | python3 -c "import json,sys;print(json.load(sys.stdin)['code'])")
echo "pairing code $CODE"

dump() {
  adb shell rm -f /sdcard/ui.xml >/dev/null 2>&1 || true
  adb shell uiautomator dump /sdcard/ui.xml >/dev/null 2>&1 || true
  adb shell cat /sdcard/ui.xml 2>/dev/null > "$UI" || true
}

wait_text() {
  local want=$1 tries=${2:-20} i
  for ((i = 0; i < tries; i++)); do
    # a stuck system dialog covers the app; clear it before looking
    if adb shell dumpsys window 2>/dev/null | grep -q "Application Not Responding"; then
      adb shell input keyevent 4 >/dev/null 2>&1 || true
    fi
    dump
    if grep -qF "text=\"$want\"" "$UI"; then return 0; fi
    sleep 2
  done
  return 1
}

centre_of_text() {
  python3 - "$UI" "$1" <<'PY'
import re, sys
xml = open(sys.argv[1]).read()
want = sys.argv[2]
for tag in re.findall(r'<node[^>]*>', xml):
    m = re.search(r'text="([^"]*)"', tag)
    if not m or m.group(1).strip() != want:
        continue
    b = re.search(r'bounds="\[(\d+),(\d+)\]\[(\d+),(\d+)\]"', tag)
    if not b:
        continue
    x1, y1, x2, y2 = map(int, b.groups())
    print((x1 + x2) // 2, (y1 + y2) // 2)
    break
PY
}

type_text() {
  local rest=$1 chunk
  while [ -n "$rest" ]; do
    chunk=${rest:0:6}
    rest=${rest:6}
    adb shell input text "$chunk"
    sleep 0.4
  done
}

# adb input text drops characters on a loaded emulator, and a dropped character
# in the server URL is a pairing that silently fails. Type, read the field back,
# and retype the whole value when it did not land exactly.
fill_field() {
  local label=$1 text=$2 xy attempt=0 i
  wait_text "$label" 20 || { echo "no field labelled $label"; return 1; }
  while [ $attempt -lt 4 ]; do
    xy=$(centre_of_text "$label")
    [ -n "$xy" ] || { echo "no bounds for $label"; return 1; }
    adb shell input tap $xy
    sleep 1
    type_text "$text"
    adb shell input keyevent 4 >/dev/null 2>&1 || true
    sleep 1
    dump
    if grep -qF "text=\"$text\"" "$UI"; then
      echo "$label typed exactly"
      return 0
    fi
    echo "$label did not type cleanly on attempt $((attempt + 1)), clearing and retyping"
    adb shell input tap $xy
    sleep 1
    adb shell input keyevent KEYCODE_MOVE_END >/dev/null 2>&1 || true
    for ((i = 0; i < 40; i++)); do adb shell input keyevent KEYCODE_DEL >/dev/null 2>&1 || true; done
    sleep 1
    attempt=$((attempt + 1))
  done
  echo "$label could not be typed exactly: wanted $text"
  return 1
}

fill_field "Server URL" "http://10.0.2.2:8787"
fill_field "Pairing code" "$CODE"

dump
python3 - "$UI" <<'PY'
import re, sys
xml = open(sys.argv[1]).read()
values = []
for tag in re.findall(r'<node[^>]*>', xml):
    if "EditText" not in tag:
        continue
    m = re.search(r'text="([^"]*)"', tag)
    values.append(m.group(1) if m else "")
print("fields:", values)
if "http://10.0.2.2:8787" not in values:
    print("SERVER URL NOT TYPED")
    sys.exit(1)
PY

xy=$(centre_of_text "Pair this phone")
[ -n "$xy" ] || { echo "no Pair this phone button"; exit 1; }
adb shell input tap $xy

if wait_text "Files" 25; then
  echo "PAIRED, the app is showing Files"
  adb exec-out screencap -p > "$OUT/0-paired.png"
  exit 0
fi
echo "PAIRING FAILED: the app never showed Files"
adb exec-out screencap -p > "$OUT/0-pairing-failed.png"
dump
exit 1
