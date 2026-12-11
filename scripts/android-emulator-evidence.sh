#!/usr/bin/env bash
# Runs on the emulator inside the instrumented workflow. Each line of an
# emulator-runner script gets its own shell, so this lives in a file and is
# called once.
#
# Starts a real KFiles server, seeds it, installs the debug APK, pairs the app,
# times a cold start, taps through the four tabs taking a screenshot of each,
# reads the jank counter after a scroll, dumps memory, and finally runs the
# instrumented tests. Evidence first, tests last, so a red test cannot cost the
# numbers.
set -x

export PATH="$HOME/.bun/bin:$PATH"

DATA="${RUNNER_TEMP:-/tmp}/kfiles-data"
KFILES_DATA="$DATA" KFILES_PASSWORD=benchpass KFILES_PORT=8787 \
  nohup bun run server/src/index.ts > "${RUNNER_TEMP:-/tmp}/kfiles.log" 2>&1 &
SERVER=$!
for i in $(seq 1 40); do curl -sf -o /dev/null http://127.0.0.1:8787/api/health && break; sleep 1; done
curl -sf http://127.0.0.1:8787/api/health && echo " <- the emulator reaches this at 10.0.2.2:8787"

seed_server() {
# a little content, so the app's screens show files and folders
COOKIE=$(curl -s -i -X POST -H 'content-type: application/json' -d '{"password":"benchpass"}' \
  http://127.0.0.1:8787/api/auth/login | awk 'tolower($1)=="set-cookie:"{print $2}' | cut -d';' -f1)
printf 'month,amount\n2026-01,1200\n' > /tmp/seed.csv
printf '# notes\n' > /tmp/seed.md
for f in seed.csv seed.md; do
  curl -s -b "$COOKIE" -X POST --data-binary "@/tmp/$f" "http://127.0.0.1:8787/api/files/raw?path=/&name=$f" >/dev/null
done
for d in Archive Receipts; do
  curl -s -b "$COOKIE" -X POST -H 'content-type: application/json' -d "{\"path\":\"/\",\"name\":\"$d\"}" http://127.0.0.1:8787/api/folders >/dev/null
done
# one share, so the Shares screen has a row to show instead of only an empty state
FILE_ID=$(curl -s -b "$COOKIE" "http://127.0.0.1:8787/api/files?path=/" \
  | python3 -c "import json,sys; d=json.load(sys.stdin); print(next((f['id'] for f in d.get('files', []) if f['name']=='seed.csv'), ''))")
if [ -n "$FILE_ID" ]; then
  curl -s -b "$COOKIE" -X POST -H 'content-type: application/json' \
    -d "{\"file_id\":\"$FILE_ID\",\"expires_hours\":24}" http://127.0.0.1:8787/api/shares >/dev/null
  echo "seeded one share for seed.csv"
else
  echo "no seed.csv id, Shares will only show its empty state"
fi
echo "seeded 2 files, 2 folders and 1 share"
}

PKG=com.kokofiles.app.debug
ACTIVITY=com.kokofiles.app.MainActivity
OUT="${RUNNER_TEMP:-/tmp}/shots"
mkdir -p "$OUT"

adb install -r android/app/build/outputs/apk/debug/app-debug.apk

# A software-rendered emulator under load throws "System UI isn't responding"
# over the app, which then eats every tap and every uiautomator dump.
adb shell settings put global hide_error_dialogs 1
adb shell settings put global window_animation_scale 0
adb shell settings put global transition_animation_scale 0
adb shell settings put global animator_duration_scale 0

adb shell am force-stop "$PKG"
sleep 2
adb shell am start -W -n "$PKG/$ACTIVITY" | tee "$OUT/cold-start.txt"
sleep 4

# pair, so the tab screenshots show the app's screens
# Without a pairing every capture below is the Connect screen, which proves
# nothing about the screens, so stop here and let the run go red with the reason.
bash scripts/android-pair.sh || { echo "PAIRING FAILED - stopping before the captures would all be the Connect screen"; exit 1; }
sleep 2


# Tabs by label, not by a guessed y: the bottom bar sits well above h-60 and a
# tap in the gesture area changes nothing.
tap_label() {
  adb shell rm -f /sdcard/ui.xml >/dev/null 2>&1 || true
  adb shell uiautomator dump /sdcard/ui.xml >/dev/null 2>&1 || true
  adb shell cat /sdcard/ui.xml 2>/dev/null > "$OUT/ui-tabs.xml" || true
  local xy
  xy=$(python3 - "$OUT/ui-tabs.xml" "$1" <<'PY'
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
)
  if [ -z "$xy" ]; then echo "no tab labelled $1"; return 1; fi
  adb shell input tap $xy
}

# wait_text and capture belong above their first use: they used to be defined
# further down, which made every earlier call a command-not-found and let a
# splash screen be written as if it were the Files list.
wait_text() {
  local want=$1 tries=${2:-20} i
  for ((i = 0; i < tries; i++)); do
    adb shell rm -f /sdcard/ui.xml >/dev/null 2>&1 || true
    adb shell uiautomator dump /sdcard/ui.xml >/dev/null 2>&1 || true
    adb shell cat /sdcard/ui.xml 2>/dev/null > "$OUT/ui-wait.xml" || true
    # substring, not the whole attribute: the count renders as "4 items" and the
    # section title as "DESIGN", so an exact match never fired
    if grep -qF "$want" "$OUT/ui-wait.xml"; then return 0; fi
    sleep 1
  done
  return 1
}

# A screenshot is only written under its real name when the screen it is meant to
# show is on screen. Otherwise it is kept and reported as unverified, because a
# mislabeled screenshot is worse than a missing one.
capture() {
  local name=$1 want=$2
  if wait_text "$want" 15; then
    sleep 1
    adb exec-out screencap -p > "$OUT/$name.png"
    echo "captured $name, screen showed [$want]"
  else
    adb exec-out screencap -p > "$OUT/$name-unverified.png"
    echo "UNVERIFIED $name: [$want] was not on screen, kept as $name-unverified.png"
  fi
}

# The empty state needs a server with nothing on it, so it is captured before
# the seed, in both designs, and the seeded screens follow.
capture "0-files-empty" "Name"

switch_design() {
  tap_label "Settings" || return 1
  sleep 2
  tap_label "$1" || return 1
  sleep 2
  tap_label "Files" || return 1
  sleep 2
}
switch_design "Trove" || echo "could not switch to Trove for the empty state"
capture "trove-0-files-empty" "Name"
switch_design "Ink" || echo "could not switch back to Ink"

seed_server
# No restart: a restart is what put the splash screen in front of the camera.
# Leaving and returning to Files recreates the screen, which reloads the list.
tap_label "Shares" || true
sleep 2
tap_label "Files" || true
sleep 2
capture "1-files" "Name"

# The bar is Files, Shares, Connect, Trash, Settings. Backups and Webhooks are
# reached from Settings, so they are captured through it below.
for pair in "Shares:2-shares:LINKS ANYONE CAN OPEN" "Connect:7-connect:Connect server" "Trash:6-trash:Trash" "Settings:4-settings:Design"; do
  label=$(echo "$pair" | cut -d: -f1)
  name=$(echo "$pair" | cut -d: -f2)
  want=$(echo "$pair" | cut -d: -f3)
  tap_label "$label" || echo "could not tap $label"
  sleep 2
  capture "$name" "$want"
done
tap_label "Files" || true
sleep 2

# The second design: the switch lives in Settings, and the screens are captured
# again under the other name. Missing labels are reported, never silently skipped.
shoot_trove() {
  tap_label "Settings" || { echo "could not open Settings for the design switch"; return 1; }
  sleep 2
  tap_label "Trove" || { echo "no Trove button in Settings"; return 1; }
  sleep 2
  for pair in "Files:files:Name" "Shares:shares:LINKS ANYONE CAN OPEN"; do
    label=$(echo "$pair" | cut -d: -f1)
    name=$(echo "$pair" | cut -d: -f2)
    want=$(echo "$pair" | cut -d: -f3)
    tap_label "$label" || echo "could not tap $label"
    sleep 2
    capture "trove-$name" "$want"
  done
  tap_label "Settings" || true
  sleep 2
  capture "trove-settings" "Design"
  tap_label "Backups" || echo "no Backups row in Settings"
  sleep 2
  capture "trove-backups" "Camera backup"
}
shoot_trove || echo "trove capture incomplete"

# The screens that live behind Settings -> More, captured last so a wrong tap
# here cannot cost the screens above.
switch_design "Ink" || echo "could not switch back to Ink for the More screens"
extra_screen() {
  local label=$1 name=$2 want=$3
  # if a previous screen closed the app, bring it back before looking for the bar
  adb shell am start -n "$PKG/$ACTIVITY" >/dev/null 2>&1 || true
  sleep 1
  tap_label "Settings" || return 1
  sleep 2
  tap_label "$label" || return 1
  sleep 2
  capture "$name" "$want"
  adb shell input keyevent KEYCODE_BACK
  sleep 2
}
for pair in "Webhooks:5-webhooks:No tokens yet" "Backups:3-backups:Camera backup"; do
  label=$(echo "$pair" | cut -d: -f1)
  name=$(echo "$pair" | cut -d: -f2)
  want=$(echo "$pair" | cut -d: -f3)
  extra_screen "$label" "$name" "$want" || echo "could not capture $label"
done
tap_label "Files" || true
sleep 2

size=$(adb shell wm size | sed 's/.*: //')
w=${size%x*}
h=${size#*x}
n=0
while [ $n -lt 5 ]; do
  adb shell input swipe $((w / 2)) $((h * 3 / 4)) $((w / 2)) $((h / 4)) 120
  n=$((n + 1))
done
adb shell dumpsys gfxinfo "$PKG" > "$OUT/gfxinfo.txt" || true
grep -A3 "Total frames rendered" "$OUT/gfxinfo.txt" | head -8 || true

adb shell dumpsys meminfo "$PKG" > "$OUT/meminfo.txt" || true
grep -E "TOTAL PSS|TOTAL RSS|Native Heap|Dalvik Heap" "$OUT/meminfo.txt" | head -6 || true

adb logcat -d -s KFiles:* AndroidRuntime:E > "$OUT/logcat.txt" || true

# tests last
gradle -p android connectedDebugAndroidTest --no-daemon --stacktrace
STATUS=$?
kill $SERVER 2>/dev/null || true
exit $STATUS
