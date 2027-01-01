#!/usr/bin/env bash
# Pairs the app with the server running on the runner, so the tab screenshots
# show the app's screens instead of the unpaired Connect form.
#
# Nothing here trusts a fixed attribute order or a fixed number of milliseconds:
# every step waits for the thing it needs, taps by visible label, and the script
# only reports success once the app shows its Files heading.
set -euo pipefail

# The evidence harness pairs the debug build; a release-over-release upgrade check pairs
# the release variant, which is the same app under a different package id.
PKG=${PAIR_PKG:-com.kokofiles.app.debug}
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

# An ANR dialog covers the app and swallows every tap, and Back does not dismiss it:
# the dialog's own buttons do. This is the "Pixel Launcher isn't responding" screen
# that failed run 49244998146, where the app had paired fine and the harness gave up
# on a hung launcher. "Wait" keeps it; if the launcher is the thing that hung,
# closing it costs nothing, because the app is what the captures need.
clear_anr() {
  adb shell dumpsys window 2>/dev/null | grep -q "Application Not Responding" || return 1
  dump
  local label xy
  for label in "Wait" "Close app"; do
    xy=$(centre_of_text "$label")
    if [ -n "$xy" ]; then
      echo "dismissing an ANR dialog with [$label]"
      adb shell input tap $xy >/dev/null 2>&1 || true
      sleep 3
      return 0
    fi
  done
  adb shell input keyevent 4 >/dev/null 2>&1 || true
  return 0
}

wait_text() {
  local want=$1 tries=${2:-20} i
  for ((i = 0; i < tries; i++)); do
    # a stuck system dialog covers the app; clear it before looking
    clear_anr || true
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

# ESCAPE, not BACK. BACK closes the keyboard when the keyboard is really up, and
# leaves the app when dumpsys was stale about it: one run lost the app to the
# launcher this way and every later dump was the home screen, which looked exactly
# like a pairing failure. ESCAPE only ever dismisses the input method.
close_keyboard() {
  if adb shell dumpsys input_method 2>/dev/null | grep -q "mInputShown=true"; then
    adb shell input keyevent 111 >/dev/null 2>&1 || true
    sleep 1
    if adb shell dumpsys input_method 2>/dev/null | grep -q "mInputShown=true"; then
      adb shell input keyevent 111 >/dev/null 2>&1 || true
      sleep 1
    fi
  fi
}

# Which window has focus, so a failure says whether the app left the screen.
focused_package() {
  adb shell dumpsys window 2>/dev/null | grep -m1 "mCurrentFocus" | sed 's/.*\/\{0,1\}\([a-zA-Z0-9._]*\)\/[^ ]*.*/\1/' || echo "?"
}

fill_field() {
  local idx=$1 want=$2 desc=${3:-} xy got attempt=0 i
  while [ $attempt -lt 6 ]; do
    # A tap aimed at a field the keyboard is covering lands on the keyboard, and
    # the typing then goes into whatever already had focus. That is how the URL
    # field ended up holding the pairing code.
    close_keyboard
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
    close_keyboard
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

# A loaded emulator can take a while to compose the first screen, and when it does
# not, a bare "not on the connect screen" tells nobody anything: it could be the
# launcher, a system dialog, or the app's own Files screen. Say which, with a
# screenshot and the visible text, so the next failure is diagnosable.
# The emulator sometimes loses the app entirely: the launcher ANRs, the activity
# is gone, and forty looks at the screen find nothing. Restarting the app once and
# waiting again turns that from a red run into a few extra seconds.
if ! wait_text "Connect server" 40; then
  echo "the app was not on the connect screen, restarting it once"
  clear_anr || true
  adb shell am force-stop "$PKG" >/dev/null 2>&1 || true
  sleep 2
  adb shell am start -W -n "$PKG/com.kokofiles.app.MainActivity" >/dev/null 2>&1 || true
  sleep 4
fi
# One more dismissal before the verdict: a dialog that appeared in the last two
# seconds should not turn this into a red run.
clear_anr || true
if ! wait_text "Connect server" 30; then
  echo "the app is not on the connect screen"
  echo "focused window: $(focused_package)"
  dump
  echo "visible text: $(grep -o 'text="[^"]*"' "$UI" 2>/dev/null | head -20 | tr '\n' ' ')"
  adb exec-out screencap -p > "$OUT/pair-not-on-connect.png" || true
  exit 1
fi
# A pairing code that is not valid, before the real one. The scan path and the typed
# path both end in the same function, so what a wrong code says on screen is what a bad
# scan says too, and that is the half of camera pairing an emulator can actually test.
# The app has to answer with something a person can act on: a code that is not valid is
# their mistake to fix, not a silent nothing.
WRONG_FAIL=0
fill_field 0 "http://10.0.2.2:8787" "Server URL field"
fill_field 1 "ZZZZZZZZ" "Pairing code field"
close_keyboard
xy=$(centre_of_text "Pair this phone")
if [ -n "$xy" ]; then
  adb shell input tap $xy
  sleep 4
  adb exec-out screencap -p > "$OUT/pair-wrong-code.png" || true
  dump
  # Only a line that says what went wrong. The first version matched the field's own
  # hint - "PASTE THE CODE THE WEB CLIENT SHOWS..." - and reported it as the app's
  # answer, which is a green tick over the wrong sentence.
  wrong=$(grep -o 'text="[^"]*"' "$UI" 2>/dev/null | sed 's/text="//;s/"$//' \
    | grep -iE "not valid|invalid|expired|already been used|already used|did not work" | head -1)
  if [ -n "$wrong" ]; then
    echo "WRONG CODE: the app said [$wrong] (pair-wrong-code.png)"
  else
    echo "WRONG CODE FAIL: the app said nothing a person could act on (pair-wrong-code.png)"
    echo "visible text: $(grep -o 'text="[^"]*"' "$UI" 2>/dev/null | head -20 | tr '\n' ' ')"
    WRONG_FAIL=1
    # A marker rather than an exit: the captures below are still worth taking, and the
    # evidence script turns this into a red run at the end with its own line.
    touch "$OUT/wrong-code-failed"
  fi
else
  echo "WRONG CODE SKIPPED: no Pair this phone button"
  # The message a wrong code draws is part of the evidence this run owes. A skip is a
  # marker rather than a failure here for the same reason the fail above is: the captures
  # below still get taken, and the evidence script turns it red at the end with its own line.
  touch "$OUT/wrong-code-skipped"
fi

fill_field 0 "http://10.0.2.2:8787" "Server URL field"
fill_field 1 "$CODE" "Pairing code field"

# Both fields again, in one read: typing into the wrong field is silent, and the
# only symptom is a pairing that fails with a confusing message.
close_keyboard
dump
got0=$(field_text 0)
got1=$(field_text 1)
if [ "$got0" != "http://10.0.2.2:8787" ] || [ "$got1" != "$CODE" ]; then
  echo "fields held [$got0] and [$got1], retyping both"
  fill_field 0 "http://10.0.2.2:8787" "Server URL field" || true
  fill_field 1 "$CODE" "Pairing code field" || true
  close_keyboard
  # Read them back again. adb input text drops characters on a loaded emulator, and a
  # second dropped character used to go unnoticed: the pairing then failed and the run
  # read as the app refusing a correct code, when the code on screen was never correct.
  dump
  got0=$(field_text 0)
  got1=$(field_text 1)
  if [ "$got0" != "http://10.0.2.2:8787" ] || [ "$got1" != "$CODE" ]; then
    echo "PAIRING SETUP FAILED: the fields hold [$got0] and [$got1] after retyping, so anything below is the harness, not the app"
    exit 1
  fi
fi

xy=$(centre_of_text "Pair this phone")
[ -n "$xy" ] || { echo "no Pair this phone button"; exit 1; }
adb shell input tap $xy

if wait_text "Files" 25; then
  echo "PAIRED, the app is showing Files"
  adb exec-out screencap -p > "$OUT/0-paired.png"
  exit 0
fi
echo "PAIRING FAILED: the app never showed Files"
echo "focused window: $(focused_package)"
adb exec-out screencap -p > "$OUT/0-pairing-failed.png"
adb logcat -d -s AndroidRuntime:E KFiles:* > "$OUT/pairing-logcat.txt" 2>/dev/null || true
grep -m5 "FATAL EXCEPTION" "$OUT/pairing-logcat.txt" 2>/dev/null || echo "no crash in logcat, the app left the screen rather than dying"
dump
exit 1
