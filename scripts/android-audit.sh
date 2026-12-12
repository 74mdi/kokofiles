#!/usr/bin/env bash
# Dead-control audit for the app, run on the emulator.
#
# For every screen: reset the app to a known state, list the controls that are
# actually on screen (clickable nodes with a text or a content description),
# then tap each one from a fresh copy of that screen and compare what the screen
# shows before and after. A control whose tap leaves the visible text and the
# node count identical is reported as dead.
#
# It never fails the build: an audit that can go red on its own findings gets
# skipped, and the point is to read the list. Every line it prints starts with
# AUDIT so the workflow summary can pick them out.
set -u
PKG=com.kokofiles.app.debug
ACTIVITY=com.kokofiles.app.MainActivity
OUT="${RUNNER_TEMP:-/tmp}/shots"
DIR="$OUT/audit"; mkdir -p "$DIR"
SCREENS=${SCREENS:-"Files Shares Connect Settings"}

dump() {
  adb shell rm -f /sdcard/ui.xml >/dev/null 2>&1 || true
  adb shell uiautomator dump /sdcard/ui.xml >/dev/null 2>&1 || true
  adb shell cat /sdcard/ui.xml 2>/dev/null > "$DIR/ui.xml" || true
}

# Signature of what is on screen: every text and content description, sorted, plus
# the node count. Two screens with the same signature look the same to a user.
signature() {
  python3 - "$DIR/ui.xml" <<'PY'
import re, sys
try:
    xml = open(sys.argv[1]).read()
except OSError:
    print("no-dump"); raise SystemExit
parts = []
for tag in re.findall(r'<node[^>]*>', xml):
    for attr in ("text", "content-desc"):
        m = re.search(attr + r'="([^"]*)"', tag)
        if m and m.group(1).strip():
            parts.append(m.group(1).strip())
print(str(len(re.findall(r'<node', xml))) + "|" + "|".join(sorted(set(parts))))
PY
}

# Controls on screen, one per line: label<TAB>x<TAB>y. Bottom-nav labels are
# skipped, because tapping the tab you are already on is a no-op by design.
controls() {
  local skip="$1"
  python3 - "$DIR/ui.xml" "$skip" <<'PY'
import re, sys
xml = open(sys.argv[1]).read()
skip = set(sys.argv[2].split(","))
seen = set()
for tag in re.findall(r'<node[^>]*>', xml):
    if 'clickable="true"' not in tag:
        continue
    label = ""
    for attr in ("text", "content-desc"):
        m = re.search(attr + r'="([^"]*)"', tag)
        if m and m.group(1).strip():
            label = m.group(1).strip(); break
    if not label or label in skip:
        continue
    b = re.search(r'bounds="\[(\d+),(\d+)\]\[(\d+),(\d+)\]"', tag)
    if not b:
        continue
    x1, y1, x2, y2 = map(int, b.groups())
    if x2 - x1 < 8 or y2 - y1 < 8:
        continue
    if label in seen:
        continue
    seen.add(label)
    print(f"{label}\t{(x1 + x2) // 2}\t{(y1 + y2) // 2}")
PY
}

relaunch() {
  adb shell am force-stop "$PKG" >/dev/null 2>&1 || true
  adb shell am start -W -n "$PKG/$ACTIVITY" >/dev/null 2>&1 || true
  sleep 3
}

tap_label() {
  dump
  local xy
  xy=$(python3 - "$DIR/ui.xml" "$1" <<'PY'
import re, sys
xml = open(sys.argv[1]).read(); want = sys.argv[2]
for tag in re.findall(r'<node[^>]*>', xml):
    m = re.search(r'text="([^"]*)"', tag)
    if not m or m.group(1).strip() != want: continue
    b = re.search(r'bounds="\[(\d+),(\d+)\]\[(\d+),(\d+)\]"', tag)
    if not b: continue
    x1, y1, x2, y2 = map(int, b.groups())
    print((x1 + x2) // 2, (y1 + y2) // 2); break
PY
)
  [ -z "$xy" ] && return 1
  adb shell input tap $xy
}

SKIP="Files,Shares,Connect,Settings,Webhooks,Trash,Backups"
total=0; dead=0
for screen in $SCREENS; do
  relaunch
  tap_label "$screen" >/dev/null 2>&1 || true
  sleep 2
  dump
  if [ ! -s "$DIR/ui.xml" ]; then echo "AUDIT screen=$screen result=no-dump"; continue; fi
  controls "$SKIP" > "$DIR/$screen.controls"
  echo "AUDIT screen=$screen controls=$(wc -l < "$DIR/$screen.controls" | tr -d ' ')"
  while IFS=$'\t' read -r label x y; do
    [ -z "${label:-}" ] && continue
    total=$((total + 1))
    relaunch
    tap_label "$screen" >/dev/null 2>&1 || true
    sleep 2
    dump; before=$(signature)
    adb shell input tap "$x" "$y" >/dev/null 2>&1 || true
    sleep 1.5
    dump; after=$(signature)
    if [ "$before" = "$after" ]; then
      dead=$((dead + 1))
      echo "AUDIT screen=$screen control='$label' result=dead"
      adb exec-out screencap -p > "$DIR/dead-$(echo "$screen-$label" | tr -c 'a-zA-Z0-9-' '_').png" || true
    else
      echo "AUDIT screen=$screen control='$label' result=acted"
    fi
  done < "$DIR/$screen.controls"
done
echo "AUDIT SUMMARY screens=$(echo $SCREENS | wc -w | tr -d ' ') controls=$total dead=$dead"
exit 0
