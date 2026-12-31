#!/usr/bin/env bash
# Prove the focus reader against dumps whose answer is known.
#
# The check that decides whether a capture is a picture of the app has to be able to say
# both yes and no. These three dumps are the cases that matter, and the first one is a real
# shape: on 2026-12-28 a launcher ANR left its focus lines at the top of every dump, and the
# harness read them as the present, so 51 screens were declared not in front while the
# frames showed the app.
set -u
cd "$(dirname "$0")/.." || exit 1
FILTER=${FOCUS_FILTER:-scripts/android-focus-lines.sh}
PKG=com.kokofiles.app.debug
FAILED=0
DUMPS=0

check() {  # check <what> <want: yes|no> <dump-file>
  local what=$1 want=$2 file=$3 got out line app
  DUMPS=$((DUMPS + 1))
  # Read it the way focused_is_app reads it: the LAST mCurrentFocus and the LAST mFocusedApp
  # out of the dump, because a live section can carry more than one record and the first is
  # the older one. A test that only asked whether the package appeared anywhere would pass on
  # the very bug this is here for, and a test that read the first record passed while the
  # harness called 58 real app screens "not in front" (run 52969240519).
  out=$(bash "$FILTER" < "$file")
  line=$(printf '%s\n' "$out" | grep "mCurrentFocus" | tail -1)
  app=$(printf '%s\n' "$out" | grep "mFocusedApp" | tail -1)
  if printf '%s%s' "$line" "$app" | grep -q "$PKG"; then got=yes; else got=no; fi
  if [ "$got" != "$want" ]; then
    echo "FOCUS PARSE TEST FAILED: $what said $got, expected $want"
    sed 's/^/    /' "$file"
    FAILED=$((FAILED + 1))
  else
    echo "focus parse test ok: $what"
  fi
}

check_single() {  # check_single <what> <how-many> <dump-file>
  local what=$1 want=$2 file=$3 got
  DUMPS=$((DUMPS + 1))
  got=$(bash "$FILTER" < "$file" | grep -c "mCurrentFocus")
  if [ "$got" != "$want" ]; then
    echo "FOCUS PARSE TEST FAILED: $what - the filter returned $got focus record(s), expected $want"
    bash "$FILTER" < "$file" | sed 's/^/    /'
    FAILED=$((FAILED + 1))
  else
    echo "focus parse test ok: $what"
  fi
}

TMP=$(mktemp -d)
trap 'rm -rf "$TMP"' EXIT

# 1. The launcher ANR history at the top, the app live underneath. The app is in front.
cat > "$TMP/history-launcher-app-live.txt" <<'DUMP'
WINDOW MANAGER LAST ANR (dumpsys window lastanr)
  ANR time: Dec 28, 2026 8:55:53 AM
  Application at fault: ActivityRecord{daccfd9 u0 com.google.android.apps.nexuslauncher/.NexusLauncherActivity
  Reason: Input dispatching timed out (Application does not have a focused window)
    mCurrentFocus=Window{acf339d u0 com.google.android.apps.nexuslauncher/com.google.android.apps.nexuslauncher.NexusLauncherActivity}
    mFocusedApp=ActivityRecord{daccfd9 u0 com.google.android.apps.nexuslauncher/.NexusLauncherActivity t7}
WINDOW MANAGER DISPLAY CONTENTS (dumpsys window displays)
  Display: mDisplayId=0
    mCurrentFocus=Window{4f1b2 u0 com.kokofiles.app.debug/com.kokofiles.app.MainActivity}
    mFocusedApp=ActivityRecord{e77a1 u0 com.kokofiles.app.debug/.MainActivity t11}
DUMP
check "an ANR history naming the launcher does not hide the live app" yes "$TMP/history-launcher-app-live.txt"

# 2. The app in the history and the launcher live. The app is not in front, and the reader
#    must not find the app in the history and call it present.
cat > "$TMP/history-app-launcher-live.txt" <<'DUMP'
WINDOW MANAGER LAST ANR (dumpsys window lastanr)
  ANR time: Dec 28, 2026 8:20:00 AM
  Application at fault: ActivityRecord{a11c2 u0 com.kokofiles.app.debug/.MainActivity
    mCurrentFocus=Window{9ab11 u0 com.kokofiles.app.debug/com.kokofiles.app.MainActivity}
    mFocusedApp=ActivityRecord{a11c2 u0 com.kokofiles.app.debug/.MainActivity t9}
WINDOW MANAGER DISPLAY CONTENTS (dumpsys window displays)
  Display: mDisplayId=0
    mCurrentFocus=Window{acf339d u0 com.google.android.apps.nexuslauncher/com.google.android.apps.nexuslauncher.NexusLauncherActivity}
    mFocusedApp=ActivityRecord{daccfd9 u0 com.google.android.apps.nexuslauncher/.NexusLauncherActivity t7}
DUMP
check "the app in the history does not count as the app in front" no "$TMP/history-app-launcher-live.txt"

# 3. No history at all, which is the ordinary dump.
cat > "$TMP/plain.txt" <<'DUMP'
WINDOW MANAGER DISPLAY CONTENTS (dumpsys window displays)
  Display: mDisplayId=0
    mCurrentFocus=Window{4f1b2 u0 com.kokofiles.app.debug/com.kokofiles.app.MainActivity}
    mFocusedApp=ActivityRecord{e77a1 u0 com.kokofiles.app.debug/.MainActivity t11}
DUMP
check "an ordinary dump still names the app" yes "$TMP/plain.txt"

# 4. The same history, with the header indented the way it came back on 2026-12-31. The
#    filter has to drop it with its indentation or the launcher record stays in the live
#    section and every capture in the run reports "the app is not in front".
cat > "$TMP/indented-anr-history.txt" <<'DUMP'
  WINDOW MANAGER LAST ANR (dumpsys window lastanr)
    ANR time: Dec 31, 2026 1:10:00 PM
    Application at fault: ActivityRecord{f446d73 u0 com.google.android.apps.nexuslauncher/.NexusLauncherActivity
    mCurrentFocus=Window{f446d73 u0 com.google.android.apps.nexuslauncher/com.google.android.apps.nexuslauncher.NexusLauncherActivity}
    mFocusedApp=ActivityRecord{1e14aa7 u0 com.google.android.apps.nexuslauncher/.NexusLauncherActivity t7}
WINDOW MANAGER DISPLAY CONTENTS (dumpsys window displays)
  Display: mDisplayId=0
    mCurrentFocus=Window{64819ad u0 com.kokofiles.app.debug/com.kokofiles.app.MainActivity}
    mFocusedApp=ActivityRecord{9f81b5a u0 com.kokofiles.app.debug/com.kokofiles.app.MainActivity t8}
DUMP
check "an indented ANR header does not keep its launcher record live" yes "$TMP/indented-anr-history.txt"

# The same dump, asked the direct question: after the filter, how many focus records are
# left? One. Two means a stale record survived, and a reader that happens to pick the right
# one of two is a reader that is one dump away from picking the wrong one.
check_single "the indented ANR dump leaves one live record" 1 "$TMP/indented-anr-history.txt"

# 5. Two records in the live section, the older one the launcher. This is the exact shape the
#    harness was handed in run 52969240519, header and all: the launcher pair first, the app
#    pair second. The app was in front - its frames say so - and the last record is the one
#    that was true when the dump finished.
cat > "$TMP/two-live-pairs-launcher-then-app.txt" <<'DUMP'
  mCurrentFocus=Window{f446d73 u0 com.google.android.apps.nexuslauncher/com.google.android.apps.nexuslauncher.NexusLauncherActivity}
  mFocusedApp=ActivityRecord{1e14aa7 u0 com.google.android.apps.nexuslauncher/.NexusLauncherActivity t7}
  mCurrentFocus=Window{64819ad u0 com.kokofiles.app.debug/com.kokofiles.app.MainActivity}
  mFocusedApp=ActivityRecord{9f81b5a u0 com.kokofiles.app.debug/com.kokofiles.app.MainActivity t8}
DUMP
check "two live records, the app last, is the app in front" yes "$TMP/two-live-pairs-launcher-then-app.txt"

# 6. The same two records the other way round: the app's record is the older one, so the app
#    is not in front. Reading the last record has to be able to say no as well as yes.
cat > "$TMP/two-live-pairs-app-then-launcher.txt" <<'DUMP'
  mCurrentFocus=Window{64819ad u0 com.kokofiles.app.debug/com.kokofiles.app.MainActivity}
  mFocusedApp=ActivityRecord{9f81b5a u0 com.kokofiles.app.debug/com.kokofiles.app.MainActivity t8}
  mCurrentFocus=Window{f446d73 u0 com.google.android.apps.nexuslauncher/com.google.android.apps.nexuslauncher.NexusLauncherActivity}
  mFocusedApp=ActivityRecord{1e14aa7 u0 com.google.android.apps.nexuslauncher/.NexusLauncherActivity t7}
DUMP
check "two live records, the launcher last, is not the app in front" no "$TMP/two-live-pairs-app-then-launcher.txt"

# The other half of "is this a picture of the app": the dump's own package. It has to say
# yes for a dump of the app and no for a dump of the launcher, or a run full of real frames
# is thrown away as "not in front" - which happened on 2026-12-28 (run 52310170456, 21
# screens, every frame of them the app).
cat > "$TMP/app-dump.xml" <<'DUMP'
<?xml version='1.0' encoding='UTF-8' standalone='yes' ?><hierarchy rotation="0"><node index="0" text="" resource-id="" class="android.widget.FrameLayout" package="com.kokofiles.app.debug" content-desc="" bounds="[0,0][1080,2400]"><node index="0" text="Files" resource-id="" class="android.widget.TextView" package="com.kokofiles.app.debug" content-desc="" bounds="[40,180][260,260]" /></node></hierarchy>
DUMP
cat > "$TMP/launcher-dump.xml" <<'DUMP'
<?xml version='1.0' encoding='UTF-8' standalone='yes' ?><hierarchy rotation="0"><node index="0" text="" resource-id="" class="android.widget.FrameLayout" package="com.google.android.apps.nexuslauncher" content-desc="" bounds="[0,0][1080,2400]"><node index="0" text="Search" resource-id="" class="android.widget.TextView" package="com.google.android.apps.nexuslauncher" content-desc="" bounds="[40,180][260,260]" /></node></hierarchy>
DUMP
if bash scripts/android-dump-is-app.sh "$TMP/app-dump.xml" com.kokofiles.app.debug; then
  echo "dump package test ok: a dump of the app is the app"
else
  echo "DUMP PACKAGE TEST FAILED: a dump of the app was not recognised"
  FAILED=$((FAILED + 1))
fi
if bash scripts/android-dump-is-app.sh "$TMP/launcher-dump.xml" com.kokofiles.app.debug; then
  echo "DUMP PACKAGE TEST FAILED: a launcher dump was called the app"
  FAILED=$((FAILED + 1))
else
  echo "dump package test ok: a launcher dump is not the app"
fi
if [ "$(bash scripts/android-dump-is-app.sh --names "$TMP/launcher-dump.xml")" = "com.google.android.apps.nexuslauncher" ]; then
  echo "dump package test ok: the failure can name what it found instead"
else
  echo "DUMP PACKAGE TEST FAILED: --names did not report the launcher"
  FAILED=$((FAILED + 1))
fi

if [ "$FAILED" != "0" ]; then
  echo "FOCUS PARSE TEST FAILED: $FAILED failure(s)"
  exit 1
fi
echo "focus parse test passed: $DUMPS of $DUMPS dumps, 3 of 3 packages"
