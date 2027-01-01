#!/usr/bin/env bash
# Install an old build, install a new one over the top, and require what a person's phone
# must keep: the pairing, the files, a first start on the list, and no crash.
#
#   scripts/android-upgrade-check.sh previous <old.apk> [package]
#   scripts/android-upgrade-check.sh new <new.apk> [package] [marker-file]
#   scripts/android-upgrade-check.sh run <old.apk> <new.apk> [package] [marker-file]
#
# `previous` and `new` are the two halves, so a harness can photograph the screen between
# them; `run` does both, which is what a release job wants.
#
# It assumes a KFiles server on http://127.0.0.1:8787 with KFILES_PASSWORD=benchpass and at
# least one file in its root. The evidence harness already has that running; the release job
# starts it and seeds the marker file itself. The app reaches the server at 10.0.2.2:8787.
#
# What this can and cannot say. It installs a real old build and a real new build over it, so
# the storage, the preferences and the defaults move exactly as they do on a phone. It does
# not check a signature: `adb install -r` refuses a package whose signing key changed, so a
# release-over-release run gets that for free from the install itself, while a debug-over-
# debug run only proves the app's own state survives.
set -uo pipefail
cd "$(dirname "$0")/.." || exit 1

OUT="${RUNNER_TEMP:-/tmp}/shots"
mkdir -p "$OUT"
BASE=http://127.0.0.1:8787

fail() { echo "UPGRADE CHECK FAILED: $*"; exit 1; }

dump() {
  adb shell rm -f /sdcard/ui.xml >/dev/null 2>&1 || true
  adb shell uiautomator dump /sdcard/ui.xml >/dev/null 2>&1 || true
  adb shell cat /sdcard/ui.xml 2>/dev/null > "$OUT/ui-upgrade.xml" || true
}

wait_text() {
  local want=$1 tries=${2:-15} i
  for ((i = 0; i < tries; i++)); do
    dump
    grep -qF "$want" "$OUT/ui-upgrade.xml" && return 0
    sleep 1
  done
  return 1
}

# Which build is actually installed. The two frames of an upgrade are byte-identical on purpose -
# the screen is what must not change - so the picture cannot say which build drew it. The
# versionCode cannot either, in the instrumented workflow: neither build passes -PkfVersion, so
# both are the default 14, and run 53114827795 printed "before=14 after=14" and went red on it.
# The bytes can. This reads the installed APK back off the device and hashes it, so the check can
# say that the file on the phone is the file it installed - and fail when it cannot read it back
# rather than assume.
installed_apk_sha() {
  local pkg=$1 path
  path=$(adb shell pm path "$pkg" 2>/dev/null | head -1 | sed 's/^package://' | tr -d '\r')
  [ -n "$path" ] || return 1
  adb pull "$path" "$OUT/installed-$pkg.apk" >/dev/null 2>&1 || return 1
  sha256sum "$OUT/installed-$pkg.apk" | cut -d' ' -f1
}

# The versionCode is still printed: it is what a person sees in Settings, and on a release build
# it does move. It is not what decides the check.
installed_version() {
  adb shell dumpsys package "$1" 2>/dev/null | grep -m1 versionCode | sed 's/.*versionCode=//; s/ .*//' | tr -d '\r'
}

start_app() {
  adb shell am force-stop "$1" >/dev/null 2>&1 || true
  sleep 1
  adb shell am start -W -n "$1/com.kokofiles.app.MainActivity" >/dev/null 2>&1 || true
  sleep 4
}

install_apk() {
  local apk=$1 mode=$2
  if [ ! -f "$apk" ]; then
    fail "no APK at $apk"
  fi
  if ! adb install $mode "$apk" > "$OUT/upgrade-install.txt" 2>&1; then
    fail "adb install $mode $apk said: $(tail -3 "$OUT/upgrade-install.txt" | tr '\n' ' ')"
  fi
  grep -q '^Success' "$OUT/upgrade-install.txt" || {
    fail "adb install $mode $apk did not report Success: $(tail -3 "$OUT/upgrade-install.txt" | tr '\n' ' ')"
  }
}

# The old build, from nothing: uninstalled first, so this is an install a person would have
# made from the release page rather than an upgrade of an upgrade.
phase_previous() {
  local apk=$1 pkg=$2
  adb uninstall "$pkg" >/dev/null 2>&1 || true
  install_apk "$apk" ""
  start_app "$pkg"
  PAIR_PKG="$pkg" bash scripts/android-pair.sh > "$OUT/upgrade-pair.txt" 2>&1 || {
    fail "could not pair the old build, so there is no state to carry over: $(tail -3 "$OUT/upgrade-pair.txt" | tr '\n' ' ')"
  }
  start_app "$pkg"
  wait_text "Name" 15 || fail "the old build never showed the Files list after pairing; its dump says: $(grep -o 'text="[^"]*"' "$OUT/ui-upgrade.xml" | head -6 | tr '\n' ' ')"
  sha256sum "$apk" | cut -d' ' -f1 > "$OUT/upgrade-previous.sha"
  local onphone
  onphone=$(installed_apk_sha "$pkg") || onphone=""
  [ -n "$onphone" ] || fail "could not read the installed APK back from the device, so this cannot say that the old build is the one that was installed"
  [ "$onphone" = "$(cat "$OUT/upgrade-previous.sha")" ] \
    || fail "the APK on the phone is not the old build this check installed ($onphone vs $(cat "$OUT/upgrade-previous.sha"))"
  echo "upgrade: the old build is installed ($onphone) and paired, showing the list"
}

# The new build over the top of the old one, with nothing cleared in between.
phase_new() {
  local apk=$1 pkg=$2 marker=${3:-budget-2026.csv}
  local before after
  before=$(installed_version "$pkg")
  adb logcat -b crash -c >/dev/null 2>&1 || true
  install_apk "$apk" "-r"
  after=$(installed_version "$pkg")
  echo "upgrade: versionCode before=$before after=$after (for the record: the instrumented build stamps no version, so this is the same number on both, which is why it does not decide the check)"
  # The file on the phone must be the file this check just installed. That is the identity the
  # frames cannot carry, and it holds for the dry run too, which installs one file twice.
  local want got
  want=$(sha256sum "$apk" | cut -d' ' -f1)
  got=$(installed_apk_sha "$pkg") || got=""
  [ -n "$got" ] || fail "could not read the installed APK back from the device, so this cannot say which build is on the phone"
  [ "$got" = "$want" ] || fail "the APK on the phone is not the one this check installed ($got vs $want), so the screen that follows may be the old build"
  echo "upgrade: the new build is installed ($got)"
  start_app "$pkg"
  wait_text "Name" 20 || fail "the new build never showed the Files list after the upgrade; its dump says: $(grep -o 'text="[^"]*"' "$OUT/ui-upgrade.xml" | head -8 | tr '\n' ' ')"
  grep -qF "$marker" "$OUT/ui-upgrade.xml" \
    || fail "the files are gone after the upgrade: \"$marker\" is not on the list"
  if grep -qF 'Connect server' "$OUT/ui-upgrade.xml"; then
    fail "the app asks to be paired again after the upgrade: the install took its data with it"
  fi
  grep -qF 'content-desc="Switch to grid"' "$OUT/ui-upgrade.xml" \
    || fail "the first start after the upgrade is not the list, so the stored view mode did not survive or did not default"
  adb logcat -b crash -d > "$OUT/crash-upgrade.txt" 2>/dev/null || true
  if grep -q "$pkg" "$OUT/crash-upgrade.txt" 2>/dev/null; then
    echo "the crash buffer says why the app left:"
    tail -6 "$OUT/crash-upgrade.txt" | sed 's/^/    /'
    fail "the app crashed on the first start after the upgrade"
  fi
  echo "UPGRADE CHECK OK: $pkg kept its pairing and its files across an install over the top, came up on the list, and logged no crash"
}

case "${1:-}" in
  previous)
    [ $# -ge 2 ] || { echo "usage: $0 previous <old.apk> [package]" >&2; exit 1; }
    phase_previous "$2" "${3:-com.kokofiles.app.debug}"
    ;;
  new)
    [ $# -ge 2 ] || { echo "usage: $0 new <new.apk> [package] [marker-file]" >&2; exit 1; }
    phase_new "$2" "${3:-com.kokofiles.app.debug}" "${4:-budget-2026.csv}"
    ;;
  run)
    [ $# -ge 3 ] || { echo "usage: $0 run <old.apk> <new.apk> [package] [marker-file]" >&2; exit 1; }
    phase_previous "$2" "${4:-com.kokofiles.app.debug}"
    phase_new "$3" "${4:-com.kokofiles.app.debug}" "${5:-budget-2026.csv}"
    ;;
  *)
    echo "usage: $0 previous <old.apk> [package] | new <new.apk> [package] [marker] | run <old.apk> <new.apk> [package] [marker]" >&2
    exit 1
    ;;
esac
