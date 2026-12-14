#!/usr/bin/env bash
# Seed a KFiles server with files that are really the type their names claim, so a
# screenshot of the desktop client shows something honest. The audit that earned this
# rule wrote /dev/urandom into files named .pdf: the preview showed noise, the browser
# said it could not load the document, and the finding looked like a server bug.
#
# Usage: scripts/desktop-audit-seed.sh [server] [password] [folder]
#   server    default http://127.0.0.1:8899
#   password  the server's password, or KFILES_PASSWORD
#   folder    remote folder to put them in, default /audit
set -euo pipefail

SERVER="${1:-http://127.0.0.1:8899}"
PASSWORD="${2:-${KFILES_PASSWORD:-}}"
FOLDER="${3:-/audit}"
COOKIE="$(mktemp)"
WORK="$(mktemp -d)"
trap 'rm -f "$COOKIE"; rm -rf "$WORK"' EXIT

if [ -z "$PASSWORD" ]; then
  echo "desktop-audit-seed: give the server password as the second argument or KFILES_PASSWORD" >&2
  exit 2
fi

curl -fsS -c "$COOKIE" -X POST -H 'content-type: application/json' \
  -d "$(printf '{"password":"%s"}' "$PASSWORD")" "$SERVER/api/auth/login" >/dev/null

# A real PDF: header, one page, one text run, a real xref table and trailer.
python3 - "$WORK/report.pdf" <<'PY'
import sys
CONTENT = b"BT /F1 18 Tf 24 96 Td (KFiles audit report) Tj ET"

def build():
    objs = [
        b"<< /Type /Catalog /Pages 2 0 R >>",
        b"<< /Type /Pages /Kids [3 0 R] /Count 1 >>",
        b"<< /Type /Page /Parent 2 0 R /MediaBox [0 0 300 144] /Contents 4 0 R /Resources << /Font << /F1 5 0 R >> >> >>",
        b"<< /Length %d >>\nstream\n%s\nendstream" % (len(CONTENT), CONTENT),
        b"<< /Type /Font /Subtype /Type1 /BaseFont /Helvetica >>",
    ]
    out = bytearray(b"%PDF-1.4\n")
    offsets = []
    for i, body in enumerate(objs, start=1):
        offsets.append(len(out))
        out += b"%d 0 obj\n" % i + body + b"\nendobj\n"
    xref = len(out)
    out += b"xref\n0 %d\n" % (len(objs) + 1)
    out += b"0000000000 65535 f \n"
    for off in offsets:
        out += b"%010d 00000 n \n" % off
    out += b"trailer\n<< /Size %d /Root 1 0 R >>\nstartxref\n%d\n%%%%EOF\n" % (len(objs) + 1, xref)
    return bytes(out)
open(sys.argv[1], "wb").write(build())
PY

# A real PNG: 96x96, four grey squares, written by zlib so the bytes are a valid image.
python3 - "$WORK/grid.png" <<'PY'
import sys, zlib, struct
w = h = 96
rows = b""
for y in range(h):
    rows += b"\x00"
    for x in range(w):
        v = 30 if ((x // 24) + (y // 24)) % 2 == 0 else 220
        rows += bytes((v, v, v))
def chunk(tag, data):
    return struct.pack(">I", len(data)) + tag + data + struct.pack(">I", zlib.crc32(tag + data) & 0xFFFFFFFF)
png = b"\x89PNG\r\n\x1a\n"
png += chunk(b"IHDR", struct.pack(">IIBBBBB", w, h, 8, 2, 0, 0, 0))
png += chunk(b"IDAT", zlib.compress(rows, 9))
png += chunk(b"IEND", b"")
open(sys.argv[1], "wb").write(png)
PY

# A real video, if ffmpeg is here: one second of a moving pattern, h264 in mp4.
if command -v ffmpeg >/dev/null 2>&1; then
  ffmpeg -loglevel error -f lavfi -i "testsrc=size=320x180:rate=15:duration=1" \
    -pix_fmt yuv420p -c:v libx264 "$WORK/clip.mp4" -y
fi

printf 'KFiles audit notes\n\nOne paragraph of real text, so a preview has something to show.\n' > "$WORK/notes.txt"
printf '{"audit": true, "files": 5}\n' > "$WORK/settings.json"
( cd "$WORK" && zip -q archive.zip notes.txt settings.json )

seed_one() {
  local file="$1" name="$2"
  local code
  code="$(curl -s -o /dev/null -w '%{http_code}' -b "$COOKIE" \
    -X POST --data-binary "@$file" -H "content-type: application/octet-stream" \
    "$SERVER/api/files/raw?path=$(python3 -c 'import sys,urllib.parse;print(urllib.parse.quote(sys.argv[1]))' "$FOLDER")&name=$name")"
  case "$code" in
    200|201) echo "  $name" ;;
    409) echo "  $name (already there)" ;;
    *) echo "  $name FAILED with HTTP $code" >&2; return 1 ;;
  esac
}

echo "seeding $SERVER$FOLDER with files that are what they claim:"
seed_one "$WORK/report.pdf" report.pdf
seed_one "$WORK/grid.png" grid.png
[ -f "$WORK/clip.mp4" ] && seed_one "$WORK/clip.mp4" clip.mp4
seed_one "$WORK/notes.txt" notes.txt
seed_one "$WORK/settings.json" settings.json
seed_one "$WORK/archive.zip" archive.zip
