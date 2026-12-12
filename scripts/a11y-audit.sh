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
C=$(curl -s -i -X POST -H 'content-type: application/json' -d '{"password":"a11ypass"}' $B/api/auth/login \
  | awk 'tolower($1)=="set-cookie:"{print $2}' | cut -d';' -f1)
for n in invoice-2026.pdf notes.txt contract.pdf photo-sunset.jpg roof-photo.jpg; do
  head -c 40000 /dev/urandom > "/tmp/a11y-$n"
  curl -s -o /dev/null -b "$C" -X POST "$B/api/files/raw?path=/&name=$n" --data-binary "@/tmp/a11y-$n"
done
head -c 2000 /dev/urandom > /tmp/a11y-inside.bin
curl -s -o /dev/null -b "$C" -X POST "$B/api/files/raw?path=%2Fproj&name=inside.txt" --data-binary "@/tmp/a11y-inside.bin"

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

node scripts/a11y-audit.mjs "$B$page" "$C" "$out"
rc=$?
kill $CHROME 2>/dev/null || true
kill $SRV 2>/dev/null || true
exit $rc
