#!/usr/bin/env bash
# A first sign-in must reach the listing, and the page must not carry a sentence about a
# request that failed before it.
#
# Real input, not synthetic: the password is typed into the window and Sign in is clicked.
# The check is the list's own position - a failure sentence is written in the middle of
# the page, which pushes the table down - so it needs no OCR and no cooperation from the
# client. It fails on 0.1.85, where signing in drew the rows and left the sentence from the
# request that had gone out before it still standing over them.
#
#   KFILES_TEST_PASSWORD=... DISPLAY=:98 desktop/scripts/sign-in-first-run.sh BINARY FRAME
set -uo pipefail
BIN=${1:?usage: sign-in-first-run.sh <binary> <frame.png>}
OUT=${2:?usage: sign-in-first-run.sh <binary> <frame.png>}
: "${KFILES_TEST_PASSWORD:?set KFILES_TEST_PASSWORD to the test password first}"
export DISPLAY=${DISPLAY:-:98}

S="$HOME/.config/kfiles/session.json"
[ -e "$S" ] && mv "$S" "$S.probe-backup"
kill -9 $(pgrep -x kfiles-desktop) 2>/dev/null
sleep 1

"$BIN" >/tmp/sign-in-first-run.log 2>&1 &
sleep 8
W=$(xdotool search --name KFiles | head -1)
if [ -z "$W" ]; then echo "FAIL no KFiles window on $DISPLAY"; exit 1; fi
xdotool mousemove --window "$W" 400 364 click 1; sleep 0.4
xdotool type --window "$W" --delay 50 "$KFILES_TEST_PASSWORD"; sleep 0.5
xdotool mousemove --window "$W" 400 426 click 1; sleep 5
xwd -silent -id "$W" -out "$OUT.xwd"

rc=0
python3 - "$OUT.xwd" <<'PYCHECK' || rc=$?
import struct, sys

# Read the window's pixels from its own XWD header: no OCR, no cooperation from the
# client, no second opinion about what colour the page is.
d = open(sys.argv[1], "rb").read()
(hsize, _ver, _fmt, _depth, w, h, _xoff, order, _bunit, _bbitorder, _bpad, bpp,
 _bpl, _vclass, rm, gm, bm, _bprgb, _cmapent, ncolors) = struct.unpack(">25I", d[:100])[:20]
off = hsize + ncolors * 12
if bpp != 32:
    print(f"FAIL this frame is {bpp} bits a pixel; the check reads 32")
    sys.exit(1)
row_bytes = w * 4
endian = "<" if order == 0 else ">"


def lum(v):
    def part(mask):
        if not mask:
            return 0
        shift = (mask & -mask).bit_length() - 1
        bits = bin(mask).count("1")
        return ((v & mask) >> shift) >> max(0, bits - 8)
    return (part(rm) * 299 + part(gm) * 587 + part(bm) * 114) // 1000


# The table card is lighter than the page behind it, so its top edge is the first row that
# is card all the way across. A sentence written above the list moves that edge down.
top = None
for y in range(140, h - 60):
    base = off + y * row_bytes
    vals = [lum(struct.unpack(endian + "I", d[base + x * 4: base + x * 4 + 4])[0])
            for x in range(120, 690, 4)]
    if sum(1 for v in vals if v >= 22) / len(vals) > 0.9:
        top = y
        break
if top is None:
    print("FAIL no list on the page after signing in")
    sys.exit(1)
# The edge alone is a proxy: it moves for a banner as readily as for a sentence. So the
# band between the search row and the list is read too, and any text drawn in it fails -
# which is what the sentence is, wherever the edge happens to fall.
ink = 0
for y in range(130, top):
    base = off + y * row_bytes
    for x in range(120, 690, 2):
        if lum(struct.unpack(endian + "I", d[base + x * 4: base + x * 4 + 4])[0]) > 110:
            ink += 1
if ink > 200:
    print(f"FAIL {ink} pixels of text are drawn above the list (rows {130}..{top}): "
          "that is a sentence left by a request made before the sign-in")
    sys.exit(1)
if top >= 300:
    print(f"FAIL the list starts at y={top}: something is written above it, which is a "
          "sentence from a request made before the sign-in")
    sys.exit(1)
print(f"ok   the list starts at y={top} and no text is drawn above it")
PYCHECK

kill -9 $(pgrep -x kfiles-desktop) 2>/dev/null
[ -e "$S.probe-backup" ] && mv "$S.probe-backup" "$S"
exit $rc
