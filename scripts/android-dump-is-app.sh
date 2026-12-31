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
if [ "$mode" = "--screen" ]; then
  # What the dump looks like, for a message a person has to read. --names answers "whose
  # package is this", which is a different question: run 52625136260 asked it for a screen name
  # and got "com.kokofiles.app.debug", which told nobody which screen it was.
  dump=${2:?usage: android-dump-is-app.sh --screen <dump.xml>}
  pkg=$(grep -o 'package="[^"]*"' "$dump" 2>/dev/null | sort -u | sed 's/^package="//; s/"$//' | tr '\n' ' ')
  words=$(grep -o 'text="[^"]*"' "$dump" 2>/dev/null | sed 's/^text="//; s/"$//' \
    | grep -v '^$' | awk '!seen[$0]++' | head -6 | tr '\n' '|' | sed 's/|$//')
  echo "${pkg:-no package} words: ${words:-none}"
  exit 0
fi
if [ "$mode" = "--names" ]; then
  dump=${2:?usage: android-dump-is-app.sh --names <dump.xml>}
  grep -o 'package="[^"]*"' "$dump" | sort -u | sed 's/^package="//; s/"$//'
  exit 0
fi
dump=${1:?usage: android-dump-is-app.sh <dump.xml> <package>}
pkg=${2:?usage: android-dump-is-app.sh <dump.xml> <package>}
[ -s "$dump" ] || exit 1
grep -o 'package="[^"]*"' "$dump" | sort -u | sed 's/^package="//; s/"$//' | grep -qx "$pkg"
