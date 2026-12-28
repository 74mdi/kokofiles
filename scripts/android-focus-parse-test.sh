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
FILTER=scripts/android-focus-lines.sh
PKG=com.kokofiles.app.debug
FAILED=0

check() {  # check <what> <want: yes|no> <dump-file>
  local what=$1 want=$2 file=$3 got out line app
  # Read it the way focused_is_app reads it: the first mCurrentFocus and the first
  # mFocusedApp out of the dump. A test that only asked whether the package appeared
  # anywhere would pass on the very bug this is here for.
  out=$(bash "$FILTER" < "$file")
  line=$(printf '%s\n' "$out" | grep -m1 "mCurrentFocus")
  app=$(printf '%s\n' "$out" | grep -m1 "mFocusedApp")
  if printf '%s%s' "$line" "$app" | grep -q "$PKG"; then got=yes; else got=no; fi
  if [ "$got" != "$want" ]; then
    echo "FOCUS PARSE TEST FAILED: $what said $got, expected $want"
    sed 's/^/    /' "$file"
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
echo "focus parse test passed: 3 of 3 dumps, 3 of 3 packages"
