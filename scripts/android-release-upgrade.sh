#!/usr/bin/env bash
# The release path's upgrade check. Starts a KFiles server with one file in it, then hands
# the previous release's APK and the APK this workflow just signed to the shared check, which
# installs the old build, pairs it, and installs the new build over the top with nothing
# cleared.
#
#   PREVIOUS_APK=... NEW_APK=... scripts/android-release-upgrade.sh
#
# The signature half is free here and is the reason this runs in the release path at all:
# the previous APK is signed with the release key and so is the new one, so `adb install -r`
# refuses the build if the key changed. That is a check a debug-over-debug run cannot make.
set -uo pipefail
cd "$(dirname "$0")/.." || exit 1

PREV="${PREVIOUS_APK:?no PREVIOUS_APK: the previous release APK is what this installs first}"
NEW="${NEW_APK:?no NEW_APK: the build this workflow signed is what goes over it}"
PKG=${RELEASE_PKG:-com.kokofiles.app}
MARKER=${MARKER:-budget-2026.csv}
TMP=${RUNNER_TEMP:-/tmp}
DATA="$TMP/kfiles-upgrade-data"
LOG="$TMP/kfiles-upgrade.log"
mkdir -p "$DATA"

echo "upgrade: installing $PREV, then $NEW over it, for $PKG"

KFILES_SERVER_DATA_DIR="$DATA" KFILES_PASSWORD=benchpass KFILES_SERVER_PORT=8787 \
  nohup bun run server/src/index.ts > "$LOG" 2>&1 &
for _ in $(seq 1 40); do
  curl -sf -o /dev/null http://127.0.0.1:8787/api/health && break
  sleep 1
done
if ! curl -sf -o /dev/null http://127.0.0.1:8787/api/health; then
  echo "the server never answered on 8787, so there is nothing to pair against:"
  tail -8 "$LOG" 2>/dev/null | sed 's/^/    /'
  exit 1
fi

COOKIE=$(curl -s -i -X POST -H 'content-type: application/json' -d '{"password":"benchpass"}' \
  http://127.0.0.1:8787/api/auth/login | awk 'tolower($1)=="set-cookie:"{print $2}' | cut -d';' -f1)
printf 'month,amount\n2026-01,1200\n' > "/tmp/$MARKER"
if ! curl -sf -b "$COOKIE" -X POST --data-binary "@/tmp/$MARKER" \
    "http://127.0.0.1:8787/api/files/raw?path=/&name=$MARKER" >/dev/null; then
  echo "could not seed $MARKER on the server, so the check would have nothing to look for"
  exit 1
fi

bash scripts/android-upgrade-check.sh run "$PREV" "$NEW" "$PKG" "$MARKER"
