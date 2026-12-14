#!/usr/bin/env bash
# Measure the web client against a server holding a known set of files.
#
#   bash scripts/contrast-sweep/run.sh contrast scripts/contrast-sweep/spec-contrast.json /tmp/after
#   bash scripts/contrast-sweep/run.sh capture  scripts/contrast-sweep/spec-nav.json      /tmp/nav
#   bash scripts/contrast-sweep/run.sh capture  scripts/contrast-sweep/spec-zoom.json     /tmp/zoom
#
# `contrast` measures every visible piece of text from the pixels that were painted and
# prints the ratio table (needs python3 with Pillow). `capture` screenshots each page and
# records geometry, horizontal overflow, the rendered phone nav and painted colours, for
# the zoom and layout findings. Both need bun, a headless Chrome on this machine, curl and
# jq. The server and the browser are seeded from scratch each run and killed at the end,
# so nothing is left behind and nothing outside /tmp is touched.
set -u
cd "$(dirname "$0")/../.."
export PATH="$HOME/.bun/bin:$PATH"
MODE=${1:-contrast}
SPEC=${2:-scripts/contrast-sweep/spec-contrast.json}
OUT=${3:-/tmp/kfiles-measure-$MODE}
B=http://127.0.0.1:8910

pkill -f "server/src/index.ts" 2>/dev/null || true
pkill -f "remote-debugging-port=9223" 2>/dev/null || true
sleep 1
rm -rf /tmp/wa-data /tmp/wa-chrome; mkdir -p /tmp/wa-data "$OUT"
KFILES_DATA_DIR=/tmp/wa-data KFILES_PASSWORD=wapass KFILES_SERVER_PORT=8910 \
  bun run server/src/index.ts > /tmp/wa-server.log 2>&1 &
SRV=$!
for i in $(seq 1 40); do
  [ "$(curl -s -o /dev/null -w '%{http_code}' $B/api/health)" = "200" ] && break
  sleep 0.5
done
C=$(curl -s -i -X POST -H 'content-type: application/json' -d '{"password":"wapass"}' $B/api/auth/login \
  | awk 'tolower($1)=="set-cookie:"{print $2}' | cut -d';' -f1)

python3 - <<'PY'

from PIL import Image
Image.new("RGB", (1200, 800), (120, 140, 160)).save("/tmp/wa-photo-sunset.jpg", quality=85)
Image.new("RGB", (900, 600), (80, 90, 70)).save("/tmp/wa-roof-photo.jpg", quality=85)
PY
put() { # localfile  vpath  name
  curl -s -o /dev/null -b "$C" -X POST "$B/api/files/raw?path=$(printf %s "$2" | jq -sRr @uri)&name=$(printf %s "$3" | jq -sRr @uri)" --data-binary "@$1"
}
head -c 60000 /dev/urandom > /tmp/wa-invoice.pdf
head -c 900 /dev/urandom > /tmp/wa-notes.txt
head -c 120000 /dev/urandom > /tmp/wa-contract.pdf
head -c 3000 /dev/urandom > /tmp/wa-long.pdf
put /tmp/wa-invoice.pdf / "invoice-2026-final-v3-approved.pdf"
put /tmp/wa-notes.txt / "notes.txt"
put /tmp/wa-photo-sunset.jpg / "photo-sunset.jpg"
put /tmp/wa-roof-photo.jpg / "roof-photo.jpg"
put /tmp/wa-contract.pdf / "contract-signed.pdf"
put /tmp/wa-long.pdf / "a-file-with-an-extremely-long-name-that-keeps-going-until-it-has-to-be-truncated-somewhere.pdf"
curl -s -o /dev/null -b "$C" -X POST -H 'content-type: application/json' -d '{"path":"/","name":"proj"}' "$B/api/folders"
curl -s -o /dev/null -b "$C" -X POST -H 'content-type: application/json' -d '{"path":"/","name":"empty"}' "$B/api/folders"
head -c 1200 /dev/urandom > /tmp/wa-inside.txt
put /tmp/wa-inside.txt /proj "inside.txt"

FID=$(curl -s -b "$C" "$B/api/files?path=/" | jq -r '.files[0].id')
FID2=$(curl -s -b "$C" "$B/api/files?path=/" | jq -r '.files[1].id')
SHARE=$(curl -s -b "$C" -X POST -H 'content-type: application/json' -d "{\"file_id\":\"$FID\",\"expires_hours\":168}" "$B/api/shares" | jq -r '.share.slug')
curl -s -o /dev/null -b "$C" -X POST -H 'content-type: application/json' -d "{\"file_id\":\"$FID2\",\"password\":\"sesame\",\"expires_hours\":24}" "$B/api/shares"
curl -s -o /dev/null -b "$C" -X POST -H 'content-type: application/json' -d "{\"file_id\":\"$FID\",\"expires_hours\":720}" "$B/api/shares"
curl -s -o /dev/null -b "$C" -X POST -H 'content-type: application/json' \
  -d '{"name":"Telegram bot","path":"/bot-uploads","max_bytes":52428800,"expires_hours":720}' "$B/api/webhooks/tokens"
curl -s -o /dev/null -b "$C" -X POST -H 'content-type: application/json' \
  -d '{"name":"Backup bot","url":"https://example.com/kfiles","events":["*"]}' "$B/api/webhooks/endpoints"
TID=$(curl -s -b "$C" "$B/api/files?path=/" | jq -r '.files[3].id')
curl -s -o /dev/null -b "$C" -X DELETE "$B/api/files/$TID"
echo "seeded; share $SHARE"

google-chrome --headless=new --remote-debugging-port=9223 --no-sandbox --disable-gpu \
  --user-data-dir=/tmp/wa-chrome about:blank > /tmp/wa-chrome.log 2>&1 &
CHROME=$!
for i in $(seq 1 40); do
  curl -s http://127.0.0.1:9223/json/version > /dev/null && break
  sleep 0.5
done

sed -e "s|__SHARE__|$SHARE|g" "$SPEC" > /tmp/wa-spec.json
case "$MODE" in
  contrast) node scripts/contrast-sweep/contrast.mjs "$B" "$C" "$OUT" /tmp/wa-spec.json; rc=$?
            [ $rc -eq 0 ] && python3 scripts/contrast-sweep/contrast.py "$OUT/contrast.json" ;;
  capture)  node scripts/contrast-sweep/capture.mjs "$B" "$C" "$OUT" /tmp/wa-spec.json; rc=$? ;;
  bundle)   node scripts/contrast-sweep/bundle.mjs "$B" "$C" "$OUT"; rc=$? ;;
  *) echo "unknown mode: $MODE (contrast or capture)"; rc=2 ;;
esac
kill $CHROME 2>/dev/null || true
kill $SRV 2>/dev/null || true
echo "$MODE exit $rc  (shots in $OUT)"
