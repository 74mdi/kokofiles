#!/usr/bin/env bash
# A dump is evidence about the app only when it names the app, and a lookup that cannot name
# the screen has to say unknown rather than infer a state from something being absent.
#
# Run 52676323911 is why this exists: the harness asked whether the grid toggle was on screen
# while the launcher's app drawer was showing, read the missing toggle as "already in list
# view", and then hunted a column header on the launcher. Absence is not a state.
#
#   bash scripts/android-dump-attribution-test.sh
set -u
tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT
LAUNCHER=com.google.android.apps.nexuslauncher
APP=com.kokofiles.app.debug
printf '%s\n' "<?xml version='1.0' encoding='UTF-8' standalone='yes' ?>" \
  "<hierarchy rotation=\"0\"><node class=\"android.widget.FrameLayout\" package=\"$LAUNCHER\" text=\"\" content-desc=\"\" bounds=\"[0,0][1080,2400]\"><node class=\"android.widget.TextView\" package=\"$LAUNCHER\" text=\"Files\" content-desc=\"Files\" bounds=\"[540,1040][781,1355]\" /></node></hierarchy>" > "$tmp/launcher.xml"
printf '%s\n' "<?xml version='1.0' encoding='UTF-8' standalone='yes' ?>" \
  "<hierarchy rotation=\"0\"><node class=\"android.widget.FrameLayout\" package=\"$APP\" text=\"\" content-desc=\"\" bounds=\"[0,0][1080,2400]\"><node class=\"android.widget.TextView\" package=\"$APP\" text=\"Files\" content-desc=\"Files\" bounds=\"[53,240][173,327]\" /></node></hierarchy>" > "$tmp/app.xml"
fail=0
say() { echo "dump attribution test: $*"; fail=1; }

# The instrument itself: another app's dump must not pass for this app's, and this app's must.
if bash scripts/android-dump-is-app.sh "$tmp/launcher.xml" "$APP" >/dev/null 2>&1; then
  say "a launcher dump passed as the app"
fi
if ! bash scripts/android-dump-is-app.sh "$tmp/app.xml" "$APP" >/dev/null 2>&1; then
  say "the app's own dump did not pass as the app"
fi

# And the lookups have to use it. A lookup that reads a dump without asking whose it is can
# read a launcher screen as an app state, which is the failure this whole file is about.
h=scripts/android-emulator-evidence.sh
grep -q 'dump_app "\$OUT/ui-tabs.xml"' "$h" || say "tap_label reads a dump without identifying the app"
grep -q 'dump_app "\$OUT/ui-desc.xml"' "$h" || say "tap_desc reads a dump without identifying the app"
grep -q 'dumps/tab-' "$h" || say "tap_label keeps no dump of its own, so the next lookup overwrites its evidence"
grep -q 'dumps/desc-' "$h" || say "tap_desc keeps no dump of its own, so the next lookup overwrites its evidence"
# A lookup that finds another window in front has to bring the app back and say so, not read
# the launcher as an app state: run 52690796717 tapped a control in the app and found the
# launcher three seconds later, with no crash in logcat.
grep -q 'bringing the app back' "$h" || say "dump_app reads a screen that is not the app without bringing the app back"
# The view-mode helper reads the screen too. It lives only on the sort branch, so this assertion
# applies where the helper exists and stays out of the way where it does not.
if grep -q '^ensure_list_view()' "$h"; then
  grep -q 'dump_app "\$OUT/ui-view.xml"' "$h" || say "ensure_list_view reads a dump without identifying the app"
fi

# When a lookup cannot name the screen it has to say why: whether the process is alive, which
# activity is resumed, and what the crash buffer holds.
grep -q 'process: ' "$h" || say "dump_app does not report whether the app process is alive"
grep -q 'mResumedActivity' "$h" || say "dump_app does not report which activity is resumed"
grep -q 'crash buffer' "$h" || say "dump_app does not read the crash buffer"

if [ "$fail" -eq 0 ]; then echo "dump attribution test: 10 passed"; else exit 1; fi
