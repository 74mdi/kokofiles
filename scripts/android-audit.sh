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

# uiautomator refuses to dump while the screen is animating, and a failed dump
# leaves an empty file. Two failed dumps used to compare equal and be reported as
# "the control did nothing", which is how a working control gets called dead on a
# loaded emulator. Retry, and let the caller tell a failed dump from a no-op.
dump() {
  local attempt
  for attempt in 1 2 3; do
    adb shell rm -f /sdcard/ui.xml >/dev/null 2>&1 || true
    adb shell uiautomator dump /sdcard/ui.xml >/dev/null 2>&1 || true
    adb shell cat /sdcard/ui.xml 2>/dev/null > "$DIR/ui.xml" || true
    if grep -q "<node" "$DIR/ui.xml" 2>/dev/null; then return 0; fi
    sleep 1
  done
  return 1
}

# Signature of what is on screen: every text and content description, sorted, plus
# the node count, plus a hash of the app's stored settings.
#
# The settings hash is there because text and node count cannot see a control whose
# whole effect is visual. Density "Comfortable"/"Compact" and theme "Dark" change
# spacing and colour and write a pref; on the text-only signature they looked exactly
# like a control that does nothing, and five of them were reported dead in one run.
# A control that writes a setting is doing something, and this is the cheapest way to
# see it that cannot be fooled by a clock in the status bar or an animation.
signature() {
  local stored
  stored=$(adb shell run-as "$PKG" cat "/data/data/$PKG/shared_prefs/kfiles.xml" 2>/dev/null | md5sum | cut -d' ' -f1)
  python3 - "$DIR/ui.xml" "$stored" <<'PY'
import re, sys
try:
    xml = open(sys.argv[1]).read()
except OSError:
    print("no-dump"); raise SystemExit
tags = re.findall(r'<node[^>]*>', xml)
if not tags:
    print("no-dump"); raise SystemExit
parts = []
for tag in tags:
    for attr in ("text", "content-desc"):
        m = re.search(attr + r'="([^"]*)"', tag)
        if m and m.group(1).strip():
            parts.append(m.group(1).strip())
stored = sys.argv[2] if len(sys.argv) > 2 else ""
print(str(len(re.findall(r'<node', xml))) + "|" + "|".join(sorted(set(parts))) + "|stored:" + stored)
PY
}

# Controls on screen, one per line: label<TAB>x<TAB>y.
#
# Compose does not put the label on the clickable node: a clickable Row holds
# Text children, so the clickable node itself has empty text and the labels live
# one level down. A control's label is therefore its own text plus every text in
# its subtree, joined. Bottom-nav labels are skipped, because tapping the tab you
# are already on is a no-op by design.
controls() {
  local skip="$1"
  python3 - "$DIR/ui.xml" "$skip" <<'PY'
import sys, xml.etree.ElementTree as ET
path, skip = sys.argv[1], set(sys.argv[2].split(","))
try:
    root = ET.parse(path).getroot()
except Exception:
    raise SystemExit
def own(node):
    out = []
    for attr in ("text", "content-desc"):
        v = (node.get(attr) or "").strip()
        if v:
            out.append(v)
    return out
def centre(node):
    b = node.get("bounds") or ""
    try:
        left, rest = b.split("][")
        x1, y1 = map(int, left.strip("[").split(","))
        x2, y2 = map(int, rest.strip("]").split(","))
    except Exception:
        return None
    if x2 - x1 < 8 or y2 - y1 < 8:
        return None
    return (x1 + x2) // 2, (y1 + y2) // 2
seen = set()
for node in root.iter("node"):
    if node.get("clickable") != "true":
        continue
    parts = []
    for child in node.iter():
        parts.extend(own(child))
    label = " ".join(dict.fromkeys(parts))[:60]
    if not label or label in skip:
        continue
    xy = centre(node)
    if not xy or (label, xy) in seen:
        continue
    seen.add((label, xy))
    print("%s\t%d\t%d" % (label, xy[0], xy[1]))
PY
}

# A screen that lists no controls at all is a broken dump far more often than it
# is a screen with nothing to tap, so say so loudly instead of reporting a clean
# zero.
warn_if_empty() {
  local screen="$1" n="$2"
  if [ "$n" = "0" ]; then
    echo "AUDIT WARNING screen=$screen zero controls found: check the dump before believing this screen is clean"
    adb exec-out screencap -p > "$DIR/zero-$screen.png" || true
  fi
}

# Coordinates of a control by label in the current dump, or nothing. The label is
# the joined subtree text, the same way controls() builds it.
coords_for_label() {
  python3 - "$DIR/ui.xml" "$1" <<'PY'
import sys, xml.etree.ElementTree as ET
path, want = sys.argv[1], sys.argv[2]
try:
    root = ET.parse(path).getroot()
except Exception:
    raise SystemExit
def own(node):
    out = []
    for attr in ("text", "content-desc"):
        v = (node.get(attr) or "").strip()
        if v:
            out.append(v)
    return out
for node in root.iter("node"):
    if node.get("clickable") != "true":
        continue
    parts = []
    for child in node.iter():
        parts.extend(own(child))
    label = " ".join(dict.fromkeys(parts))[:60]
    if label != want:
        continue
    b = node.get("bounds") or ""
    try:
        left, rest = b.split("][")
        x1, y1 = map(int, left.strip("[").split(","))
        x2, y2 = map(int, rest.strip("]").split(","))
    except Exception:
        raise SystemExit
    print((x1 + x2) // 2, (y1 + y2) // 2)
    break
PY
}

# Tap a control by label, scrolling the screen until it is composed. Controls
# found on a scrolled screen have coordinates that do not exist at the top, so the
# tap always comes from a fresh dump rather than from the listing.
tap_control() {
  local label="$1" i xy
  for i in 0 1 2 3 4; do
    dump
    xy=$(coords_for_label "$label")
    if [ -n "$xy" ]; then adb shell input tap $xy </dev/null; return 0; fi
    adb shell input swipe 540 1600 540 700 300 </dev/null >/dev/null 2>&1 || true
    sleep 1
  done
  return 1
}

# What a pair of signatures means. The screen is checked for quiet before any control is
# tapped, because a relative time ("just now" becomes "1 min ago"), a progress row or an
# animation settling changes the visible text with no tap at all: that change was credited
# to the tap and reported as a control that works.
verdict() { # before after screen-was-quiet
  local before=$1 after=$2 quiet=$3
  if [ "$before" = "no-dump" ] || [ "$after" = "no-dump" ]; then echo unknown-dump; return; fi
  if [ "$quiet" != "1" ]; then echo unknown-unstable; return; fi
  if [ "$before" = "$after" ]; then echo dead; return; fi
  echo acted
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
total=0; dead=0; unstable=0
for screen in $SCREENS; do
  relaunch
  if ! tap_label "$screen" >/dev/null 2>&1; then
    # The tab label was not on screen, so the dump below would describe whatever screen
    # was already open and every control under this screen's name would belong to another.
    echo "AUDIT screen=$screen result=not-reached (its tab label was not on screen; nothing below is about this screen)"
    continue
  fi
  sleep 2
  dump
  if [ ! -s "$DIR/ui.xml" ]; then echo "AUDIT screen=$screen result=no-dump"; continue; fi
  # Is this screen quiet when nothing is tapped? Same 1.5 s the control comparison waits,
  # so a change that happens on its own is visible here rather than credited to a tap.
  quiet_before=$(signature)
  sleep 1.5
  dump
  quiet_after=$(signature)
  if [ "$quiet_before" = "no-dump" ] || [ "$quiet_before" != "$quiet_after" ]; then
    quiet=0
    unstable=$((unstable + 1))
    echo "AUDIT NOTE screen=$screen is not quiet with no tap (its text changes on its own); its results are labelled unknown-unstable"
  else
    quiet=1
  fi
  controls "$SKIP" > "$DIR/$screen.controls"
  # Settings and the file list are taller than the screen; a dump only holds what
  # is composed, so scroll down and add what appears.
  for i in 1 2 3; do
    adb shell input swipe 540 1600 540 700 300 >/dev/null 2>&1 || true
    sleep 1
    dump
    controls "$SKIP" >> "$DIR/$screen.controls"
  done
  sort -u "$DIR/$screen.controls" -o "$DIR/$screen.controls"
  n=$(wc -l < "$DIR/$screen.controls" | tr -d ' ')
  echo "AUDIT screen=$screen controls=$n"
  warn_if_empty "$screen" "$n"
  # A list screen offers one control per row and every row is a control, so a full
  # pass is hundreds of relaunches. Cap it, and say how many were skipped: a cap
  # that reads like a complete pass is how a clean result gets invented.
  # Ten, not every control: the emulator job also has captures and tests to run
  # inside a 45 minute timeout, and a pass that times out proves nothing at all.
  MAX=${AUDIT_MAX:-10}
  if [ "$n" -gt "$MAX" ]; then
    echo "AUDIT NOTE screen=$screen capped at $MAX of $n controls; the rest were not tapped"
    head -"$MAX" "$DIR/$screen.controls" > "$DIR/$screen.tapped"
  else
    cp "$DIR/$screen.controls" "$DIR/$screen.tapped"
  fi
  # <&3 and </dev/null matter: adb reads stdin, so a plain `while read < file` loop
  # gives every command inside it the rest of the control list and the loop ends
  # after the first control. That is exactly what happened on the first real run:
  # 257 controls listed on Files and one of them tapped.
  exec 3< "$DIR/$screen.tapped"
  while IFS=$'\t' read -r label x y <&3; do
    [ -z "${label:-}" ] && continue
    total=$((total + 1))
    relaunch
    tap_label "$screen" >/dev/null 2>&1 || true
    sleep 2
    dump; before=$(signature)
    if ! tap_control "$label"; then
      echo "AUDIT screen=$screen control='$label' result=not-found-after-scroll"
      continue
    fi
    sleep 1.5
    dump; after=$(signature)
    case $(verdict "$before" "$after" "$quiet") in
      dead)
        dead=$((dead + 1))
        echo "AUDIT screen=$screen control='$label' result=dead"
        adb exec-out screencap -p > "$DIR/dead-$(echo "$screen-$label" | tr -c 'a-zA-Z0-9-' '_').png" || true
        ;;
      acted)
        echo "AUDIT screen=$screen control='$label' result=acted"
        ;;
      unknown-dump)
        # Not evidence either way: say so instead of reporting a no-op.
        echo "AUDIT screen=$screen control='$label' result=unknown-dump"
        adb exec-out screencap -p > "$DIR/unknown-$(echo "$screen-$label" | tr -c 'a-zA-Z0-9-' '_').png" || true
        ;;
      *)
        echo "AUDIT screen=$screen control='$label' result=unknown-unstable"
        ;;
    esac
  done
  exec 3<&-
done
# A segmented control tapped on the value it already holds changes nothing, and that
# is the control working: the audit taps every label it finds, so the chosen option
# always comes back dead. Say it here, in the output, so a dead count is read with
# that in mind instead of turning into a hunt for a fault that is not there.
echo "AUDIT NOTE a dead result on an option that is already selected is expected: tapping the value in use changes nothing"
echo "AUDIT SUMMARY screens=$(echo $SCREENS | wc -w | tr -d ' ') controls=$total dead=$dead unstable_screens=$unstable"
# This script exits 0 whatever it found, and it is a report a person reads, not a gate.
# The rule for making it a gate, decided and not yet implemented: fail on a dead tap that
# is not the option already selected. That needs the audit to know which option is chosen
# on each segmented control, which is a change to the audit rather than a line here - a
# blanket "dead > 0 fails" would fail every run on the selected option, and an
# unconditional pass would be worse than no gate at all.
exit 0
