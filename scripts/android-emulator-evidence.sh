#!/usr/bin/env bash
# Runs on the emulator inside the instrumented workflow. Each line of an
# emulator-runner script gets its own shell, so this lives in a file and is
# called once.
#
# Installs the debug APK, times a cold start, taps through the four tabs taking a
# screenshot of each, reads the jank counter after a scroll, dumps memory, and
# finally runs the instrumented tests. Evidence first, tests last, so a red test
# cannot cost the numbers.
set -x

export PATH="$HOME/.bun/bin:$PATH"

# A real KFiles server for the app to talk to. Started here rather than in an
# earlier step, because a background process does not survive the end of a step.
DATA="${RUNNER_TEMP:-/tmp}/kfiles-data"
KFILES_DATA="$DATA" KFILES_PASSWORD=benchpass KFILES_PORT=8787 \
  nohup bun run server/src/index.ts > "${RUNNER_TEMP:-/tmp}/kfiles.log" 2>&1 &
SERVER=$!
for i in $(seq 1 40); do curl -sf -o /dev/null http://127.0.0.1:8787/api/health && break; sleep 1; done
curl -sf http://127.0.0.1:8787/api/health && echo " <- the emulator reaches this at 10.0.2.2:8787"

PKG=com.kokofiles.app.debug
ACTIVITY=com.kokofiles.app.MainActivity
OUT="${RUNNER_TEMP:-/tmp}/shots"
mkdir -p "$OUT"

adb install -r android/app/build/outputs/apk/debug/app-debug.apk

adb shell am force-stop "$PKG"
sleep 2
adb shell am start -W -n "$PKG/$ACTIVITY" | tee "$OUT/cold-start.txt"
sleep 3

size=$(adb shell wm size | sed 's/.*: //')
w=${size%x*}
h=${size#*x}
y=$((h - 60))

# pair first, so the tab screenshots show the app's screens and not the form
bash scripts/android-pair.sh || echo "pairing failed, screenshots will show the connect screen"

adb exec-out screencap -p > "$OUT/1-files.png"
i=1
for name in 2-transfers 3-links 4-settings; do
  i=$((i + 1))
  x=$(( w * (2 * i - 1) / 8 ))
  adb shell input tap "$x" "$y"
  sleep 2
  adb exec-out screencap -p > "$OUT/$name.png"
done

# back to Files, then scroll it and read the frame stats
adb shell input tap $((w / 8)) "$y"
sleep 2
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
