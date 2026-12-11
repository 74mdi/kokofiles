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
# in the server URL is a pairing that silently fails. Fields are found by their
# class, not by their label: once a field has text the label floats and the node
# that carried the label text is gone, which is what broke the labelled lookup.
field_centre() {
  python3 - "$UI" "$1" "$2" <<'PY'
import re, sys
xml = open(sys.argv[1]).read()
idx = int(sys.argv[2])
want = sys.argv[3] if len(sys.argv) > 3 else ""
nodes = [t for t in re.findall(r'<node[^>]*>', xml) if 'EditText' in t]
# The app names its two fields, so the tap does not depend on how many EditText
# nodes the tree happens to carry on a loaded emulator.
if want:
    named = [t for t in re.findall(r'<node[^>]*>', xml) if 'content-desc="' in t and want in t]
    # A named field is found by its own name, so the index that follows is the
    # index into that one-element list, not into the screen's fields.
    if named:
        nodes = named
        idx = 0
if idx < len(nodes):
    b = re.search(r'bounds="\[(\d+),(\d+)\]\[(\d+),(\d+)\]"', nodes[idx])
    if b:
        x1, y1, x2, y2 = map(int, b.groups())
        print((x1 + x2) // 2, (y1 + y2) // 2)
PY
}

field_text() {
  python3 - "$UI" "$1" <<'PY'
import re, sys
xml = open(sys.argv[1]).read()
idx = int(sys.argv[2])
nodes = [t for t in re.findall(r'<node[^>]*>', xml) if 'EditText' in t]
if idx < len(nodes):
    m = re.search(r'text="([^"]*)"', nodes[idx])
    print(m.group(1) if m else "")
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

fill_field() {
  local idx=$1 want=$2 desc=${3:-} xy got attempt=0 i
  while [ $attempt -lt 6 ]; do
    dump
    xy=$(field_centre "$idx" "$desc")
    if [ -z "$xy" ]; then
      # uiautomator returns an empty or stale tree on a loaded emulator; the
      # screen was already confirmed, so retry the dump before giving up
      echo "field $idx not in the dump yet, retrying"
      sleep 2
      attempt=$((attempt + 1))
      continue
    fi
    adb shell input tap $xy
    sleep 1
    adb shell input keyevent KEYCODE_MOVE_END >/dev/null 2>&1 || true
    for ((i = 0; i < 40; i++)); do adb shell input keyevent KEYCODE_DEL >/dev/null 2>&1 || true; done
    sleep 1
    type_text "$want"
    # Only dismiss the keyboard when it is actually up: a Back press with no
    # keyboard leaves the app, and every later dump then has no field at all.
    if adb shell dumpsys input_method 2>/dev/null | grep -q "mInputShown=true"; then
      adb shell input keyevent 4 >/dev/null 2>&1 || true
    fi
    sleep 1
    dump
    got=$(field_text "$idx")
    if [ "$got" = "$want" ]; then
      echo "field $idx typed exactly"
      return 0
    fi
    echo "field $idx held [$got] on attempt $((attempt + 1)), wanted [$want]"
    attempt=$((attempt + 1))
  done
  echo "field $idx could not be typed exactly: wanted $want"
  return 1
}

wait_text "Connect server" 20 || { echo "the app is not on the connect screen"; exit 1; }
fill_field 0 "http://10.0.2.2:8787" "Server URL field"
fill_field 1 "$CODE" "Pairing code field"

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
