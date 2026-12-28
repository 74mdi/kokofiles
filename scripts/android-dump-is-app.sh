#!/usr/bin/env bash
# Which app a uiautomator dump came from.
#
# Every node in a dump carries the package of the window it belongs to, so the dump answers
# for itself. The harness used to ask dumpsys for the focus instead, and the window manager
# lags behind the screen: run 52310170456 came back with 21 screens "not in front" and every
# frame of it was the app, so a run of real evidence was thrown away on the strength of a
# second query about a different moment.
#
#   android-dump-is-app.sh <dump.xml> <package>   exit 0 when the dump is that app
#   android-dump-is-app.sh --names <dump.xml>     the packages the dump names
mode=$1
if [ "$mode" = "--names" ]; then
  dump=${2:?usage: android-dump-is-app.sh --names <dump.xml>}
  grep -o 'package="[^"]*"' "$dump" | sort -u | sed 's/^package="//; s/"$//'
  exit 0
fi
dump=${1:?usage: android-dump-is-app.sh <dump.xml> <package>}
pkg=${2:?usage: android-dump-is-app.sh <dump.xml> <package>}
[ -s "$dump" ] || exit 1
grep -o 'package="[^"]*"' "$dump" | sort -u | sed 's/^package="//; s/"$//' | grep -qx "$pkg"
