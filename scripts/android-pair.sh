#!/usr/bin/env bash
# Pairs the app with the server running on the runner, using the pairing code the
# server issues, so the tab screenshots show real screens instead of the unpaired
# Connect form. Prints the pairing code it used and the screen it ended on.
#
# Called from android-emulator-evidence.sh, which has already started the server.
set -euo pipefail

PKG=com.kokofiles.app.debug
BASE=http://127.0.0.1:8787
OUT="${RUNNER_TEMP:-/tmp}/shots"
mkdir -p "$OUT"

# a session, then a pairing code, straight from the API
COOKIE=$(curl -s -i -X POST -H 'content-type: application/json' -d '{"password":"benchpass"}' "$BASE/api/auth/login" \
  | awk 'tolower($1)=="set-cookie:"{print $2}' | cut -d';' -f1)
CODE=$(curl -s -b "$COOKIE" -X POST "$BASE/api/pair/qr" | python3 -c "import json,sys;print(json.load(sys.stdin)['code'])")
echo "pairing code $CODE"

dump() {
  adb shell uiautomator dump /sdcard/ui.xml >/dev/null 2>&1 || true
  adb shell cat /sdcard/ui.xml 2>/dev/null > "$OUT/ui.xml" || true
}

# tap the nth EditText, then type into it
type_into() {
  local index=$1 text=$2
  dump
  local xy
  xy=$(python3 - "$OUT/ui.xml" "$index" <<'PY'
import re, sys
xml = open(sys.argv[1]).read()
idx = int(sys.argv[2])
fields = [m for m in re.finditer(r'<node[^>]*class="[^"]*EditText[^"]*"[^>]*bounds="\[(\d+),(\d+)\]\[(\d+),(\d+)\]"', xml)]
if idx >= len(fields):
    print("")
else:
    x1, y1, x2, y2 = map(int, fields[idx].groups())
    print(f"{(x1 + x2) // 2} {(y1 + y2) // 2}")
PY
)
  if [ -z "$xy" ]; then echo "no EditText #$index on screen"; return 1; fi
  adb shell input tap $xy
  sleep 1
  # input text drops characters on a loaded emulator, and a truncated port
  # ("...:8" instead of "...:8787") reads like a network failure. Type in small
  # chunks and let the field settle between them.
  local rest="$text" chunk
  while [ -n "$rest" ]; do
    chunk=${rest:0:6}
    rest=${rest:6}
    adb shell input text "$chunk"
    sleep 0.4
  done
  sleep 1
}

tap_text() {
  dump
  local xy
  xy=$(python3 - "$OUT/ui.xml" "$1" <<'PY'
import re, sys
xml = open(sys.argv[1]).read()
label = sys.argv[2]
for m in re.finditer(r'<node[^>]*text="([^"]*)"[^>]*bounds="\[(\d+),(\d+)\]\[(\d+),(\d+)\]"', xml):
    if label.lower() in m.group(1).lower():
        x1, y1, x2, y2 = map(int, m.groups()[1:])
        print(f"{(x1 + x2) // 2} {(y1 + y2) // 2}")
        break
PY
)
  if [ -z "$xy" ]; then echo "no node with text $1"; return 1; fi
  adb shell input tap $xy
}

type_into 0 "http://10.0.2.2:8787"
type_into 1 "$CODE"

# read the fields back: a truncated server URL fails later with a message that
# looks like the server is down
dump
python3 - "$OUT/ui.xml" <<'PY'
import re, sys
xml = open(sys.argv[1]).read()
fields = [t for t in re.findall(r'<node[^>]*>', xml) if "EditText" in t]
def attr(tag, name):
    m = re.search(name + r'="([^"]*)"', tag)
    return m.group(1) if m else ""
got = attr(fields[0], "text") if fields else ""
print("server url typed:", got)
if got != "http://10.0.2.2:8787":
    print("SERVER URL TRUNCATED")
    sys.exit(1)
PY
adb shell input keyevent 4   # hide the keyboard
sleep 1
tap_text "Pair this phone"
sleep 6
adb exec-out screencap -p > "$OUT/0-paired.png"

dump
if grep -q "Connect server" "$OUT/ui.xml"; then
  echo "PAIRING FAILED: still on the connect screen"
  exit 1
fi
echo "PAIRED"
