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
if [ "$(curl -s -o /dev/null -w '%{http_code}' $B/api/health)" != "200" ]; then
  echo "the server did not come up; last lines of /tmp/wa-server.log:" >&2
  tail -20 /tmp/wa-server.log >&2
  exit 1
fi
C=$(curl -s -i -X POST -H 'content-type: application/json' -d '{"password":"wapass"}' $B/api/auth/login \
  | awk 'tolower($1)=="set-cookie:"{print $2}' | cut -d';' -f1)

python3 - <<'PY'

from PIL import Image
Image.new("RGB", (1200, 800), (120, 140, 160)).save("/tmp/wa-photo-sunset.jpg", quality=85)
Image.new("RGB", (900, 600), (80, 90, 70)).save("/tmp/wa-roof-photo.jpg", quality=85)

# Every seeded file is a real file of the type its name claims. The same generator is
# scripts/contrast-sweep/fixtures.py, used by scripts/a11y-audit.sh; this block keeps the wa-
# names the screenshots and docs already quote, so the two sets do not collide in /tmp. The seed used to write
# /dev/urandom into every .pdf and .txt, so the library held files that were only named
# like a type: the PDF preview handed Chromium noise and the viewer correctly said it
# could not load the document, and the text preview showed replacement characters. A
# preview, a download and the zip are worth testing only against the real thing.
def write_pdf(path, lines):
    content = ("BT /F1 12 Tf 18 TL 40 790 Td\n" + "".join("(%s) Tj T*\n" % l for l in lines) + "ET\n").encode("latin-1")
    objs = [
        b"<< /Type /Catalog /Pages 2 0 R >>",
        b"<< /Type /Pages /Kids [3 0 R] /Count 1 >>",
        b"<< /Type /Page /Parent 2 0 R /MediaBox [0 0 595 842] /Resources << /Font << /F1 5 0 R >> >> /Contents 4 0 R >>",
        b"<< /Length " + str(len(content)).encode() + b" >>\nstream\n" + content + b"endstream",
        b"<< /Type /Font /Subtype /Type1 /BaseFont /Helvetica >>",
    ]
    out = bytearray(b"%PDF-1.4\n")
    offsets = []
    for i, body in enumerate(objs, 1):
        offsets.append(len(out))
        out += str(i).encode() + b" 0 obj\n" + body + b"\nendobj\n"
    xref = len(out)
    out += b"xref\n0 " + str(len(objs) + 1).encode() + b"\n0000000000 65535 f \n"
    for off in offsets:
        out += ("%010d 00000 n \n" % off).encode()
    out += b"trailer\n<< /Size " + str(len(objs) + 1).encode() + b" /Root 1 0 R >>\nstartxref\n" + str(xref).encode() + b"\n%%EOF\n"
    open(path, "wb").write(bytes(out))

write_pdf("/tmp/wa-invoice.pdf", [
    "Invoice 2026-114", "Koko Studio", "", "Design retainer, November      2 400.00",
    "Hosting, one year                180.00", "", "Total due                      2 580.00",
])
write_pdf("/tmp/wa-contract.pdf", [
    "Service agreement", "", "1. Scope", "The supplier delivers the work described in schedule A.",
    "", "2. Term", "Twelve months from the date of signature.", "",
    "3. Payment", "Thirty days from the date of each invoice.",
])
write_pdf("/tmp/wa-long.pdf", ["A file whose name is longer than the card that holds it."])
open("/tmp/wa-notes.txt", "w").write("Shopping\n- coffee beans\n- olive oil\n- printer paper\n\nCall the plumber about the kitchen tap.\n")
open("/tmp/wa-inside.txt", "w").write("Everything in this folder belongs to the studio project.\n")
PY
put() { # localfile  vpath  name
  local code
  code=$(curl -s -o /dev/null -w '%{http_code}' -b "$C" -X POST "$B/api/files/raw?path=$(printf %s "$2" | jq -sRr @uri)&name=$(printf %s "$3" | jq -sRr @uri)" --data-binary "@$1")
  if [ "$code" != "201" ]; then
    echo "seed failed: $3 was not stored (HTTP $code)" >&2
    exit 1
  fi
}

# A seed step that failed used to be invisible: the status went to /dev/null and the run went
# on to photograph a library it had not built.
post() { # path  json  what
  local code
  code=$(curl -s -o /dev/null -w '%{http_code}' -b "$C" -X POST -H 'content-type: application/json' -d "$2" "$B$1")
  case "$code" in
    200|201) return 0 ;;
    *) echo "seed failed: $3 answered HTTP $code" >&2; exit 1 ;;
  esac
}
put /tmp/wa-invoice.pdf / "invoice-2026-final-v3-approved.pdf"
put /tmp/wa-notes.txt / "notes.txt"
put /tmp/wa-photo-sunset.jpg / "photo-sunset.jpg"
put /tmp/wa-roof-photo.jpg / "roof-photo.jpg"
put /tmp/wa-contract.pdf / "contract-signed.pdf"
put /tmp/wa-long.pdf / "a-file-with-an-extremely-long-name-that-keeps-going-until-it-has-to-be-truncated-somewhere.pdf"
post /api/folders '{"path":"/","name":"proj"}' "the proj folder"
post /api/folders '{"path":"/","name":"empty"}' "the empty folder"
put /tmp/wa-inside.txt /proj "inside.txt"

FID=$(curl -s -b "$C" "$B/api/files?path=/" | jq -r '.files[0].id')
FID2=$(curl -s -b "$C" "$B/api/files?path=/" | jq -r '.files[1].id')
SHARE=$(curl -s -b "$C" -X POST -H 'content-type: application/json' -d "{\"file_id\":\"$FID\",\"expires_hours\":168}" "$B/api/shares" | jq -r '.share.slug')
curl -s -o /dev/null -b "$C" -X POST -H 'content-type: application/json' -d "{\"file_id\":\"$FID2\",\"password\":\"sesame\",\"expires_hours\":24}" "$B/api/shares"
curl -s -o /dev/null -b "$C" -X POST -H 'content-type: application/json' -d "{\"file_id\":\"$FID\",\"expires_hours\":720}" "$B/api/shares"
post /api/webhooks/tokens '{"name":"Telegram bot","path":"/bot-uploads","max_bytes":52428800,"expires_hours":720}' "the webhook token"
post /api/webhooks/endpoints '{"name":"Backup bot","url":"https://example.com/kfiles","events":["*"]}' "the webhook endpoint"
TID=$(curl -s -b "$C" "$B/api/files?path=/" | jq -r '.files[3].id')
curl -s -o /dev/null -b "$C" -X DELETE "$B/api/files/$TID"
# What the run is about to photograph is checked against what it meant to build.
SEEDED=$(curl -s -b "$C" "$B/api/files?path=/" | jq -r '.files | length')
if [ "$SEEDED" != "5" ]; then
  echo "seed check failed: the library holds $SEEDED files, the run expects 5" >&2
  exit 1
fi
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
  # Two captures of the same build, then the same spec again, so a pixel diff can tell a
  # style change from a page that shows a fresh pairing code or share slug on every load.
  samediff) mkdir -p "$OUT/before" "$OUT/after" "$OUT/control"
            node scripts/contrast-sweep/capture.mjs "$B" "$C" "$OUT/before" /tmp/wa-spec.json || exit 1
            node scripts/contrast-sweep/capture.mjs "$B" "$C" "$OUT/after" /tmp/wa-spec.json || exit 1
            node scripts/contrast-sweep/capture.mjs "$B" "$C" "$OUT/control" /tmp/wa-spec.json || exit 1
            python3 scripts/contrast-sweep/samediff.py "$OUT/before" "$OUT/after" "$OUT/control"; rc=$? ;;
  *) echo "unknown mode: $MODE (contrast, capture, bundle or samediff)"; rc=2 ;;
esac
kill $CHROME 2>/dev/null || true
kill $SRV 2>/dev/null || true
echo "$MODE exit $rc  (shots in $OUT)"
# The mode's own status is the script's status. Without this the harness printed "exit 1" and
# returned 0, so a caller could not tell a failed measurement from a clean one.
exit $rc
