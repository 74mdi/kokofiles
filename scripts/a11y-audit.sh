#!/usr/bin/env bash
# Measure the web client at a phone width: hit targets, accessible names, focus ring.
#
#   bash scripts/a11y-audit.sh            # Files at 360 px
#   bash scripts/a11y-audit.sh /shares    # another screen
#
# It starts its own server and its own headless Chrome, so it needs nothing running.
# The numbers are the evidence: elements smaller than 44 px on the short side, elements
# with no accessible name, and what the focused control actually draws after a real Tab
# press rather than a scripted focus().
set -u
cd "$(dirname "$0")/.."
export PATH="$HOME/.bun/bin:$PATH"
B=http://127.0.0.1:8900
page=${1:-/}
out=${2:-/tmp/a11y.png}

pkill -f "server/src/index.ts" 2>/dev/null || true
pkill -f "remote-debugging-port=9222" 2>/dev/null || true
sleep 1
rm -rf /tmp/a11y-data /tmp/a11y-chrome; mkdir -p /tmp/a11y-data
KFILES_DATA_DIR=/tmp/a11y-data KFILES_PASSWORD=a11ypass KFILES_SERVER_PORT=8900 \
  bun run server/src/index.ts > /tmp/a11y-server.log 2>&1 &
SRV=$!
for i in $(seq 1 40); do
  [ "$(curl -s -o /dev/null -w '%{http_code}' $B/api/health)" = "200" ] && break
  sleep 0.5
done
if [ "$(curl -s -o /dev/null -w '%{http_code}' $B/api/health)" != "200" ]; then
  echo "the server did not come up; last lines of /tmp/a11y-server.log:" >&2
  tail -20 /tmp/a11y-server.log >&2
  exit 1
fi
C=$(curl -s -i -X POST -H 'content-type: application/json' -d '{"password":"a11ypass"}' $B/api/auth/login \
  | awk 'tolower($1)=="set-cookie:"{print $2}' | cut -d';' -f1)
# Real files of the type they claim, from the same generator the capture harness uses: a
# measurement against files named .pdf that are noise is a measurement of nothing.
python3 scripts/contrast-sweep/fixtures.py /tmp/a11y-fixtures >/dev/null || exit 1
put() { # localfile  path  name
  local code
  code=$(curl -s -o /dev/null -w '%{http_code}' -b "$C" -X POST "$B/api/files/raw?path=$2&name=$3" --data-binary "@$1")
  if [ "$code" != "201" ]; then
    echo "seed failed: $3 was not stored (HTTP $code)" >&2
    exit 1
  fi
}
for n in invoice-2026.pdf notes.txt contract.pdf photo-sunset.jpg roof-photo.jpg; do
  put "/tmp/a11y-fixtures/$n" / "$n"
done
put /tmp/a11y-fixtures/inside.txt %2Fproj inside.txt

# KF_DESIGN=trove audits the other design. The tokens are the same keys, so the same
# numbers should come out; that is the point of checking rather than assuming.
if [ -n "${KF_DESIGN:-}" ]; then
  curl -s -o /dev/null -b "$C" -X PATCH -H 'content-type: application/json' \
    -d "{\"design\":\"$KF_DESIGN\"}" "$B/api/settings"
  echo "design set to $KF_DESIGN"
fi

google-chrome --headless=new --remote-debugging-port=9222 --no-sandbox --disable-gpu \
  --user-data-dir=/tmp/a11y-chrome about:blank > /tmp/a11y-chrome.log 2>&1 &
CHROME=$!
for i in $(seq 1 40); do
  curl -s http://127.0.0.1:9222/json/version > /dev/null && break
  sleep 0.5
done

# A fourth argument is passed through: "self-test" injects one unnamed control and one
# 30 px target so the audit's refusal can be seen, which is the only way to know the
# eight passes verify-local counts are capable of failing.
node scripts/a11y-audit.mjs "$B$page" "$C" "$out" "${3:-}"
rc=$?
kill $CHROME 2>/dev/null || true
kill $SRV 2>/dev/null || true
exit $rc
