#!/usr/bin/env bash
# Runs on the emulator inside the instrumented workflow. Each line of an
# emulator-runner script gets its own shell, so this lives in a file and is
# called once.
#
# Starts a real KFiles server, seeds it, installs the debug APK, pairs the app,
# times a cold start, taps through the four tabs taking a screenshot of each,
# reads the jank counter after a scroll, dumps memory, and finally runs the
# instrumented tests. Evidence first, tests last, so a red test cannot cost the
# numbers.
set -x

export PATH="$HOME/.bun/bin:$PATH"

DATA="${RUNNER_TEMP:-/tmp}/kfiles-data"
# The names the server reads: KFILES_DATA and KFILES_PORT are not among them, so before
# this the run quietly used the default data directory and the default port.
KFILES_SERVER_DATA_DIR="$DATA" KFILES_PASSWORD=benchpass KFILES_SERVER_PORT=8787 \
  nohup bun run server/src/index.ts > "${RUNNER_TEMP:-/tmp}/kfiles.log" 2>&1 &
SERVER=$!
for i in $(seq 1 40); do curl -sf -o /dev/null http://127.0.0.1:8787/api/health && break; sleep 1; done
curl -sf http://127.0.0.1:8787/api/health && echo " <- the emulator reaches this at 10.0.2.2:8787"
# The evidence server makes thumbnails with ffmpeg. Without it every image answers 503, and
# a 503 on a good image is indistinguishable from a 503 on a broken one - the probe would be
# measuring the missing tool, not the app, and could not prove anything either way. So the
# run stops here instead of producing numbers that mean nothing.
if ! command -v ffmpeg >/dev/null 2>&1; then
  echo "FFMPEG MISSING: the thumbnail path cannot be measured on this machine, stopping before any capture"
  exit 1
fi

# The frames are read with a hand-written PNG decoder in scripts/android-frame-check.py, and a
# decoder that gets a channel or a filter wrong shifts every picture it reports on: the desktop
# client spent weeks describing a monochrome app as having a blue accent for exactly this. The
# selftest builds pictures whose values are known and reads them back through the same code, so
# a run that cannot decode honestly stops here instead of producing frames nobody can vouch for.
if ! python3 scripts/android-frame-check.py selftest; then
  echo "FRAME DECODER FAILED: this run cannot vouch for the colour in its own frames, stopping before any capture"
  exit 1
fi

# And the rectangle check's own test, for the same reason and one more: its findings were
# being thrown away by a pipe, so a check that found seven things on one run reported none.
if ! bash scripts/android-rect-check-test.sh; then
  echo "RECT CHECK FAILED: the rectangle check cannot fail on a screen it should, stopping before any capture"
  exit 1
fi

# And the nav-shape check, which is what tells a bottom bar from a left rail: the six labels
# are the same words in both, so only where they sit can answer it.
if ! bash scripts/android-nav-shape-test.sh; then
  echo "NAV SHAPE CHECK FAILED: the bar/rail check cannot tell the two shapes apart, stopping before any capture"
  exit 1
fi

# And the label-fit check. A destination's name that does not fit its column is drawn with an
# ellipsis, and every other check in this run stays green: the label is a text node, in a
# column, in the right order, and the dump still carries the whole word. At 200% text a fixed
# 88dp rail drew "Webh...", "Conne..." and "Settin..." and nothing said so. The width is the
# only tell, so the check has to be able to read it and to refuse a dump it cannot.
if ! bash scripts/android-nav-fit-test.sh; then
  echo "NAV FIT CHECK FAILED: the label-fit check cannot fail on a rail that clips a name, stopping before any capture"
  exit 1
fi

# And the dump-attribution check. A lookup that reads a screen without asking whose it is can
# take the launcher for the app and read a missing control as a state the app is already in:
# that is how the sort step in run 52676323911 went looking for a column header on the app
# drawer. The check proves the instrument tells the two apart and that the lookups use it.
if ! bash scripts/android-dump-attribution-test.sh; then
  echo "DUMP ATTRIBUTION CHECK FAILED: a lookup can read another app's screen as the app's, stopping before any capture"
  exit 1
fi

seed_server() {
# a little content, so the app's screens show files and folders
COOKIE=$(curl -s -i -X POST -H 'content-type: application/json' -d '{"password":"benchpass"}' \
  http://127.0.0.1:8787/api/auth/login | awk 'tolower($1)=="set-cookie:"{print $2}' | cut -d';' -f1)
# The same files, names and sizes the site's evidence harness seeds, so a beside
# pair compares the two clients rather than two different folders.
printf '# Design notes\n\nInk is the default. Trove is the second design.\n' > /tmp/design-notes.md
printf 'month,amount\n2026-01,1200\n' > /tmp/budget-2026.csv
head -c 90000 /dev/urandom > /tmp/receipt-0042.pdf
# A real image. The viewer was "proven" for as long as this was 240 KB of random bytes
# under a .jpg name: the app had nothing to decode, and the capture of a blank screen was
# counted as verified. The server takes the mime from the extension and the decoder reads
# the bytes, so a real PNG under this name is what the viewer draws.
python3 - > /tmp/photo-of-the-roof.jpg <<'PYIMG'
import struct, sys, zlib
w, h = 480, 320
raw = bytearray()
for y in range(h):
    raw.append(0)
    for x in range(w):
        raw += bytes((x * 255 // w, y * 255 // h, 140))

def chunk(tag, data):
    return struct.pack(">I", len(data)) + tag + data + struct.pack(">I", zlib.crc32(tag + data) & 0xFFFFFFFF)

png = b"\x89PNG\r\n\x1a\n"
png += chunk(b"IHDR", struct.pack(">IIBBBBB", w, h, 8, 2, 0, 0, 0))
png += chunk(b"IDAT", zlib.compress(bytes(raw), 9))
png += chunk(b"IEND", b"")
sys.stdout.buffer.write(png)
PYIMG
# The text viewer was only ever given a four-word file. A 5 MB log is the case that
# made it read and lay out five million characters, and an empty file is the case it
# drew nothing for; both are seeded so a run has to answer for them.
python3 - > /tmp/server.log <<'PYLOG'
import sys
line = "2026-12-28T08:00:00Z INFO  backup  uploaded /storage/emulated/0/DCIM/Camera/IMG_0001.jpg 3.1 MB in 0.42s\n"
n = 0
buf = []
while n < 5 * 1024 * 1024:
    buf.append(line)
    n += len(line)
sys.stdout.write("".join(buf))
PYLOG
: > /tmp/notes-empty.txt
for f in design-notes.md budget-2026.csv receipt-0042.pdf real-doc.pdf truncated-photo.png photo-of-the-roof.jpg server.log; do
  curl -s -b "$COOKIE" -X POST --data-binary "@/tmp/$f" "http://127.0.0.1:8787/api/files/raw?path=/&name=$f" >/dev/null
done
# A zero-byte body is refused by the raw endpoint ("Empty body."), and the seed said nothing
# about it: the empty-file step then failed to find a row that was never there, and the run
# reported it as a screen that could not be opened. The multipart path takes a zero-byte part.
curl -s -b "$COOKIE" -X POST -F "file=@/tmp/notes-empty.txt" \
  "http://127.0.0.1:8787/api/files/raw?path=/&name=notes-empty.txt" >/dev/null
# Every seeded name is read back, because a seed that silently did not happen is a screen the
# sweep then blames on the app.
# An image the server cannot make a thumbnail of, on purpose: random bytes under a .jpg
# name. Without one, "the row shows an icon" is equally consistent with the fallback having
# worked and with the picture never having been asked for.
# A real PDF, two pages, built here with a correct cross-reference table: the viewer draws
# pages itself now, and "the app can preview a PDF" needs a PDF that is one. The seeded
# receipt-0042.pdf is 90 KB of random bytes and stays that way, as the file the renderer has
# to refuse.
python3 - > /tmp/real-doc.pdf <<'PYPDF'
import sys

# A page of colour blocks, not one flat rectangle: the frame check counts distinct colours to
# tell a drawn page from an empty area, and a page with two solid blocks has three colours in
# it, which is the same picture an empty screen makes.
def blocks(seed):
    out = []
    for i in range(60):
        r = ((seed * 37 + i * 61) % 200 + 40) / 255
        g = ((seed * 91 + i * 29) % 200 + 40) / 255
        b = ((seed * 53 + i * 17) % 200 + 40) / 255
        x = 40 + (i % 6) * 78
        y = 30 + (i // 6) * 46
        out.append((round(r, 3), round(g, 3), round(b, 3), x, y))
    return out

pages = [blocks(1), blocks(2)]
objs = []
def add(body):
    objs.append(body if isinstance(body, bytes) else body.encode("latin-1"))
    return len(objs)

catalog = add("")            # 1, filled in below
page_tree = add("")          # 2
kids = []
for rects in pages:
    ops = []
    for (r, g, b, x, y) in rects:
        ops.append(f"{r} {g} {b} rg {x} {y} 80 60 re f")
    body = "\n".join(ops)
    content = add(f"<< /Length {len(body)} >>\nstream\n{body}\nendstream")
    kids.append(add(f"<< /Type /Page /Parent 2 0 R /MediaBox [0 0 520 620] "
                    f"/Contents {content} 0 R >>"))
objs[catalog - 1] = b"<< /Type /Catalog /Pages 2 0 R >>"
objs[page_tree - 1] = ("<< /Type /Pages /Kids [" +
                       " ".join(f"{k} 0 R" for k in kids) +
                       f"] /Count {len(kids)} >>").encode("latin-1")
out = bytearray(b"%PDF-1.4\n")
offsets = [0]
for i, body in enumerate(objs, start=1):
    offsets.append(len(out))
    out += f"{i} 0 obj\n".encode("latin-1") + body + b"\nendobj\n"
xref = len(out)
out += f"xref\n0 {len(objs) + 1}\n".encode("latin-1")
out += b"0000000000 65535 f \n"
for off in offsets[1:]:
    out += f"{off:010d} 00000 n \n".encode("latin-1")
out += (f"trailer\n<< /Size {len(objs) + 1} /Root 1 0 R >>\nstartxref\n{xref}\n%%EOF\n").encode("latin-1")
sys.stdout.buffer.write(bytes(out))
PYPDF
# A document long enough that opening it is a visible wait: 300 pages of 600 blocks each is
# about 7 MB, so the viewer has to say what it is doing between the tap and the first drawn
# page, and it has to hold one page rather than three hundred. Both are claims a frame and a
# page counter can settle, and neither was reachable with a two-page fixture.
python3 - > /tmp/long-doc.pdf <<'PYLONG'
import sys

def blocks(seed):
    out = []
    for i in range(600):
        r = ((seed * 37 + i * 61) % 200 + 40) / 255
        g = ((seed * 91 + i * 29) % 200 + 40) / 255
        b = ((seed * 53 + i * 17) % 200 + 40) / 255
        x = 20 + (i % 20) * 24
        y = 20 + ((i // 20) % 25) * 24
        out.append((round(r, 3), round(g, 3), round(b, 3), x, y))
    return out

objs = []
def add(body):
    objs.append(body if isinstance(body, bytes) else body.encode("latin-1"))
    return len(objs)

catalog = add("")
page_tree = add("")
kids = []
for n in range(300):
    body = "\n".join(f"{r} {g} {b} rg {x} {y} 20 20 re f" for (r, g, b, x, y) in blocks(n + 1))
    content = add(f"<< /Length {len(body)} >>\nstream\n{body}\nendstream")
    kids.append(add(f"<< /Type /Page /Parent 2 0 R /MediaBox [0 0 520 620] "
                    f"/Contents {content} 0 R >>"))
objs[catalog - 1] = b"<< /Type /Catalog /Pages 2 0 R >>"
objs[page_tree - 1] = ("<< /Type /Pages /Kids [" +
                       " ".join(f"{k} 0 R" for k in kids) +
                       f"] /Count {len(kids)} >>").encode("latin-1")
out = bytearray(b"%PDF-1.4\n")
offsets = [0]
for i, body in enumerate(objs, start=1):
    offsets.append(len(out))
    out += f"{i} 0 obj\n".encode("latin-1") + body + b"\nendobj\n"
xref = len(out)
out += f"xref\n0 {len(objs) + 1}\n".encode("latin-1")
out += b"0000000000 65535 f \n"
for off in offsets[1:]:
    out += f"{off:010d} 00000 n \n".encode("latin-1")
out += (f"trailer\n<< /Size {len(objs) + 1} /Root 1 0 R >>\nstartxref\n{xref}\n%%EOF\n").encode("latin-1")
sys.stdout.buffer.write(bytes(out))
PYLONG
# A document big enough that opening it is a wait a person can see: 30 pages of 24,000 blocks
# is about 26 MB, so the copy into the cache takes long enough that "Opening big-doc.pdf" is on
# screen for a second rather than for a frame. The 300-page fixture answers the paging and memory
# questions; this one answers the wait. Without it the sentence was a race the harness lost three
# runs in a row (52969240519, 52980414331: the page was already drawn at the first dump).
python3 - > /tmp/big-doc.pdf <<'PYBIG'
import sys

objs = []
def add(body):
    objs.append(body if isinstance(body, bytes) else body.encode("latin-1"))
    return len(objs)

catalog = add("")
page_tree = add("")
kids = []
for n in range(30):
    rows = []
    for i in range(24000):
        r = ((n * 37 + i * 61) % 200 + 40) / 255
        g = ((n * 91 + i * 29) % 200 + 40) / 255
        b = ((n * 53 + i * 17) % 200 + 40) / 255
        x = 10 + (i % 40) * 12
        y = 10 + ((i // 40) % 30) * 20
        rows.append(f"{round(r, 3)} {round(g, 3)} {round(b, 3)} rg {x} {y} 10 18 re f")
    body = "\n".join(rows)
    content = add(f"<< /Length {len(body)} >>\nstream\n{body}\nendstream")
    kids.append(add(f"<< /Type /Page /Parent 2 0 R /MediaBox [0 0 520 620] "
                    f"/Contents {content} 0 R >>"))
objs[catalog - 1] = b"<< /Type /Catalog /Pages 2 0 R >>"
objs[page_tree - 1] = ("<< /Type /Pages /Kids [" +
                       " ".join(f"{k} 0 R" for k in kids) +
                       f"] /Count {len(kids)} >>").encode("latin-1")
out = bytearray(b"%PDF-1.4\n")
offsets = [0]
for i, body in enumerate(objs, start=1):
    offsets.append(len(out))
    out += f"{i} 0 obj\n".encode("latin-1") + body + b"\nendobj\n"
xref = len(out)
out += f"xref\n0 {len(objs) + 1}\n".encode("latin-1")
out += b"0000000000 65535 f \n"
for off in offsets[1:]:
    out += f"{off:010d} 00000 n \n".encode("latin-1")
out += (f"trailer\n<< /Size {len(objs) + 1} /Root 1 0 R >>\nstartxref\n{xref}\n%%EOF\n").encode("latin-1")
sys.stdout.buffer.write(bytes(out))
PYBIG
ls -l /tmp/big-doc.pdf | sed 's/^/    /'
# A real image format that is cut short: the bytes say PNG, the decoder refuses it, and that
# is the one sentence of the viewer's three that no fixture had ever produced.
head -c 120 /tmp/photo-of-the-roof.jpg > /tmp/truncated-photo.png
head -c 40000 /dev/urandom > /tmp/photo-of-the-roof-broken.jpg
curl -s -b "$COOKIE" -X POST --data-binary "@/tmp/photo-of-the-roof-broken.jpg" "http://127.0.0.1:8787/api/files/raw?path=/&name=photo-of-the-roof-broken.jpg" >/dev/null
for d in Archive Receipts; do
  curl -s -b "$COOKIE" -X POST -H 'content-type: application/json' -d "{\"path\":\"/\",\"name\":\"$d\"}" http://127.0.0.1:8787/api/folders >/dev/null
done
# The two files the PDF and decode sentences need. They are in the root, and the steps reach
# them through the app's own search box rather than by scrolling to a row: a step that depends
# on where a row sits breaks the next time a fixture is added, which is what happened twice.
curl -s -b "$COOKIE" -X POST --data-binary "@/tmp/real-doc.pdf" "http://127.0.0.1:8787/api/files/raw?path=/&name=real-doc.pdf" >/dev/null
curl -s -b "$COOKIE" -X POST --data-binary "@/tmp/truncated-photo.png" "http://127.0.0.1:8787/api/files/raw?path=/&name=truncated-photo.png" >/dev/null
curl -s -b "$COOKIE" -X POST --data-binary "@/tmp/long-doc.pdf" "http://127.0.0.1:8787/api/files/raw?path=/&name=long-doc.pdf" >/dev/null
curl -s -b "$COOKIE" -X POST --data-binary "@/tmp/big-doc.pdf" "http://127.0.0.1:8787/api/files/raw?path=/&name=big-doc.pdf" >/dev/null
# one share, so the Shares screen has a row to show instead of only an empty state
FILE_ID=$(curl -s -b "$COOKIE" "http://127.0.0.1:8787/api/files?path=/" \
  | python3 -c "import json,sys; d=json.load(sys.stdin); print(next((f['id'] for f in d.get('files', []) if f['name']=='budget-2026.csv'), ''))")
if [ -n "$FILE_ID" ]; then
  curl -s -b "$COOKIE" -X POST -H 'content-type: application/json' \
    -d "{\"file_id\":\"$FILE_ID\",\"expires_hours\":24}" http://127.0.0.1:8787/api/shares >/dev/null
  echo "seeded one share for budget-2026.csv"
else
  echo "no budget-2026.csv id, Shares will only show its empty state"
fi
# One more copy of the real photo, for the retry proof and nothing else: the sweep trashes it
# while its viewer is open, so the next fetch is a 404, then restores it so the retry after
# that can succeed. It is named to sort last, because a row added above the two image rows
# would push one of them out of the frame that has to show both.
curl -s -b "$COOKIE" -X POST --data-binary "@/tmp/photo-of-the-roof.jpg" \
  "http://127.0.0.1:8787/api/files/raw?path=/&name=zz-photo-retry.jpg" >/dev/null
echo "seeded the site's four files, two folders and one share"
# Why an image row has or has not got a picture, measured rather than guessed: the thumb
# route, asked with the session cookie the way the app asks with its token, and whether
# ffmpeg is on this machine at all.
PHOTO_ID=$(curl -s -b "$COOKIE" "http://127.0.0.1:8787/api/files?path=/" \
  | python3 -c "import json,sys; d=json.load(sys.stdin); print(next((f['id'] for f in d.get('files', []) if f['name']=='photo-of-the-roof.jpg'), ''))")
BROKEN_ID=$(curl -s -b "$COOKIE" "http://127.0.0.1:8787/api/files?path=/" \
  | python3 -c "import json,sys; d=json.load(sys.stdin); print(next((f['id'] for f in d.get('files', []) if f['name']=='photo-of-the-roof-broken.jpg'), ''))")
RETRY_ID=$(curl -s -b "$COOKIE" "http://127.0.0.1:8787/api/files?path=/" \
  | python3 -c "import json,sys; d=json.load(sys.stdin); print(next((f['id'] for f in d.get('files', []) if f['name']=='zz-photo-retry.jpg'), ''))")
if [ -z "$RETRY_ID" ]; then
  echo "SEED FAILED: zz-photo-retry.jpg was not seeded, so the viewer's retry cannot be proven"
  SEED_FAIL=$((SEED_FAIL + 1))
fi
echo "ffmpeg: $(command -v ffmpeg || echo missing)"
if [ -n "$PHOTO_ID" ]; then
  echo "thumb probe [good image]: $(curl -s -o /tmp/thumb-good -w '%{http_code} %{size_download}B' -b "$COOKIE" "http://127.0.0.1:8787/api/files/$PHOTO_ID/thumb")"
fi
if [ -n "$BROKEN_ID" ]; then
  echo "thumb probe [broken image]: $(curl -s -o /tmp/thumb-broken -w '%{http_code} %{size_download}B' -b "$COOKIE" "http://127.0.0.1:8787/api/files/$BROKEN_ID/thumb")"
fi
# Every seeded name read back, after every upload rather than between them: this check used
# to sit above the broken image's upload, so it reported that file missing on a run where the
# upload had not been attempted yet.
SEED_MISSING=""
for f in design-notes.md budget-2026.csv receipt-0042.pdf photo-of-the-roof.jpg photo-of-the-roof-broken.jpg server.log notes-empty.txt; do
  if ! curl -s -b "$COOKIE" "http://127.0.0.1:8787/api/files?path=/" | grep -q "\"$f\""; then
    SEED_MISSING="$SEED_MISSING $f"
  fi
done
if [ -n "$SEED_MISSING" ]; then
  echo "SEED FAILED: the server does not have$SEED_MISSING"
  SEED_FAIL=$((SEED_FAIL + 1))
else
  echo "seeded and read back seven files, including a zero-byte one and one image that cannot be decoded, plus the copy the retry proof trashes"
fi
}

PKG=com.kokofiles.app.debug
# 1 runs the deliberate negative control for the remembered-view step: clear the app's data and
# require the step to go red. A check that has only ever fired on a harness condition can pass on a
# build with no feature at all, so the control is not optional.
REMEMBER_CONTROL=1
ACTIVITY=com.kokofiles.app.MainActivity
OUT="${RUNNER_TEMP:-/tmp}/shots"
mkdir -p "$OUT"

adb install -r android/app/build/outputs/apk/debug/app-debug.apk

# The server says at startup when it cannot make thumbnails; that line belongs in the log a
# person reads after the run, not only in the server's own output.
grep -a "thumbnails off" "${RUNNER_TEMP:-/tmp}/kfiles.log" || echo "server did not report thumbnails off"

# A software-rendered emulator under load throws "System UI isn't responding"
# over the app, which then eats every tap and every uiautomator dump.
adb shell settings put global hide_error_dialogs 1
adb shell settings put global window_animation_scale 0
adb shell settings put global transition_animation_scale 0
adb shell settings put global animator_duration_scale 0

adb shell am force-stop "$PKG"
sleep 2
adb shell am start -W -n "$PKG/$ACTIVITY" | tee "$OUT/cold-start.txt"
sleep 4

# pair, so the tab screenshots show the app's screens
# Without a pairing every capture below is the Connect screen, which proves
# nothing about the screens, so stop here and let the run go red with the reason.
bash scripts/android-pair.sh || { echo "PAIRING FAILED - stopping before the captures would all be the Connect screen"; exit 1; }
sleep 2

# The phone's version of dropping a file onto the app is the share sheet. This
# fires the intent a gallery would fire, with a real content:// URI from the app's
# own provider, and then asks the server whether the file arrived.
share_test() {
  local name=shared-from-another-app.txt cookie i
  cookie=$(curl -s -i -X POST -H 'content-type: application/json' -d '{"password":"benchpass"}' \
    http://127.0.0.1:8787/api/auth/login | awk 'tolower($1)=="set-cookie:"{print $2}' | cut -d';' -f1)
  printf 'shared from another app\n' > /tmp/shared-file.txt
  adb shell "run-as $PKG mkdir -p files/share" >/dev/null 2>&1 || true
  adb shell "run-as $PKG sh -c 'cat > files/share/$name'" < /tmp/shared-file.txt
  echo "share file on device: $(adb shell "run-as $PKG ls -l files/share/$name" 2>&1 | tr -d '\r')"
  echo "am start says: $(adb shell am start -a android.intent.action.SEND -t text/plain \
    --eu android.intent.extra.STREAM "content://$PKG.fileprovider/share/$name" \
    --grant-read-uri-permission -n "$PKG/com.kokofiles.app.MainActivity" 2>&1 | tr -d '\r' | head -3)"
  for i in $(seq 1 15); do
    if curl -s -b "$cookie" "http://127.0.0.1:8787/api/files?path=/" | grep -q "$name"; then
      echo "SHARE UPLOADED: $name arrived through a share intent"
      adb logcat -d -s KFiles:* > "$OUT/share-logcat.txt" 2>/dev/null || true
      return 0
    fi
    sleep 2
  done
  echo "SHARE FAILED: $name never reached the server"
  adb logcat -d -s AndroidRuntime:E KFiles:* > "$OUT/share-logcat.txt" 2>/dev/null || true
  adb exec-out screencap -p > "$OUT/share-attempt.png" || true
  return 1
}



# Tabs by label, not by a guessed y: the bottom bar sits well above h-60 and a
# tap in the gesture area changes nothing.
tap_label() {
  TAPN=$(( ${TAPN:-0} + 1 ))
  local why
  if ! why=$(dump_app "$OUT/ui-tabs.xml" "the screen for $1"); then
    echo "no tab labelled $1 - $why"
    return 1
  fi
  mkdir -p "$OUT/dumps" && cp "$OUT/ui-tabs.xml" "$OUT/dumps/tab-$TAPN.xml" 2>/dev/null || true
  local xy
  xy=$(python3 - "$OUT/ui-tabs.xml" "$1" <<'PY'
import re, sys
xml = open(sys.argv[1]).read()
want = sys.argv[2]
for tag in re.findall(r'<node[^>]*>', xml):
    m = re.search(r'text="([^"]*)"', tag)
    if not m or m.group(1).strip() != want:
        continue
    b = re.search(r'bounds="\[(\d+),(\d+)\]\[(\d+),(\d+)\]"', tag)
    if not b:
        continue
    x1, y1, x2, y2 = map(int, b.groups())
    print((x1 + x2) // 2, (y1 + y2) // 2)
    break
PY
)
  if [ -z "$xy" ]; then echo "no tab labelled $1"; return 1; fi
  adb shell input tap $xy
}

# wait_text and capture belong above their first use: they used to be defined
# further down, which made every earlier call a command-not-found and let a
# splash screen be written as if it were the Files list.
# A row that sits below the fold cannot be tapped: uiautomator dumps only what is
# composed on screen. Settings is taller than the screen, so Backups was never
# found and the capture after it photographed Settings again. Swipe until it is
# there, then tap.
scroll_to_label() {
  local label=$1 tries=${2:-4} i size w h
  size=$(adb shell wm size | sed 's/.*: //')
  w=${size%x*}
  h=${size#*x}
  for ((i = 0; i < tries; i++)); do
    if tap_label "$label"; then return 0; fi
    adb shell input swipe $((w / 2)) $((h * 4 / 5)) $((w / 2)) $((h * 2 / 5)) 300
    sleep 1
  done
  return 1
}

# The same, by content description. At 200% text and in the Trove design a row's name is
# drawn elided and the row is reached by "More about <name>" instead, which is the shape the
# image step has used since it was added.
scroll_to_desc() {
  local want=$1 tries=${2:-6} i size w h dir
  SCROLL_WHY=""
  size=$(adb shell wm size | sed 's/.*: //')
  w=${size%x*}; h=${size#*x}
  # Down first, then back up, for the same reason scroll_until_label does both: the row may be
  # above the fold, and one-way scrolling can never find it. Run 52605887276 lost the empty-file
  # frame, the two image rows and every step behind them because notes-empty.txt sat one row
  # above a list the previous step had scrolled to the bottom, and the failure read as a screen
  # that could not be opened.
  for dir in down up; do
    for ((i = 0; i < tries; i++)); do
      if tap_desc "$want"; then return 0; fi
      if [ "$dir" = down ]; then
        adb shell input swipe $((w / 2)) $((h * 4 / 5)) $((w / 2)) $((h * 2 / 5)) 300
      else
        adb shell input swipe $((w / 2)) $((h * 2 / 5)) $((w / 2)) $((h * 4 / 5)) 300
      fi
      sleep 1
    done
  done
  SCROLL_WHY="could not bring $want into view in $tries swipes each way"
  return 1
}

# Scroll until a label is on screen, without pressing it. scroll_to_label taps as its test,
# and every caller that taps afterwards was therefore double-tapping: run 52408133643 opened
# the storage sheet inside the scroll and then reported "could not open the storage row",
# because the second tap could not find the row the scroll had already opened. Same rule as
# scroll_until_desc, for text instead of a description.
scroll_until_label() {
  local want=$1 tries=${2:-6} i size w h dir
  SCROLL_WHY=""
  size=$(adb shell wm size | sed 's/.*: //')
  w=${size%x*}; h=${size#*x}
  # Down first, then back up. It used to swipe one way only and treat "not found" as "keep
  # going down", so a row above the fold could never be found and the failure read as a
  # missing element rather than a wrong direction: two runs lost the PDF frames to a row at
  # the top of a list that was already at the bottom (52512172947, 52521785579). Both
  # directions, bounded, and the message says which label it never saw.
  for dir in down up; do
    for ((i = 0; i < tries; i++)); do
      adb shell rm -f /sdcard/ui.xml >/dev/null 2>&1 || true
      adb shell uiautomator dump /sdcard/ui.xml >/dev/null 2>&1 || true
      adb shell cat /sdcard/ui.xml 2>/dev/null > "$OUT/ui-scroll.xml" || true
      if grep -qF "text=\"$want\"" "$OUT/ui-scroll.xml"; then return 0; fi
      if ! app_in_front "$OUT/ui-scroll.xml"; then
        SCROLL_WHY="the app was not in front while looking for $want, the screen was $(bash scripts/android-dump-is-app.sh --names "$OUT/ui-scroll.xml" | tr '\n' ' ')"
        echo "sweep: $SCROLL_WHY"
        return 1
      fi
      if [ "$dir" = down ]; then
        adb shell input swipe $((w / 2)) $((h * 4 / 5)) $((w / 2)) $((h * 2 / 5)) 300
      else
        adb shell input swipe $((w / 2)) $((h * 2 / 5)) $((w / 2)) $((h * 4 / 5)) 300
      fi
      sleep 1
    done
  done
  SCROLL_WHY="could not bring $want into view in $tries swipes each way"
  return 1
}

# Scroll until a control described like this is on screen, without pressing it. tap_desc
# finds and taps in one step, which is wrong when the point is to photograph the list that
# holds the row: run 52363197535 captured the row's facts sheet under the name of the list.
# Whether a dump came from the app. The dump answers for itself, which is why this asks the
# dump and not dumpsys window.
app_in_front() {
  bash scripts/android-dump-is-app.sh "$1" "$PKG" >/dev/null 2>&1
}

# A lookup that cannot name the screen has to say unknown. Run 52676323911 asked whether the
# list was in list view while the launcher's app drawer was on screen: the grid toggle was
# absent for a reason that proves nothing, the helper read that absence as "already in list
# view", and the sort step then hunted a column header on the launcher. Absence is not a state,
# so every lookup dumps, asks whose screen it is, asks again when the answer is not the app,
# and says which screen it saw when it still cannot name it. Each lookup also keeps its dump
# under a name of its own: one shared file per lookup overwrote the dump that would have
# explained the failure, and the artifact kept a later copy of it.
dump_names_app() {
  bash scripts/android-dump-is-app.sh "$1" "${2:-$PKG}" >/dev/null 2>&1
}

dump_app() {
  local file=$1 label=${2:-the screen} try
  for try in 1 2 3; do
    adb shell rm -f /sdcard/ui.xml >/dev/null 2>&1 || true
    adb shell uiautomator dump /sdcard/ui.xml >/dev/null 2>&1 || true
    adb shell cat /sdcard/ui.xml 2>/dev/null > "$file" || true
    dump_names_app "$file" && return 0
    # The app can lose the foreground between two steps. Run 52690796717 tapped a control in
    # the app, and three seconds later the launcher was in front with no crash, no ANR and no
    # low-memory kill in logcat; the sort step then read the launcher as the app. Bring it
    # back, say so, and ask again, rather than reading another window as an app state.
    if [ "$try" -lt 3 ]; then
      echo "not-in-front $label: the screen was $(bash scripts/android-dump-is-app.sh --screen "$file" 2>/dev/null), bringing the app back"
      adb shell am start -W -n "$PKG/com.kokofiles.app.MainActivity" >/dev/null 2>&1 || true
      sleep 2
    else
      sleep 1
    fi
  done
  # Say why, not just that. Runs 52690796717, 52697930919 and 52706317768 all lost the app at
  # the same step and none of them could say whether the process had died, the activity had
  # finished, or another window simply had focus. The app was displayed 51 times in one of
  # those runs and never once logged a crash, so the answer is in these three facts.
  local pid resumed
  pid=$(adb shell pidof "$PKG" 2>/dev/null | tr -d '\r')
  resumed=$(adb shell dumpsys activity activities 2>/dev/null | grep -m1 'mResumedActivity' | sed 's/^ *//')
  echo "UNKNOWN $label: the app is not in front, the screen was $(bash scripts/android-dump-is-app.sh --screen "$file" 2>/dev/null)"
  echo "  process: ${pid:-gone}; ${resumed:-no resumed activity reported}"
  adb shell logcat -d -b crash -t 5 2>/dev/null | sed 's/^/  crash buffer: /' || true
  return 1
}

# Back, but only with a look first and a look after. A Back pressed at the app root closes the
# app, and every step after it then runs on the launcher: that cost three steps in run
# 52372999102 and the Trove grid frame in run 52382618485, both from a single press. So no step
# presses Back raw any more. If a press does close the app, say so and bring it back, rather
# than letting the next step blame a row it cannot find.
press_back() {
  local what=${1:-back}
  adb shell rm -f /sdcard/ui.xml >/dev/null 2>&1 || true
  adb shell uiautomator dump /sdcard/ui.xml >/dev/null 2>&1 || true
  adb shell cat /sdcard/ui.xml 2>/dev/null > "$OUT/ui-pressback.xml" || true
  if ! app_in_front "$OUT/ui-pressback.xml"; then
    echo "back ($what): the app was not in front, so nothing was pressed"
    return 1
  fi
  adb shell input keyevent 4 >/dev/null 2>&1 || true
  sleep 1
  adb shell rm -f /sdcard/ui.xml >/dev/null 2>&1 || true
  adb shell uiautomator dump /sdcard/ui.xml >/dev/null 2>&1 || true
  adb shell cat /sdcard/ui.xml 2>/dev/null > "$OUT/ui-pressback.xml" || true
  if ! app_in_front "$OUT/ui-pressback.xml"; then
    echo "back ($what): that Back closed the app instead of closing a screen, bringing it back"
    adb logcat -b crash -d > "$OUT/crash-back-$what.txt" 2>/dev/null || true
    if [ -s "$OUT/crash-back-$what.txt" ]; then
      tail -6 "$OUT/crash-back-$what.txt" | sed 's/^/    /'
    fi
    adb shell am start -W -n "$PKG/com.kokofiles.app.MainActivity" >/dev/null 2>&1 || true
    sleep 4
    return 1
  fi
  return 0
}

# Coming back from a viewer or a sheet. The number of Backs is not fixed: the sheet is not
# always in the stack (the Trove design row opened the preview directly), so two blind Backs
# walked out of the app in run 52372999102 and the step after them scrolled the launcher for
# eight dumps and reported it as a row it could not find. Look before each press, and stop as
# soon as the list is in front.
# The Files list at its root, said rather than assumed: two of the PDF steps used to type into
# the search box and take the screen that came back as the list. Run 52888513790 typed the
# fixture's name, the list did not narrow, the row sat at the bottom edge, and the tap meant for
# its own control landed on the navigation bar: the app went to Shares and every step after it
# failed on a screen nobody had asked for.
list_at_root() {
  LIST_WHY=""
  back_to_list >/dev/null 2>&1 || true
  scroll_to_top >/dev/null 2>&1 || true
  adb shell rm -f /sdcard/ui.xml >/dev/null 2>&1 || true
  adb shell uiautomator dump /sdcard/ui.xml >/dev/null 2>&1 || true
  adb shell cat /sdcard/ui.xml 2>/dev/null > "$OUT/ui-root.xml" || true
  if ! app_in_front "$OUT/ui-root.xml"; then
    LIST_WHY="the app was not in front, the screen was $(bash scripts/android-dump-is-app.sh --names "$OUT/ui-root.xml" | tr '
' ' ')"
    return 1
  fi
  if grep -q 'content-desc="More about this link"' "$OUT/ui-root.xml"; then
    LIST_WHY="the Shares screen was in front, not the Files list"
    return 1
  fi
  if ! grep -q 'content-desc="Search this folder"' "$OUT/ui-root.xml"; then
    LIST_WHY="no Files list: the dump has no search field, it shows $(sed -n 's/.*text="\([^"]*\)".*/\1/p' "$OUT/ui-root.xml" | head -4 | tr '\n' ' ')"
    return 1
  fi
  return 0
}

# A file's facts sheet, opened from its row, and only believed once the sheet is there. The row
# is scrolled into view first, because a control on the last visible line sits under the
# navigation bar and the tap goes to the tab strip instead. The sheet is the only screen that
# carries "Move to trash", which is how this tells the sheet from the list behind it.
open_file_sheet() {
  local name=$1 i
  SHEET_WHY=""
  for i in 1 2 3; do
    if ! scroll_until_label "$name" 4; then
      SHEET_WHY="the row for $name was never on screen (${SCROLL_WHY:-scrolled both ways})"
      list_at_root >/dev/null 2>&1 || true
      continue
    fi
    if ! tap_desc "More about $name"; then
      SHEET_WHY="no control described More about $name"
      continue
    fi
    sleep 2
    adb shell rm -f /sdcard/ui.xml >/dev/null 2>&1 || true
    adb shell uiautomator dump /sdcard/ui.xml >/dev/null 2>&1 || true
    adb shell cat /sdcard/ui.xml 2>/dev/null > "$OUT/ui-sheet.xml" || true
    if grep -qF 'Move to trash' "$OUT/ui-sheet.xml"; then return 0; fi
    SHEET_WHY="the sheet for $name did not open: the screen shows $(sed -n 's/.*text="\([^"]*\)".*/\1/p' "$OUT/ui-sheet.xml" | head -4 | tr '\n' ' ')"
    list_at_root >/dev/null 2>&1 || true
  done
  return 1
}

# Does a tap reach a row's control while the search field has the keyboard up? The harness used
# to type a query and then tap, and nothing opened. That is either the harness or the app, and
# the difference matters: a person who types a query and presses a row's menu expects the menu,
# not a keyboard that goes away. So: type, leave the field focused exactly as a person would,
# press the control once, and dump immediately. One tap, no retry, no scroll - a miss here is
# the app, not the harness.
keyboard_tap_proof() {
  local name=design-notes.md i
  if ! list_at_root; then
    echo "KEYBOARD TAP SKIPPED: ${LIST_WHY}"
    return
  fi
  if ! tap_desc "Search this folder"; then
    echo "KEYBOARD TAP SKIPPED: the list has no search field to focus"
    return
  fi
  sleep 1
  adb shell input text "design"
  sleep 2
  if ! tap_desc "More about $name"; then
    echo "KEYBOARD TAP FAILED: with the keyboard up there was no control described More about $name"
    STATUS=1
    return
  fi
  sleep 2
  adb shell rm -f /sdcard/ui.xml >/dev/null 2>&1 || true
  adb shell uiautomator dump /sdcard/ui.xml >/dev/null 2>&1 || true
  adb shell cat /sdcard/ui.xml 2>/dev/null > "$OUT/ui-keyboard-tap.xml" || true
  if grep -qF 'Move to trash' "$OUT/ui-keyboard-tap.xml"; then
    echo "KEYBOARD TAP OK: the first tap opened the sheet while the search field was focused"
  else
    echo "KEYBOARD TAP FAILED: the first tap with the keyboard up did not open the sheet; the screen shows $(sed -n 's/.*text="\([^"]*\)".*/\1/p' "$OUT/ui-keyboard-tap.xml" | head -4 | tr '\n' ' ')"
    STATUS=1
  fi
  # Leave the list as the next step expects it: no query, no keyboard, and the list said to be
  # unfiltered rather than assumed. Run 52906073814 typed "design" here, opened a sheet with it,
  # and the backspaces went to the sheet instead of the field: every PDF row was then missing
  # from a list filtered to one file, and nine steps failed on rows that were never going to be
  # there. The clear is now proved by a row that only an unfiltered list has.
  adb shell input keyevent 4 >/dev/null 2>&1 || true
  sleep 1
  tap_desc "Search this folder" >/dev/null 2>&1 || true
  sleep 1
  adb shell input keyevent 123 >/dev/null 2>&1 || true
  for i in $(seq 1 12); do adb shell input keyevent 67 >/dev/null 2>&1 || true; done
  sleep 2
  adb shell input keyevent 4 >/dev/null 2>&1 || true
  adb shell rm -f /sdcard/ui.xml >/dev/null 2>&1 || true
  adb shell uiautomator dump /sdcard/ui.xml >/dev/null 2>&1 || true
  adb shell cat /sdcard/ui.xml 2>/dev/null > "$OUT/ui-keyboard-cleared.xml" || true
  if ! grep -qF 'text="budget-2026.csv"' "$OUT/ui-keyboard-cleared.xml"; then
    # The tab is a second way back to an unfiltered list, and it is the one a person would use.
    tap_label "Files" >/dev/null 2>&1 || true
    sleep 2
    adb shell rm -f /sdcard/ui.xml >/dev/null 2>&1 || true
    adb shell uiautomator dump /sdcard/ui.xml >/dev/null 2>&1 || true
    adb shell cat /sdcard/ui.xml 2>/dev/null > "$OUT/ui-keyboard-cleared.xml" || true
  fi
  if ! grep -qF 'text="budget-2026.csv"' "$OUT/ui-keyboard-cleared.xml"; then
    echo "KEYBOARD TAP CLEANUP FAILED: the list is still not the unfiltered one, it shows $(sed -n 's/.*text="\([^"]*\)".*/\1/p' "$OUT/ui-keyboard-cleared.xml" | head -5 | tr '\n' ' ')"
    STATUS=1
  else
    echo "KEYBOARD TAP CLEANUP OK: the query is gone and the list shows the rows behind it"
  fi
  back_to_list >/dev/null 2>&1 || true
}

# Why a PDF page was not drawn, when the app says so. The viewer logs the exception it caught;
# a run that only says "not on screen" leaves the next person to guess, and the guess that cost
# a whole run was "the page is slow" when the page was never coming.
pdf_failure_reason() {
  local lines
  # The whole buffer grepped, not a tag filter: the tag filter came back empty on a run where
  # the app had in fact logged the failure, which left the reason unknown for a whole attempt.
  # The app's own file first: logcat rotates, and a whole-buffer capture taken minutes later
  # held no reason at all for a page that had visibly failed to draw.
  local from_app
  from_app=$(adb shell run-as "$PKG" cat cache/pdf-error.txt 2>/dev/null | head -14)
  if [ -n "$from_app" ]; then
    echo "$from_app" | sed 's/^/    pdf: /'
    return
  fi
  # Then the artifact if it has been written, and the live buffer either way.
  lines=$( { [ -s "$OUT/logcat.txt" ] && grep -i "KFilesPdf" "$OUT/logcat.txt"; adb logcat -d 2>/dev/null | grep -i "KFilesPdf"; } | tail -6 )
  if [ -n "$lines" ]; then
    echo "$lines" | sed 's/^/    pdf: /'
  else
    echo "    pdf: the app logged no drawing failure, so the page was never asked for"
  fi
}

# The app's own total, as one number, for the two memory proofs below. dumpsys meminfo is the
# only place that number exists; a run that printed nothing here would be a run whose memory
# claim is a sentence rather than a measurement, so an empty reading is a named failure.
app_total_pss() {
  local pkg=${1:-$PKG}
  adb shell dumpsys meminfo "$pkg" 2>/dev/null \
    | sed -n 's/^ *TOTAL PSS: *\([0-9][0-9]*\).*/\1/p' | head -1
}

# What a 300-page document costs in memory, as numbers rather than a shape. The claim
# under test is that the viewer holds one page: if that is true, twenty page turns on a
# 300-page document move the total by nothing much, and if pages were kept the rise
# would be visible in tens of megabytes. The second reading is the way out: the viewer
# closed and opened again a few times, which is where a leak that paging hides would
# show. Neither number fails the run on its size - they are printed, and a run with no
# number at all does fail.
pdf_memory_proof() {
  local before after i
  before=$(app_total_pss)
  if [ -z "$before" ]; then
    echo "PDF MEMORY FAILED: the app's total PSS could not be read before paging"
    STATUS=1
    return
  fi
  for i in $(seq 1 20); do
    tap_label "Next page" >/dev/null 2>&1 || true
    sleep 0.4
  done
  sleep 2
  after=$(app_total_pss)
  if [ -z "$after" ]; then
    echo "PDF MEMORY FAILED: the app's total PSS could not be read after twenty page turns"
    STATUS=1
    return
  fi
  echo "PDF MEMORY pages before=${before}kB after=${after}kB delta=$((after - before))kB (twenty turns of long-doc.pdf)"
  # Out and back in, three times: a renderer or a cache copy that is not released shows
  # up here even when paging looks flat.
  before=$after
  for i in 1 2 3; do
    back_to_list >/dev/null 2>&1 || true
    # Opened the way a person opens it, not by typing its name into the search box: that path
    # is what put the tap meant for a row's control on the navigation bar (run 52888513790).
    if open_file_sheet "long-doc.pdf"; then
      tap_label "Open" >/dev/null 2>&1 || true
      sleep 4
      back_to_list >/dev/null 2>&1 || true
    fi
    sleep 1
  done
  after=$(app_total_pss)
  if [ -z "$after" ]; then
    echo "PDF MEMORY FAILED: the app's total PSS could not be read after opening and closing the viewer three times"
    STATUS=1
    return
  fi
  echo "PDF MEMORY open-close before=${before}kB after=${after}kB delta=$((after - before))kB (three times in and out of the viewer)"
  # The empty reading is a named failure, and that branch is worth nothing unless the reader can
  # come back empty at all. Ask for a package that does not exist: a number here would mean the
  # parse is reading something else, and the failure branch could never fire.
  if [ -n "$(app_total_pss com.kokofiles.app.no.such.package)" ]; then
    echo "PDF MEMORY CONTROL FAILED: a package that does not exist still produced a total, so the empty-reading failure cannot fire"
    STATUS=1
  else
    echo "PDF MEMORY CONTROL OK: a package that does not exist reads as empty, so the empty-reading failure can fire"
  fi
}

back_to_list() {
  local i
  for i in 1 2 3; do
    adb shell rm -f /sdcard/ui.xml >/dev/null 2>&1 || true
    adb shell uiautomator dump /sdcard/ui.xml >/dev/null 2>&1 || true
    adb shell cat /sdcard/ui.xml 2>/dev/null > "$OUT/ui-back.xml" || true
    if app_in_front "$OUT/ui-back.xml"; then
      # A row description is not a mark of the list: the image viewer dumps the list behind
      # it, so "More about design-notes.md" is in the viewer's own dump, and the first version
      # of this check believed it was already on the list and pressed no Back at all (run
      # 52382618485, where the next three steps then looked for rows inside the viewer). What
      # only the list lacks is the viewer's Close and the sheet's Move to trash.
      # And it has to be the Files list, not any screen that happens to carry a row control:
      # the Shares screen has "More about this link" on every row and no Close and no Move to
      # trash, so this check called it the list and pressed nothing. Run 52615415460 then ran
      # the whole PDF block on the Shares screen, where there is no search box. What the Files
      # list has and the Shares screen does not is its own search field.
      # Not the search field: in a healthy run's ui-back.xml the list is scrolled and the field
      # is not in the dump at all (runs 52554082851 and 52604115173 both returned 0 for it), so
      # requiring it made this refuse a screen it was already on. What separates the Files list
      # from the Shares screen, which is the one other screen with a row control, is that the
      # Shares rows are "More about this link".
      if grep -q 'content-desc="More about ' "$OUT/ui-back.xml" \
        && ! grep -q 'content-desc="More about this link"' "$OUT/ui-back.xml" \
        && ! grep -q 'content-desc="Close"' "$OUT/ui-back.xml" \
        && ! grep -q 'Move to trash' "$OUT/ui-back.xml"; then
        return 0
      fi
    else
      # Nothing of ours is in front, so another Back would press on whatever is.
      return 1
    fi
    press_back "tab screen"
    sleep 1
  done
  return 1
}

scroll_until_desc() {
  local want=$1 tries=${2:-6} i size w h dir
  SCROLL_WHY=""
  size=$(adb shell wm size | sed 's/.*: //')
  w=${size%x*}; h=${size#*x}
  # Both ways, like scroll_to_desc: a row above the fold is still a row.
  for dir in down up; do
  for ((i = 0; i < tries; i++)); do
    adb shell rm -f /sdcard/ui.xml >/dev/null 2>&1 || true
    adb shell uiautomator dump /sdcard/ui.xml >/dev/null 2>&1 || true
    adb shell cat /sdcard/ui.xml 2>/dev/null > "$OUT/ui-scroll.xml" || true
    if grep -qF "$want" "$OUT/ui-scroll.xml"; then return 0; fi
    # Scrolling whatever is in front is not a finding about the app. Name the truth: the
    # step never ran, because the app was not on screen.
    if ! app_in_front "$OUT/ui-scroll.xml"; then
      SCROLL_WHY="the app was not in front while looking for $want, the screen was $(bash scripts/android-dump-is-app.sh --names "$OUT/ui-scroll.xml" | tr '\n' ' ')"
      echo "sweep: $SCROLL_WHY"
      return 1
    fi
    if [ "$dir" = down ]; then
      adb shell input swipe $((w / 2)) $((h * 4 / 5)) $((w / 2)) $((h * 2 / 5)) 300
    else
      adb shell input swipe $((w / 2)) $((h * 2 / 5)) $((w / 2)) $((h * 4 / 5)) 300
    fi
    sleep 1
  done
  done
  SCROLL_WHY="could not bring $want into view in $tries swipes each way"
  return 1
}

# The list keeps its scroll position, so a step that looks for a row further down leaves
# every later step looking at the middle of the list. Swipe back to the top.
scroll_to_top() {
  local i size w h
  size=$(adb shell wm size | sed 's/.*: //')
  w=${size%x*}; h=${size#*x}
  for i in 1 2 3 4; do
    adb shell input swipe $((w / 2)) $((h / 4)) $((w / 2)) $((h * 4 / 5)) 200
    sleep 1
  done
}

# The toolbar's view toggle is an icon button: it has a content description, not a
# text, so tap_label never sees it.
#
# This taps. Never call it to ask whether a control is there: run 53089833422 used it as
# the condition for "the app is already a grid", the tap turned the grid into the list,
# and the step then reported "the list never became a grid" about its own press. If the
# question is what is on screen, use has_desc below.
tap_desc() {
  TAPN=$(( ${TAPN:-0} + 1 ))
  local why
  if ! why=$(dump_app "$OUT/ui-desc.xml" "the screen for $1"); then
    echo "no control described $1 - $why"
    return 1
  fi
  mkdir -p "$OUT/dumps" && cp "$OUT/ui-desc.xml" "$OUT/dumps/desc-$TAPN.xml" 2>/dev/null || true
  local xy
  xy=$(python3 - "$OUT/ui-desc.xml" "$1" <<'PY'
import re, sys
xml = open(sys.argv[1]).read()
want = sys.argv[2]
for tag in re.findall(r'<node[^>]*>', xml):
    d = re.search(r'content-desc="([^"]*)"', tag)
    if not d or d.group(1).strip() != want:
        continue
    b = re.search(r'bounds="\[(\d+),(\d+)\]\[(\d+),(\d+)\]"', tag)
    if not b:
        continue
    x1, y1, x2, y2 = map(int, b.groups())
    print((x1 + x2) // 2, (y1 + y2) // 2)
    break
PY
)
  if [ -z "$xy" ]; then echo "no control described $1"; return 1; fi
  adb shell input tap $xy
}

# Whether a control with this description is on screen, without touching it.
# tap_desc taps, and the view toggle's two names are opposite actions: "Switch to list" is on
# screen only while the app is a grid, so tapping it is how a person leaves the grid. Run
# 53089833422 asked tap_desc for "Switch to list" to prove the app was already a grid, tapped
# it, and then waited for a grid that could no longer appear - the step reported "the list
# never became a grid" about a harness tap, which reads exactly like an app that ignores the
# toggle.
has_desc() {
  local why
  if ! why=$(dump_app "$OUT/ui-desc.xml" "the screen for $1"); then
    echo "no control described $1 - $why"
    return 1
  fi
  mkdir -p "$OUT/dumps" && cp "$OUT/ui-desc.xml" "$OUT/dumps/desc-${TAPN:-0}-look.xml" 2>/dev/null || true
  grep -qF "content-desc=\"$1\"" "$OUT/ui-desc.xml"
}

wait_text() {
  local want=$1 tries=${2:-20} i
  for ((i = 0; i < tries; i++)); do
    if [ $((i % 5)) -eq 0 ]; then clear_anr >/dev/null 2>&1 || true; fi
    adb shell rm -f /sdcard/ui.xml >/dev/null 2>&1 || true
    adb shell uiautomator dump /sdcard/ui.xml >/dev/null 2>&1 || true
    adb shell cat /sdcard/ui.xml 2>/dev/null > "$OUT/ui-wait.xml" || true
    # substring, not the whole attribute: the count renders as "4 items" and the
    # section title as "DESIGN", so an exact match never fired
    if grep -qF "$want" "$OUT/ui-wait.xml"; then
      # The dump that found it is kept under its own name: the next step dumps over ui-wait.xml,
      # and a check that greps the shared file can then fail for a sentence that was really there
      # (run 52921157082 did exactly that to the PDF opening line).
      cp "$OUT/ui-wait.xml" "$OUT/ui-wait-found.xml"
      return 0
    fi
    sleep 1
  done
  return 1
}

# A system ANR dialog ("Pixel Launcher isn't responding") covers the app and swallows
# every tap, and Back does not dismiss it. Run 49247690244 photographed the launcher
# under three Trove names because of it, which read as three missing screens. The
# dialog's own buttons are the way out.
clear_anr() {
  # The dialog is a live window, so it is named in the live section. The dump's LAST ANR
  # history also carries the words, and matching those made this function try to dismiss a
  # dialog that was not there for the rest of every run that had one ANR.
  adb shell dumpsys window 2>/dev/null \
    | bash scripts/android-focus-lines.sh section \
    | grep -q "Application Not Responding" || return 1
  local label xy
  for label in "Wait" "Close app"; do
    adb shell rm -f /sdcard/ui.xml >/dev/null 2>&1 || true
    adb shell uiautomator dump /sdcard/ui.xml >/dev/null 2>&1 || true
    adb shell cat /sdcard/ui.xml 2>/dev/null > "$OUT/ui-anr.xml" || true
    xy=$(python3 - "$OUT/ui-anr.xml" "$label" <<'PYANR'
import re, sys
xml = open(sys.argv[1]).read()
for tag in re.findall(r'<node[^>]*>', xml):
    m = re.search(r'text="([^"]*)"', tag)
    if not m or m.group(1).strip() != sys.argv[2]:
        continue
    b = re.search(r'bounds="\[(\d+),(\d+)\]\[(\d+),(\d+)\]"', tag)
    if b:
        x1, y1, x2, y2 = map(int, b.groups())
        print((x1 + x2) // 2, (y1 + y2) // 2)
    break
PYANR
)
    if [ -n "$xy" ]; then
      echo "dismissing an ANR dialog with [$label]"
      adb shell input tap $xy >/dev/null 2>&1 || true
      sleep 3
      return 0
    fi
  done
  return 0
}

# Which app has the foreground. A capture of the launcher under a screen's name is a
# claim that screen was photographed, so the app has to be in front before one is taken.
# What the last look found, so a failure can say who had the focus instead of only that
# the app did not.
LAST_FOCUS=""
focused_is_app() {
  local i dump line app
  # Two things one dump gets wrong. A window change is not instantaneous, so the first
  # mCurrentFocus line can be null while a sheet is being added. And the window that has
  # the focus is not always named after its app: the sort control opens a Compose pop-up,
  # and the emulator calls that window "Pop-Up Window" with no package in the name at all
  # (run 52210779235), so a check that only read mCurrentFocus said the app had gone when
  # its own menu was the thing in front. mFocusedApp names the app either way. Six looks
  # over three seconds, the same patience wait_text gives a screen that is still drawing.
  # The dump opens with the last ANR's own focus lines, and reading those made the
  # launcher the answer for the rest of a run: 51 screens were called not in front while
  # the frames were the app (run 52258916119). Only the live section is read here, and
  # scripts/android-focus-parse-test.sh proves the reader says both yes and no.
  for i in 1 2 3 4 5 6; do
    dump=$(adb shell dumpsys window 2>/dev/null | bash scripts/android-focus-lines.sh)
    # The LAST pair, not the first. A dump can carry more than one focus record even after the
    # ANR history is dropped, and the first one is the older: run 52969240519 read a launcher
    # record that way, called 58 live app screens "not in front", and relaunched the app under
    # each of them. The last pair is the one the dump finished with, and the log line below
    # prints it, so a disagreement is visible rather than silent.
    line=$(printf '%s\n' "$dump" | grep "mCurrentFocus" | tail -1)
    app=$(printf '%s\n' "$dump" | grep "mFocusedApp" | tail -1)
    pairs=$(printf '%s\n' "$dump" | grep -c "mCurrentFocus")
    if [ "${pairs:-0}" -gt 1 ]; then
      echo "focus: the live section named $pairs windows, last one decides: $(printf '%s' "$line" | sed 's/^ *//')"
    fi
    LAST_FOCUS="${line:-no mCurrentFocus line}/${app:-no mFocusedApp line}"
    case "$LAST_FOCUS" in
      *"$PKG"*) return 0 ;;
    esac
    sleep 0.5
  done
  return 1
}

# A screenshot is only written under its real name when the screen it is meant to
# show is on screen. Otherwise it is kept and reported as unverified, because a
# mislabeled screenshot is worse than a missing one.
CAPTURES_OK=0
CAPTURES_UNVERIFIED=""
# Files the seed was supposed to put on the server and could not. A seed that silently did
# not happen turns into a screen the sweep blames on the app.
SEED_FAIL=0
# What the screen cannot show. A dump plus the display size is enough to catch text that
# leaves the screen, text the app has shortened with an ellipsis, and two labels drawn on
# top of each other. Nodes inside a scrollable list are exempt from the edge check: a row
# below the fold is off the screen on purpose.
RECT_FAIL=0
RECT_CHECKED=0
RECT_SKIPPED=0
# A picture taken while the app is not in front is a picture of something else, and the
# rectangle check cannot tell: there is no bar to find and no label to require, so it
# passed five tab screens the run had left the app for. Counted on its own, because it is
# a different claim from a clipped word.
RECT_OFFAPP=0
# An image the viewer could not draw is a screen that showed nothing, and the rectangle
# check cannot see it: there is no text to clip in a blank area. The seeded photo is a real
# image, so the viewer saying it could not draw it is a failure, counted here.
IMAGE_FAIL=0
# A screen can be wrong by colour or by absence, and the rectangle check reads text nodes,
# so it cannot see either one: two grey bands over the status bar and the navigation bar
# survived a green run twice (runs 52226604863 and 52241437337). These two checks read the
# pixels instead.
FRAME_FAIL=0
frame_check() {
  local what=$1
  shift
  if python3 scripts/android-frame-check.py "$@" >> "$OUT/frame-findings.txt" 2>&1; then
    return 0
  fi
  FRAME_FAIL=$((FRAME_FAIL + 1))
  echo "FRAME FAIL [$what] the picture is wrong in a way the text dump cannot show"
  return 1
}
rect_check() {
  local name=$1 size w h
  # The third argument is what this screen is required to carry, not the whole label
  # list: a Files screen does not carry Settings' rows, and demanding them made every
  # screen fail with nine findings that were all about a different screen.
  local must=${3:-}
  # The fourth is a dump that has already been read and accepted. A state that lasts half a
  # second - the viewer's "Opening big-doc.pdf" while it copies a 27 MB file - is over by the
  # time this function dumps for itself, so the check said the label it had just verified was
  # not on the screen (run 52990849131: RECT MISSING [file-pdf-opening]). When a dump is given,
  # this is the screen: read it, and do not look again.
  local known=${4:-}
  if [ -n "$known" ]; then
    cp "$known" "$OUT/ui-$name.xml" 2>/dev/null || true
  else
    adb shell rm -f /sdcard/ui.xml >/dev/null 2>&1 || true
    adb shell uiautomator dump /sdcard/ui.xml >/dev/null 2>&1 || true
    adb shell cat /sdcard/ui.xml 2>/dev/null > "$OUT/ui-$name.xml" || true
    # A picture of the same screen, because the check above reads rectangles and the words
    # that were drawn are only visible in pixels: the dump reports the string the app was
    # given, so "budget-2…csv" and "budget-2026.csv" are the same node.
    adb exec-out screencap -p > "$OUT/$name.png" || true
  fi
  if [ ! -s "$OUT/ui-$name.xml" ]; then
    echo "RECT SKIPPED [$name] the dump came back empty"
    RECT_SKIPPED=$((RECT_SKIPPED + 1))
    return 0
  fi
  # Which app this is, read off the dump itself: every node carries the package of the window
  # it belongs to, so the artifact answers for itself. It used to ask dumpsys for the focus
  # first, and the window manager lags: run 52310170456 came back with 21 screens "not in
  # front" and every frame of it was the app, which is a run of evidence thrown away on the
  # strength of a second query. The picture and the dump are the same moment; the focus line
  # is not.
  if ! bash scripts/android-dump-is-app.sh "$OUT/ui-$name.xml" "$PKG"; then
    echo "RECT UNREACHED [$name] the dump came from $(bash scripts/android-dump-is-app.sh --names "$OUT/ui-$name.xml" | head -3 | tr '\n' ' '), not from $PKG"
    RECT_OFFAPP=$((RECT_OFFAPP + 1))
    return 1
  fi
  # What the dump cannot see: a word Compose drew clipped or ellipsised. The dump reports
  # the string the app was given ("Connect") even when the pixels show "Conne…", so the
  # app logs every text component whose layout overflowed and the log is read here.
  # main, system and events only: the crash buffer is not cleared, because a crash is
  # the one thing here that a later clear would erase before anything read it.
  adb logcat -b main -b system -b events -c >/dev/null 2>&1 || true
  size=$(adb shell wm size 2>/dev/null | tr -d '\r' | sed -n 's/.*: //p' | head -1)
  w=${size%x*}; h=${size#*x}
  case "$w$h" in
    ''|*[!0-9]*) echo "RECT SKIPPED [$name] could not read the display size"; RECT_SKIPPED=$((RECT_SKIPPED + 1)); return 0 ;;
  esac
  # The labels these screens are known to carry. A node showing the start of one of them
  # is truncation even when the app drew no ellipsis.
  LABELS="Files,Shares,Connect,Trash,Settings,Webhooks,Backups,Design,Storage,New link,Upload,Folder,Zip,Name,Share,Move to,Continue,Dismiss"
  local overflow
  overflow=$(adb logcat -d -s KFiles:W 2>/dev/null | grep -a "KF_TEXT_OVERFLOW" | sed 's/.*KF_TEXT_OVERFLOW //' | sort -u)
  if [ -n "$overflow" ]; then
    echo "$overflow" | sed "s/^/RECT OVERFLOW [$name] /" | tee -a "$OUT/rect-findings.txt"
    RECT_FAIL=$((RECT_FAIL + 1))
    return 1
  fi
  RECT_CHECKED=$((RECT_CHECKED + 1))
  # Quoted: unquoted, "LINKS ANYONE CAN OPEN" split into four arguments and the checker
  # was told to require the single word "LINKS", which failed every Shares screen.
  # The checker's status, not tee's. Piping it into tee made the pipeline's status the last
  # command's, so the checker returned 1 into nothing: run 52449788983 printed seven findings
  # and reported "failed=0". A finding now reaches RECT_FAIL, which the summary reads.
  local out rc=0
  out=$(python3 scripts/android-rect-check.py "$OUT/ui-$name.xml" "$w" "$h" "$name" "--expect=$LABELS" "${must:+--require=$must}") || rc=$?
  if [ -n "$out" ]; then
    printf '%s\n' "$out" | tee -a "$OUT/rect-findings.txt"
  fi
  if [ "$rc" = "0" ]; then
    return 0
  fi
  RECT_FAIL=$((RECT_FAIL + 1))
  return 1
}

# A name that failed once and then succeeded is not a missing screen. The list used to keep
# it: on 2026-12-14 trove-shares was retried, captured and rectangle-checked, and the run
# still ended saying the screen was never on screen.
drop_unverified() {
  local name=$1 kept="" item
  local IFS=,
  for item in $CAPTURES_UNVERIFIED; do
    item=$(echo "$item" | sed 's/^ *//; s/ *$//')
    [ -z "$item" ] && continue
    [ "$item" = "$name" ] && continue
    kept="${kept}${kept:+, }$item"
  done
  CAPTURES_UNVERIFIED="$kept"
}

# Keep the frame for words the dump has already found: the same rectangle check the 200% sweep
# runs, on the dump this capture already took. Returns non-zero when the dump did not come from
# the app, which is the one thing this harness exists to stop (a picture of the launcher under a
# screen's name).
keep_frame() {
  local name=$1 want=$2
  if ! bash scripts/android-dump-is-app.sh "$OUT/ui-wait.xml" "$PKG"; then
    adb exec-out screencap -p > "$OUT/$name-unverified.png"
    CAPTURES_UNVERIFIED="${CAPTURES_UNVERIFIED}${CAPTURES_UNVERIFIED:+, }$name"
    echo "UNVERIFIED $name: the screen showed [$want] but the dump came from $(bash scripts/android-dump-is-app.sh --names "$OUT/ui-wait.xml" | head -3 | tr '\n' ' '), kept as $name-unverified.png"
    return 1
  fi
  # The picture is taken now, from the dump that found the words. Sleeping first photographed
  # whatever the screen became a second later: run 52990849131 verified "Opening big-doc.pdf"
  # from a dump and then kept a frame of the page already drawn, which is a frame that proves
  # nothing about the sentence it is named after.
  adb exec-out screencap -p > "$OUT/$name.png"
  cp "$OUT/ui-wait.xml" "$OUT/ui-$name.xml" 2>/dev/null || true
  CAPTURES_OK=$((CAPTURES_OK + 1))
  drop_unverified "$name"
  echo "captured $name, screen showed [$want]"
  sleep 1
  # A settled frame is the better picture when the screen is still showing what it showed: take
  # it only if the words are still there. When they are not, the frame above is the only true one.
  adb shell rm -f /sdcard/ui.xml >/dev/null 2>&1 || true
  adb shell uiautomator dump /sdcard/ui.xml >/dev/null 2>&1 || true
  adb shell cat /sdcard/ui.xml 2>/dev/null > "$OUT/ui-$name-settled.xml" || true
  if grep -qF "$want" "$OUT/ui-$name-settled.xml" 2>/dev/null; then
    adb exec-out screencap -p > "$OUT/$name.png"
    cp "$OUT/ui-$name-settled.xml" "$OUT/ui-$name.xml"
  fi
  rect_check "$name" "" "$want" "$OUT/ui-$name.xml" || true
  return 0
}

capture() {
  local name=$1 want=$2
  # The words first, the focus check after. A state can exist for half a second - the viewer's
  # "Opening long-doc.pdf" while it copies the file is exactly that - and the old order spent
  # that half second on clear_anr and six dumpsys window attempts before the first poll, so the
  # one sentence the batch added to photograph was gone before anything looked for it. The dump
  # that found the words is itself the evidence that the app was in front, and keep_frame checks
  # exactly that before it keeps the picture.
  if wait_text "$want" 15; then
    keep_frame "$name" "$want" && return 0
    return 1
  fi
  # The words were not there. Now ask why: an ANR dialog over the app, or the app gone from the
  # foreground. Both are worth fixing before looking once more.
  clear_anr || true
  if ! focused_is_app; then
    # The app lost the foreground: bring it back rather than photograph whatever replaced it.
    echo "$name: the app is not in front ($LAST_FOCUS), bringing it back"
    adb logcat -b crash -d > "$OUT/crash-$name.txt" 2>/dev/null || true
    if [ -s "$OUT/crash-$name.txt" ]; then
      echo "$name: the crash buffer says why the app left:"
      tail -6 "$OUT/crash-$name.txt" | sed 's/^/    /'
    else
      echo "$name: the crash buffer is empty, so the app was not killed by an exception"
    fi
    adb shell am start -W -n "$PKG/com.kokofiles.app.MainActivity" >/dev/null 2>&1 || true
    sleep 3
    clear_anr || true
    if wait_text "$want" 10; then
      keep_frame "$name" "$want" && return 0
      return 1
    fi
  fi
  # Nothing found. Keep the frame, keep the dump that says what was on screen instead, and fail:
  # a run of unverified shots is a run with no evidence, and it used to end green with a folder
  # full of "-unverified" files that looked like evidence.
  cp "$OUT/ui-wait.xml" "$OUT/ui-$name-unverified.xml" 2>/dev/null || true
  adb exec-out screencap -p > "$OUT/$name-unverified.png"
  CAPTURES_UNVERIFIED="${CAPTURES_UNVERIFIED}${CAPTURES_UNVERIFIED:+, }$name"
  echo "UNVERIFIED $name: [$want] was not on screen, kept as $name-unverified.png"
  # What was on screen instead, by name. grep -o, not sed: the dump is one long line, and a
  # greedy sed printed only the last text on it - run 52990849131 said "the screen showed
  # Settings" about a Files list, which is the kind of sentence that sends the next person
  # looking in the wrong file.
  echo "UNVERIFIED $name: the screen showed $(grep -o 'text="[^"]*"' "$OUT/ui-wait.xml" 2>/dev/null | sed 's/text="//; s/"$//' | head -6 | tr '\n' ' ')"
  return 1
}

# The empty state needs a server with nothing on it, so it is captured before
# the seed, in both designs, and the seeded screens follow.
capture "0-files-empty" "Name"

switch_design() {
  tap_label "Settings" || return 1
  sleep 2
  tap_label "$1" || return 1
  sleep 2
  tap_label "Files" || return 1
  sleep 2
}
switch_design "Trove" || echo "could not switch to Trove for the empty state"
capture "trove-0-files-empty" "Name"
switch_design "Ink" || echo "could not switch back to Ink"

seed_server


# A sweep step that cannot open its screen checked nothing, and it used to say so and
# carry on: on 2026-12-14 "could not open a file's details" and "could not create the
# empty folder" printed in the middle of a run that ended green with checked=47 failed=0.
# A screen the sweep never reached is not a screen that passed, so every miss is counted
# here and fails the run at the end.
SWEEP_FAIL=0
sweep_miss() { SWEEP_FAIL=$((SWEEP_FAIL + 1)); echo "sweep: $*"; }

# The sheets, opened the way a person opens them and checked like any other screen. Each
# one is dismissed before the next, and the bar is checked again afterwards: a sheet left
# open silently turns every later capture into a picture of that sheet.
sheet_sweep() {
  local prefix=$1
  tap_label "Files" >/dev/null 2>&1 || true
  sleep 2
  if tap_label "Folder"; then
    sleep 2
    rect_check "$prefix-new-folder" || true
    press_back "new folder sheet"
    sleep 1
  else
    sweep_miss "could not open the new folder sheet"
  fi
  if tap_label "Name"; then
    sleep 2
    rect_check "$prefix-sort" || true
    press_back "sort sheet"
    sleep 1
  else
    sweep_miss "could not open the sort sheet"
  fi
  # The share sheet needs a selection first, and it is the one a person uses most.
  if tap_desc "Select budget-2026.csv"; then
    sleep 1
    if tap_label "Share"; then
      sleep 2
      rect_check "$prefix-share" || true
      press_back "share sheet"
      sleep 1
    else
      sweep_miss "could not open the share sheet"
    fi
    # Clear the selection so the next screen is not a selection bar.
    tap_desc "Select budget-2026.csv" >/dev/null 2>&1 || true
    sleep 1
  else
    sweep_miss "could not select a file for the share sheet"
  fi
  ensure_nav_bar
}

# The screens behind a tap: the storage row inside Settings, a file's details sheet, and an
# empty folder made on the spot. Each is checked like any other screen.
deep_sweep() {
  local prefix=$1
  ensure_nav_bar
  tap_label "Settings" >/dev/null 2>&1 || true
  sleep 2
  scroll_until_label "Storage" >/dev/null 2>&1 || true
  sleep 1
  if tap_label "Storage"; then
    sleep 2
    rect_check "$prefix-settings-storage" "" "Storage" || true
    press_back "storage row"
    sleep 2
  else
    sweep_miss "could not open the storage row"
  fi
  tap_label "Files" >/dev/null 2>&1 || true
  sleep 2
  # By the row's own description, not by the name it draws. At 200% text the row draws
  # "budget-2....csv", the name is not a text node the dump reports whole, and the sweep
  # looked for it, found nothing, and printed "could not open a file's details" on
  # 2026-12-14. The description the row carries is "More about budget-2026.csv" whatever
  # the pixels say.
  if tap_desc "More about budget-2026.csv"; then
    sleep 2
    rect_check "$prefix-file-details" "" "budget-2026.csv" || true
    # The file itself, not only its facts. The sheet's Open button is the reliable way in:
    # at 200% the row draws its name elided, so tapping the row by name finds nothing.
    # One Back, for whichever thing is open. Open closes the sheet and opens the viewer, so
    # the second Back this step used to send landed on Files, where Back leaves the app -
    # and the step after it could not find the new folder button (run 52236724980,
    # unreached=1). Only the branch where Open was missing still has a sheet to close.
    if tap_label "Open"; then
      sleep 3
      rect_check "$prefix-file-preview" "" "budget-2026.csv" || true
      frame_check "$prefix-file-preview bars" bars "$OUT/$prefix-file-preview.png" || true
      press_back "file viewer"
      sleep 2
    else
      sweep_miss "the details sheet offered no Open for a text file"
      press_back "sheet"
      sleep 2
    fi
  else
    sweep_miss "could not open a file's details"
  fi
  # An empty folder, made here: the empty state is where a layout most often breaks and
  # the only empty screen the gate had was captured before the server was seeded.
  if tap_label "Folder"; then
    sleep 2
    # Text goes to whatever has focus. Typing at the sheet without touching the field
    # put the name nowhere, so Create made nothing and the step reported that the empty
    # folder could not be made.
    tap_desc "Folder name" >/dev/null 2>&1 || true
    sleep 1
    adb shell input text "empty-at-200" >/dev/null 2>&1 || true
    sleep 1
    if tap_label "Create"; then
      sleep 3
      if tap_label "empty-at-200"; then
        sleep 2
        rect_check "$prefix-empty-folder" "" "This folder is empty" || true
        press_back "empty folder"
        sleep 2
      else
        sweep_miss "the empty folder was made but could not be opened"
      fi
    else
      sweep_miss "could not create the empty folder"
    fi
  else
    sweep_miss "could not open the new folder sheet for the empty state"
  fi
  ensure_nav_bar
}

# Every screen the bar carries, plus the two behind Settings, at whatever text scale is
# set when it is called.
text_sweep() {
  local prefix=$1 pair label name
  for pair in "Files:files:Name" "Shares:shares:LINKS ANYONE CAN OPEN" "Webhooks:webhooks:No tokens yet" "Connect:connect:Connect server" "Trash:trash:Trash" "Settings:settings:Design"; do
    label=$(echo "$pair" | cut -d: -f1)
    name=$(echo "$pair" | cut -d: -f2)
    must=$(echo "$pair" | cut -d: -f3)
    ensure_nav_bar
    # The same retry the 1.0 tab sweep learned to do: a tap can land while the app is
    # coming back from a lost foreground, and in the Trove design at 200% that is how the
    # Shares screen went missing from one sweep. One retry, then report it as missing.
    if ! tap_label "$label"; then
      sleep 1
      tap_label "$label" >/dev/null 2>&1 || sweep_miss "could not open $label"
    fi
    sleep 2
    rect_check "$prefix$name" "" "$must" || true
    # A badge that says "password" leaves the person reading it guessing whether the link needs
    # one or the row is offering one. It says what it means now, and the Shares screen has to
    # carry that phrase for the run to pass.
    if [ "$name" = "shares" ] && ! grep -qF 'needs password' "$OUT/ui-shares.xml" 2>/dev/null; then
      sweep_miss "the Shares screen does not say a protected link needs a password"
    fi
  done
  tap_label "Settings" >/dev/null 2>&1 || true
  sleep 2
  # Webhooks left this list when it joined the bar; Backups is the only destination the
  # site does not have, so it is the only one still reached from Settings.
  for pair in "Backups:backups"; do
    label=${pair%%:*}; name=${pair##*:}
    scroll_until_label "$label" >/dev/null 2>&1 || true
    sleep 1
    if tap_label "$label"; then
      sleep 2
      rect_check "$prefix$name" || true
      press_back "tab screen"
      sleep 2
    else
      sweep_miss "could not open $label from Settings"
    fi
  done
  tap_label "Files" >/dev/null 2>&1 || true
  sleep 1
}

# The screens are photographed next, so the numbers have to be captured now: the
# 1,200-file cap test later in this run changes what the server holds, and a figure
# compared against the wrong moment is a figure checked against nothing.
curl -s -b "$COOKIE" http://127.0.0.1:8787/api/settings > "$OUT/server-settings-early.json" || true
curl -s -b "$COOKIE" http://127.0.0.1:8787/api/files?path=/ > "$OUT/server-files-early.json" || true
curl -s -b "$COOKIE" http://127.0.0.1:8787/api/trash > "$OUT/server-trash-early.json" || true
curl -s -b "$COOKIE" http://127.0.0.1:8787/api/shares > "$OUT/server-shares-early.json" || true
curl -s -b "$COOKIE" http://127.0.0.1:8787/api/devices > "$OUT/server-devices-early.json" || true
echo "server numbers captured before the screens"
# No restart: a restart is what put the splash screen in front of the camera.
# Leaving and returning to Files recreates the screen, which reloads the list.
tap_label "Shares" || true
sleep 2
tap_label "Files" || true
sleep 2
capture "1-files" "Name"

# The list's view mode and sort are remembered across a restart, which is a claim no frame has
# ever proved: the step that used to try it died when the app process disappeared, and the notes
# carried it as blocked for several releases. It is in the app now, so it is proved here: switch
# to grid, kill the app outright, start it again, and require the grid to come back. A mode that
# is forgotten looks exactly like a list, which is why the marker is the grid's own control
# ("Switch to list") and not the presence of a row.
remembered_view_proof() {
  local why=""
  # The toolbar scrolls away with the cards, and the step before this one scrolled to bring an
  # image card into view: the toggle was simply off the top of the screen (run 53066882975 said
  # "no view toggle on Files" about a list that has one). Back to the top first, then look.
  scroll_to_top >/dev/null 2>&1 || true
  sleep 1
  # Already a grid is a fine place to start: the step before this one switches back to the list and
  # can silently fail to, leaving the grid on screen. Looking only for "Switch to grid" then said
  # "no view toggle" about a screen that had one (run 53078061830, whose own dump carries
  # "Switch to list").
  if has_desc "Switch to list"; then
    echo "remembered view: the screen is already a grid, so the proof starts from there"
    sleep 1
  elif tap_desc "Switch to grid"; then
    sleep 2
  else
    # Say what the screen was, not just that the control was missing: a fresh dump, both the words
    # and the descriptions. "no view toggle" with nothing after it is the sentence that cost a run
    # (53072598413), and the run after it answered the question with its own dump.
    adb shell rm -f /sdcard/ui.xml >/dev/null 2>&1 || true
    adb shell uiautomator dump /sdcard/ui.xml >/dev/null 2>&1 || true
    adb shell cat /sdcard/ui.xml 2>/dev/null > "$OUT/ui-remembered.xml" || true
    why="texts: $(grep -o 'text="[^"]*"' "$OUT/ui-remembered.xml" 2>/dev/null | sed 's/text="//; s/"$//' | head -8 | tr '\n' '|') descs: $(grep -o 'content-desc="[^"]*"' "$OUT/ui-remembered.xml" 2>/dev/null | sed 's/content-desc="//; s/"$//' | head -8 | tr '\n' '|')"
    sweep_miss "remembered view: no view toggle on Files; the screen was $why"
    return
  fi
  if ! wait_text "Switch to list" 8; then
    sweep_miss "remembered view: the list never became a grid, so there is nothing to remember"
    return
  fi
  adb shell am force-stop "$PKG" >/dev/null 2>&1 || true
  sleep 2
  adb shell am start -W -n "$PKG/com.kokofiles.app.MainActivity" >/dev/null 2>&1 || true
  sleep 5
  clear_anr >/dev/null 2>&1 || true
  if capture "files-view-remembered" "Switch to list"; then
    echo "REMEMBERED VIEW OK: the list came back as a grid after the app was killed and started"
  else
    why=$(grep -o 'text="[^"]*"' "$OUT/ui-wait.xml" 2>/dev/null | sed 's/text="//; s/"$//' | head -6 | tr '\n' ' ')
    echo "REMEMBERED VIEW FAILED: the list came back as something else after the app was killed: $why"
    STATUS=1
  fi
  # The control: the same check against an app that has forgotten everything. Clearing the app's
  # data between the kill and the start is a deliberate way to make the view come back as the
  # default, and the step must then go RED. Without this, the step had only ever fired on a
  # harness condition ("no view toggle"), which means it could pass on a build with no remembered
  # view at all - the strongest form of a check that cannot fail.
  if [ "$REMEMBER_CONTROL" = "1" ]; then
    adb shell pm clear "$PKG" >/dev/null 2>&1 || true
    sleep 2
    adb shell am start -W -n "$PKG/com.kokofiles.app.MainActivity" >/dev/null 2>&1 || true
    sleep 5
    clear_anr >/dev/null 2>&1 || true
    if wait_text "Switch to list" 10; then
      echo "REMEMBERED VIEW CONTROL FAILED: with the app's data cleared the list still came back as a grid, so this check is not reading the app"
      STATUS=1
    else
      echo "REMEMBERED VIEW CONTROL OK: with the app's data cleared the view came back as the default, so the check can fail"
    fi
    # Clearing the data unpairs the app, and every later step needs the pairing.
    bash scripts/android-pair.sh || sweep_miss "could not pair again after the remembered-view control"
    sleep 2
  fi
  # Put the list back the way every later frame expects it.
  if tap_desc "Switch to list"; then sleep 1; fi
}

# The upgrade path, measured rather than promised. He will install the next build over the
# last one without clearing anything, so the old build is installed for real: the workflow
# builds the previous release's APK from its tag before the emulator starts (PREVIOUS_APK),
# this step uninstalls the app, installs that build, pairs it, and then installs the build
# from this tree over the top with nothing cleared in between. What must survive: the
# pairing, the files on the list, the first start coming up on the list, and no crash.
#
# The install itself is the signature check: adb refuses a package whose signing key
# changed, so a release-over-release run gets that from adb, and a debug-over-debug run
# proves the app's own state without claiming anything about the release key.
upgrade_probe() {
  local prev="${PREVIOUS_APK:-}" cur=android/app/build/outputs/apk/debug/app-debug.apk
  if [ -z "$prev" ] || [ ! -f "$prev" ]; then
    sweep_miss "upgrade: no previous release APK was built, so installing this build over the last one was not measured"
    return
  fi
  if ! bash scripts/android-upgrade-check.sh previous "$prev" "$PKG" > "$OUT/upgrade-previous.txt" 2>&1; then
    echo "upgrade: the previous build never got to a paired list:"
    tail -5 "$OUT/upgrade-previous.txt" | sed 's/^/    /'
    sweep_miss "upgrade: the previous build could not be installed and paired, so the upgrade was not measured"
    bash scripts/android-pair.sh >/dev/null 2>&1 || true
    return
  fi
  # The state the upgrade has to carry, photographed before it happens.
  capture "upgrade-before" "Name"
  if ! bash scripts/android-upgrade-check.sh new "$cur" "$PKG" "budget-2026.csv" > "$OUT/upgrade-new.txt" 2>&1; then
    echo "upgrade: the new build did not come up over the old one:"
    tail -6 "$OUT/upgrade-new.txt" | sed 's/^/    /'
    sweep_miss "upgrade: $(grep -m1 'UPGRADE CHECK FAILED' "$OUT/upgrade-new.txt" | sed 's/UPGRADE CHECK FAILED: //')"
  else
    grep -m1 'UPGRADE CHECK OK' "$OUT/upgrade-new.txt"
  fi
  capture "upgrade-first-start" "Name"
}

# The selection bar is a state no other capture reaches, and it is where the one label
# that changed lives: "Move to trash" now sits next to "Move to". A longer label in a
# crowded bar is exactly what a large font scale breaks, so it is shot at 1.0 and 2.0.
select_bar_shot() {
  local name=$1
  # On the Files tab, in front, at the top of the list. The loop below only ever scrolls one
  # way, so a list left further down by an earlier step can never reach a row above it, and a
  # Back too many leaves the app: run 52319668603 lost both ordinary selection shots that way
  # and run 52329588824 lost one of them again, green, because a step that could not be taken
  # said so quietly.
  ensure_nav_bar
  tap_label "Files" >/dev/null 2>&1 || true
  sleep 1
  scroll_to_top
  # At 200% text the row can be off the bottom of the screen, and tap_desc then finds
  # nothing. Scroll until it is there, the way a person would.
  for i in $(seq 1 6); do
    adb shell rm -f /sdcard/ui.xml >/dev/null 2>&1 || true
    adb shell uiautomator dump /sdcard/ui.xml >/dev/null 2>&1 || true
    adb shell cat /sdcard/ui.xml 2>/dev/null > "$OUT/ui-select.xml" || true
    grep -qF 'Select budget-2026.csv' "$OUT/ui-select.xml" && break
    adb shell input swipe 540 1200 540 700 250 >/dev/null 2>&1 || true
    sleep 1
  done
  if tap_desc "Select budget-2026.csv"; then
    sleep 1
    capture "$name" "Move to trash"
    # The bar is the only way to act on a selection, so it has to survive a scroll. It was an
    # ordinary item in the list and scrolled away with the rows: run 52285378807 has a frame
    # of a checked row with no bar above it, and a person who checks a file and scrolls to
    # check another cannot share or trash either. The second frame is taken with the list
    # scrolled down and requires the same words.
    local size w h
    size=$(adb shell wm size | sed 's/.*: //'); w=${size%x*}; h=${size#*x}
    adb shell input swipe $((w / 2)) $((h * 3 / 4)) $((w / 2)) $((h / 3)) 250 >/dev/null 2>&1 || true
    sleep 2
    capture "$name-scrolled" "Move to trash"
    scroll_to_top
    tap_desc "Select budget-2026.csv" >/dev/null 2>&1 || true
    sleep 1
  else
    # A step that could not be taken is a step that measured nothing, and this one used to
    # say so in a sentence and leave the run green (run 52329588824: two of the four frames
    # the run promised were missing and the gate reported a pass).
    sweep_miss "could not select a row, $name was not captured"
  fi
}

# The bar is Files, Shares, Webhooks, Connect, Trash, Settings - the site's own list, in the
# site's order, which scripts/nav-parity.py checks. Backups is the one screen reached from
# Settings, so the same two functions capture it in both designs.
# Every screen the bar carries, in both designs. The set is symmetric on purpose:
# a beside pair needs the same screen from both designs, and a screen captured in
# one design only is a hole nobody notices until the comparison.
# A sheet, a dialog or a folder's own screen can be over the bar, and then the tab's
# label is simply not in the dump: trove-shares failed twice with "could not tap Shares"
# for that reason. Back closes the sheet; it is only pressed when the bar is missing.
# Narrow the Files list to one file by typing its name into the app's own search box, so a
# step does not depend on where the row sits. Three red runs came from setup that reached a
# fixture by scrolling to it: the fixture moved, the list grew, and the step broke.
FILTER_WHY=""
# The search field, by its name when the dump carries one and by its class when it does not.
# The app names the field now, but an image whose accessibility tree is thin still dumps it as a
# bare EditText: run 52654417017 on API 35 found android.widget.EditText at [79,406][912,532]
# with no text and no content-desc while the same field on API 34 carried the words.
tap_search_field() {
  if tap_label "Search this folder"; then return 0; fi
  adb shell rm -f /sdcard/ui.xml >/dev/null 2>&1 || true
  adb shell uiautomator dump /sdcard/ui.xml >/dev/null 2>&1 || true
  adb shell cat /sdcard/ui.xml 2>/dev/null > "$OUT/ui-search.xml" || true
  local xy
  xy=$(python3 - "$OUT/ui-search.xml" <<'PYSEARCH'
import re, sys, xml.etree.ElementTree as ET
B = re.compile(r"\[(-?\d+),(-?\d+)\]\[(-?\d+),(-?\d+)\]")
try:
    root = ET.parse(sys.argv[1]).getroot()
except Exception:
    raise SystemExit(0)
for node in root.iter("node"):
    if node.get("class", "").endswith("EditText") and node.get("enabled") == "true":
        m = B.search(node.get("bounds", ""))
        if m:
            l, t, r, b = (int(x) for x in m.groups())
            print(f"{(l + r) // 2} {(t + b) // 2}")
            break
PYSEARCH
)
  [ -n "$xy" ] || return 1
  adb shell input tap $xy
  sleep 1
  return 0
}


# And back to the whole folder, so the next step sees the list it expects.

ensure_nav_bar() {
  local i
  # Back is not a way back into the app: at the launcher it does nothing. A run that had
  # left the app pressed Back three times, found no bar, and went on to photograph the
  # home screen under five tab names. Ask which app is in front first and start ours when
  # it is not, which is what capture() already does before it takes a picture.
  if ! focused_is_app; then
    echo "nav bar: the app is not in front ($LAST_FOCUS), bringing it back"
    adb shell am start -W -n "$PKG/com.kokofiles.app.MainActivity" >/dev/null 2>&1 || true
    sleep 3
    clear_anr || true
  fi
  for i in 1 2 3; do
    adb shell rm -f /sdcard/ui.xml >/dev/null 2>&1 || true
    adb shell uiautomator dump /sdcard/ui.xml >/dev/null 2>&1 || true
    adb shell cat /sdcard/ui.xml 2>/dev/null > "$OUT/ui-nav.xml" || true
    # An empty dump is a dump that failed, not a screen without a bar. Pressing Back on
    # one of those exited the app on Files, and the next tab tap found nothing: that is
    # how trove-shares failed a third time.
    [ -s "$OUT/ui-nav.xml" ] || { sleep 1; continue; }
    grep -qF 'text="Settings"' "$OUT/ui-nav.xml" && return 0
    # Files' own header is proof the app is up and the bar is simply not in this dump;
    # only a screen with neither is a sheet worth closing.
    grep -qF 'text="Upload"' "$OUT/ui-nav.xml" && return 0
    press_back "stray sheet"
    sleep 1
    return 0
  done
  return 0
}

shoot_tabs() {
  local prefix=$1
  for pair in "Files:files:Name" "Shares:shares:LINKS ANYONE CAN OPEN" "Webhooks:webhooks:No tokens yet" "Connect:connect:Connect server" "Trash:trash:Trash"; do
    label=$(echo "$pair" | cut -d: -f1)
    name=$(echo "$pair" | cut -d: -f2)
    want=$(echo "$pair" | cut -d: -f3)
    ensure_nav_bar
    tap_label "$label" || echo "could not tap $label"
    sleep 2
    capture "$prefix$name" "$want"
    # A tap can land while the app is coming back from a lost foreground, which is how
    # trove-shares ended up as a photograph of Files. One retry, with the tap repeated,
    # turns that into a real capture instead of a screen that reads as missing.
    if [ -f "$OUT/$prefix$name-unverified.png" ]; then
      # Twice, with the bar checked before each: trove-shares failed this retry twice on
      # 2026-12-14, and one attempt is not a retry when the app is coming back from a lost
      # foreground.
      local attempt
      for attempt in 1 2; do
        echo "$prefix$name: retrying the tap, attempt $attempt, the earlier one did not land"
        ensure_nav_bar
        tap_label "$label" >/dev/null 2>&1 || true
        sleep 3
        rm -f "$OUT/$prefix$name-unverified.png"
        capture "$prefix$name" "$want"
        [ -f "$OUT/$prefix$name-unverified.png" ] || break
      done
    fi
    # Files has two views; the grid is the one that used to exist only on the site.
    if [ "$name" = "files" ]; then
      # A long file name is ellipsised in the row, so the only way to know the app can
      # tell you the whole name is to open the row and read the dialog.
      # by text, not by description: the name is a Text node whose string is the whole
      # name even when the row draws it with an ellipsis
      # The row is the last one in the list and it is not always on screen: this used to be
      # `if tap_label ...; then ... fi` with no else, so when the tap found nothing the block
      # was skipped in silence and the two frames stopped being produced at all - alpha.21's
      # run had them, every run since has not, and no counter moved (found 2026-12-28 by
      # listing the frames two known-good runs wrote and comparing them by name).
      if scroll_to_desc "More about shared-from-another-app.txt" 6; then
        sleep 2
        if tap_label "Open"; then
          sleep 2
          capture "${prefix}file-details" "shared-from-another-app.txt"
        else
          sweep_miss "the shared file's sheet offered no Open"
        fi
        press_back "sheet"
        sleep 1
      else
        sweep_miss "could not open the shared file's sheet"
      fi
      # A text file opens in the viewer, which is the other half of the same promise.
      if scroll_to_label "shared-from-another-app.txt" 6; then
        sleep 2
        capture "${prefix}file-text-preview" "shared from another app"
        press_back "sheet"
        sleep 1
      else
        sweep_miss "could not open the shared text file in the viewer"
      fi
      # And an image, through the sheet's Open: the row body opens it too, but the sheet
      # is reachable by description whatever the row draws.
      if tap_desc "More about photo-of-the-roof.jpg"; then
        sleep 2
        if tap_label "Open"; then
          sleep 3
          capture "${prefix}file-image-preview" "photo-of-the-roof.jpg"
          # What the viewer says when it cannot draw, and what it must not say. Run 52441205867
          # printed "It may not be an image" over a real seeded PNG: the app had not
          # established that and was guessing at the file. The failure states are now three
          # sentences that are each true in one case, plus a Try again control, so this step
          # fails when either appears for a file that is a real image.
          if grep -qiF "Try again" "$OUT/ui-${prefix}file-image-preview.xml" 2>/dev/null; then
            echo "IMAGE VIEWER FAILED: the seeded image came back as a failure state (${prefix}file-image-preview.png)"
            sed -n 's/.*text="\([^"]*\)".*/  the viewer says: \1/p' "$OUT/ui-${prefix}file-image-preview.xml" | head -3
            IMAGE_FAIL=$((IMAGE_FAIL + 1))
          fi
          frame_check "${prefix}file-image-preview bars" bars "$OUT/${prefix}file-image-preview.png" || true
          # The seeded photo is a gradient, so a viewer that drew nothing is one colour where
          # the picture should be, and an empty area has no words for the text check. The
          # threshold is 200 because the failed frame of run 52441205867 measured 42 colours
          # and the drawn frame 776: at 40 a screen showing nothing passed by one colour.
          frame_check "${prefix}file-image-preview drawn" variety-frac "$OUT/${prefix}file-image-preview.png" 0.06 0.21 0.94 0.62 200 || true
        else
          echo "the image's sheet offered no Open"
        fi
        back_to_list || sweep_miss "coming back from the image viewer left the app, so the steps after it would have run on whatever was in front"
      else
        echo "could not open the image's sheet"
      fi
      # Try again, proven by making the fetch fail and then letting it succeed: the sweep
      # trashes the photo while its row's sheet is open, so the viewer's first request is a
      # 404 and the screen has to say the server did not send the file, with the status it
      # got. Then the file is restored and the retry is pressed again, which must draw the
      # photo. That is the whole control: it says what failed, and pressing it really fetches.
      if [ -z "$prefix" ] && [ -n "$RETRY_ID" ]; then
        if scroll_until_label "zz-photo-retry.jpg" 8; then
          sleep 1
          if tap_desc "More about zz-photo-retry.jpg"; then
            sleep 2
            # Trash it with the sheet open and before the viewer asks for the bytes: the
            # sheet already holds the row's facts, so Open still works and the viewer's first
            # fetch is the one that fails. Trashing after the viewer had drawn proved nothing
            # and found no Try again to press, because the screen had succeeded
            # (run 52450170319).
            curl -s -b "$COOKIE" -X DELETE "http://127.0.0.1:8787/api/files/$RETRY_ID" >/dev/null || true
            sleep 1
            if tap_label "Open"; then
              sleep 3
              if tap_label "Try again"; then
                sleep 3
                capture "file-image-retry" "zz-photo-retry.jpg"
                if ! grep -qiF "could not be fetched from the server" "$OUT/ui-file-image-retry.xml" 2>/dev/null; then
                  echo "IMAGE RETRY FAILED: after the server refused the file the viewer did not say so (file-image-retry.png)"
                  sed -n 's/.*text="\([^"]*\)".*/  the viewer says: \1/p' "$OUT/ui-file-image-retry.xml" | head -3
                  IMAGE_FAIL=$((IMAGE_FAIL + 1))
                fi
                if ! grep -qiF "404" "$OUT/ui-file-image-retry.xml" 2>/dev/null; then
                  echo "IMAGE RETRY FAILED: the viewer did not report the status the server gave (file-image-retry.png)"
                  IMAGE_FAIL=$((IMAGE_FAIL + 1))
                fi
                # Now put the file back. The retry is pressed again, and the only honest
                # outcome is the photo itself: a control that says it will try again and
                # then does not is a label.
                curl -s -b "$COOKIE" -X POST "http://127.0.0.1:8787/api/trash/$RETRY_ID/restore" >/dev/null || true
                sleep 1
                if tap_label "Try again"; then
                  sleep 4
                  capture "file-image-retry-drawn" "zz-photo-retry.jpg"
                  if grep -qiF "Try again" "$OUT/ui-file-image-retry-drawn.xml" 2>/dev/null; then
                    echo "IMAGE RETRY FAILED: the retry after the file came back still shows a failure (file-image-retry-drawn.png)"
                    IMAGE_FAIL=$((IMAGE_FAIL + 1))
                  fi
                  frame_check "file-image-retry-drawn drawn" variety-frac "$OUT/file-image-retry-drawn.png" 0.06 0.21 0.94 0.62 200 || true
                else
                  sweep_miss "the viewer's retry was gone after the file came back"
                fi
              else
                sweep_miss "the viewer offered no Try again to press"
              fi
              back_to_list || sweep_miss "coming back from the retried viewer left the app"
            else
              sweep_miss "the retry photo's sheet offered no Open"
            fi
          else
            sweep_miss "could not open the retry photo's sheet"
          fi
        else
          sweep_miss "could not reach zz-photo-retry.jpg in the list"
        fi
      fi

      # A large text file. The whole file used to be decoded and laid out in one Text and
      # nothing said it was long, which is the gap alpha.21 shipped with; the notice is the
      # promise, so the capture requires it and the run is red without it.
      # Once, in the ordinary pass. The notice and the empty-file line are text, not layout,
      # so a second capture at 200% and a third in Trove adds no evidence and three more
      # chances to miss a row that sits further down a longer list (run 52319668603 lost the
      # ordinary selection shot and both viewer rows that way). The steps are skipped, not
      # counted as misses, in the other passes.
      if [ -z "$prefix" ]; then
        if scroll_to_desc "More about server.log" 8; then
          sleep 2
          if tap_label "Open"; then
            sleep 4
            capture "${prefix}file-big-preview" "Showing the first"
          else
            sweep_miss "the log's sheet offered no Open"
          fi
          press_back "sheet"
          sleep 1
        else
          sweep_miss "could not open the large log in the viewer"
        fi
        # An empty file used to draw nothing at all, which reads as a load that failed.
        if scroll_to_desc "More about notes-empty.txt" 8; then
          sleep 2
          if tap_label "Open"; then
            sleep 2
            capture "${prefix}file-empty-preview" "This file is empty"
          else
            sweep_miss "the empty file's sheet offered no Open"
          fi
          press_back "sheet"
          sleep 1
        else
          sweep_miss "could not open the empty file in the viewer"
        fi
      fi
      # Both image rows on one frame: the one whose thumbnail the server can make, and the
      # one it cannot. Without them side by side, "the row shows an icon" proves nothing -
      # it is equally consistent with the picture having worked and the icon never being
      # drawn, which is the defect this step exists for.
      if scroll_until_desc "More about photo-of-the-roof-broken.jpg" 8; then
        sleep 1
        capture "${prefix}files-image-rows" "photo-of-the-roof-broken.jpg"
        # The filename is the one string every screen about this file carries, so on its own
        # it proves nothing: run 52363197535 photographed the row's facts sheet and passed,
        # because the sheet's title is the same name. What only the list has is both rows,
        # and what only the sheet has is its own words. Absence is the half of the assertion
        # that catches the wrong screen.
        if [ -f "$OUT/ui-${prefix}files-image-rows.xml" ]; then
          for want in photo-of-the-roof.jpg photo-of-the-roof-broken.jpg; do
            grep -qF "$want" "$OUT/ui-${prefix}files-image-rows.xml" \
              || sweep_miss "${prefix}files-image-rows: $want is not in the frame"
          done
          for wrong in "Move to trash" "sha256"; do
            if grep -qF "$wrong" "$OUT/ui-${prefix}files-image-rows.xml"; then
              sweep_miss "${prefix}files-image-rows shows a facts sheet (it carries \"$wrong\"), not the list"
            fi
          done
        fi
      else
        sweep_miss "${prefix}files-image-rows: ${SCROLL_WHY:-could not bring the two image rows into view}"
      fi
      # The other half of the same promise, once, in the ordinary pass: a file whose bytes
      # are not an image gets the sentence that says so, and a way to try again. The seeded
      # broken image is random bytes under a .jpg name, so this is the one screen where
      # "not an image" is a claim the app established rather than guessed.
      if [ -z "$prefix" ]; then
        if tap_desc "More about photo-of-the-roof-broken.jpg"; then
          sleep 2
          if tap_label "Open"; then
            sleep 3
            capture "file-broken-preview" "photo-of-the-roof-broken.jpg"
            if ! grep -qiF "is not an image this app can draw" "$OUT/ui-file-broken-preview.xml" 2>/dev/null; then
              echo "IMAGE SENTENCE FAILED: a file that is not an image did not say so (file-broken-preview.png)"
              sed -n 's/.*text="\([^"]*\)".*/  the viewer says: \1/p' "$OUT/ui-file-broken-preview.xml" | head -3
              IMAGE_FAIL=$((IMAGE_FAIL + 1))
            fi
            if ! grep -qiF "Try again" "$OUT/ui-file-broken-preview.xml" 2>/dev/null; then
              echo "IMAGE RETRY FAILED: the not-an-image screen offered no way to try again (file-broken-preview.png)"
              IMAGE_FAIL=$((IMAGE_FAIL + 1))
            fi
            back_to_list || sweep_miss "coming back from the not-an-image viewer left the app"
          else
            sweep_miss "the broken image's sheet offered no Open"
          fi
        else
          sweep_miss "could not open the broken image's sheet"
        fi
      fi
      # A PDF the app draws itself, and a PDF it cannot open. The viewer renders pages with the
      # platform's renderer rather than handing the file to another app, so the frame has to
      # show a page and the pager has to work; receipt-0042.pdf is random bytes and has to be
      # refused in a sentence rather than a blank screen.
      if [ -z "$prefix" ]; then
        # A PDF the app draws itself, and a PDF it cannot open. Reached through the app's own
        # search box, not by scrolling to a row: the setup for these three steps broke twice on
        # where the row sat, and a test whose setup depends on list order breaks again the next
        # time a fixture is added.
        # The keyboard question, asked once and answered in the log either way.
        keyboard_tap_proof
        if list_at_root; then
          if open_file_sheet "real-doc.pdf"; then
            sleep 2
            if tap_label "Open"; then
              sleep 4
              if capture "file-pdf-preview" "Page 1 of 2"; then
                frame_check "file-pdf-preview drawn" variety-frac "$OUT/file-pdf-preview.png" 0.10 0.12 0.90 0.60 25 || true
                if tap_label "Next page"; then
                  sleep 3
                  capture "file-pdf-page-2" "Page 2 of 2"
                  frame_check "file-pdf-page-2 drawn" variety-frac "$OUT/file-pdf-page-2.png" 0.10 0.12 0.90 0.60 25 || true
                else
                  sweep_miss "the PDF viewer offered no Next page"
                fi
              else
                # The frame that showed "Drawing page 1 of 2…" for ever, with no page and no
                # reason anywhere, is why this branch exists.
                sweep_miss "the PDF viewer never drew page 1 of 2"
                pdf_failure_reason
                adb exec-out screencap -p > "$OUT/file-pdf-preview-failure.png" || true
              fi
              back_to_list || sweep_miss "coming back from the PDF viewer left the app"
            else
              sweep_miss "the PDF's sheet offered no Open"
            fi
          else
            sweep_miss "could not open the PDF's sheet: ${SHEET_WHY}"
          fi
        else
          sweep_miss "${LIST_WHY:-could not get back to the Files list for real-doc.pdf}"
        fi
        # A document long enough that opening it is a wait: 300 pages, about 7 MB. Two things
        # a two-page fixture could never answer are here - what the viewer says between the tap
        # and the first drawn page, and whether a document that long is held one page at a time.
        # The sentence is proved twice over: the capture only happens on a dump that carries it,
        # and the dump is grepped here as well.
        if list_at_root; then
          # The wait first, on a document whose copy takes about a second: big-doc.pdf is 27 MB.
          # The 300-page fixture answers paging and memory below; a 6.8 MB file opens too fast for
          # its own "Opening ..." sentence to be photographed, which is a race, not a defect, and
          # three runs lost it (52969240519, 52980414331 - the page was already drawn at the first
          # dump). The sentence is a claim about a slow open, so the fixture is a slow open.
          if open_file_sheet "big-doc.pdf"; then
            sleep 2
            if tap_label "Open"; then
              # Two sentences say what the viewer is doing and either one proves the wait is
              # named: "Opening big-doc.pdf" while the file is copied, then "Drawing page 1 of
              # 30" once the renderer has it. Which one a dump catches is a matter of a few
              # hundred milliseconds (run 53001577943 found the first and photographed the
              # second), so the check asks for the opening sentence and falls back to the
              # drawing one. Neither: red.
              if capture "file-pdf-opening" "Opening big-doc.pdf"; then
                if grep -qF "Opening big-doc.pdf" "$OUT/ui-wait-found.xml"; then
                  echo "PDF WAIT SENTENCE OK: the screen named the file it was opening while it worked"
                else
                  echo "PDF WAIT SENTENCE FAILED: the frame was taken on [Opening big-doc.pdf] but the dump that found it does not carry the line"
                  STATUS=1
                fi
              elif capture "file-pdf-opening" "Drawing page 1 of 30"; then
                echo "PDF WAIT SENTENCE OK (drawing state): the copy was over before the first dump, and the screen named the page it was drawing"
              else
                pdf_failure_reason
                adb exec-out screencap -p > "$OUT/file-pdf-opening-failure.png" || true
              fi
              back_to_list || sweep_miss "coming back from the opening capture left the app"
            else
              sweep_miss "big-doc.pdf's sheet offered no Open"
            fi
          else
            sweep_miss "could not open big-doc.pdf's sheet: ${SHEET_WHY}"
          fi
          if list_at_root; then
            if open_file_sheet "long-doc.pdf"; then
              sleep 2
              if tap_label "Open"; then
                capture "file-pdf-long" "Page 1 of 300"
                frame_check "file-pdf-long drawn" variety-frac "$OUT/file-pdf-long.png" 0.10 0.12 0.90 0.60 25 || true
                # The viewer is open on page 1 of a 300-page document: this is the only place in
                # the run where the memory claim can be measured, so it is measured here.
                pdf_memory_proof
                back_to_list || sweep_miss "coming back from the long PDF left the app"
              else
                sweep_miss "the long PDF's sheet offered no Open"
              fi
            else
              sweep_miss "could not open the long PDF's sheet: ${SHEET_WHY}"
            fi
          else
            sweep_miss "${LIST_WHY:-could not get back to the Files list for long-doc.pdf}"
          fi
        else
          sweep_miss "${LIST_WHY:-could not get back to the Files list for big-doc.pdf}"
        fi
        # The third sentence: a real image format, cut short.
        if list_at_root; then
          if open_file_sheet "truncated-photo.png"; then
            sleep 2
            if tap_label "Open"; then
              sleep 4
              # The sentence is the requirement, not the file name. The name is also a row on
              # the list behind the viewer, so a capture that asked for it passed on the list:
              # run 53011011785 photographed the open viewer and kept a dump of the Files list,
              # then failed the sentence check against that dump. Asking for the sentence means
              # the poll can only succeed on the screen that says it.
              # This fixture decodes into a bitmap with nothing visible in it, so its sentence is
              # the nothing-visible one; "could not decode it" is kept for a decoder that refuses
              # and is accepted too, because both are honest and both are words on the screen.
              if capture "file-truncated-preview" "nothing visible in it"; then
                echo "IMAGE SENTENCE OK: an image that decodes into nothing visible says so"
              elif capture "file-truncated-preview" "could not decode it"; then
                echo "IMAGE SENTENCE OK (refused): the decoder said no and the screen said so"
              else
                echo "IMAGE SENTENCE FAILED: a truncated image did not get the decode sentence (file-truncated-preview.png)"
                IMAGE_FAIL=$((IMAGE_FAIL + 1))
              fi
              back_to_list || sweep_miss "coming back from the truncated image's viewer left the app"
            else
              sweep_miss "the truncated image's sheet offered no Open"
            fi
          else
            sweep_miss "could not open the truncated image's sheet: ${SHEET_WHY}"
          fi
        else
          sweep_miss "${LIST_WHY:-could not get back to the Files list for truncated-photo.png}"
        fi
        # The file that is not a PDF at all.
        if list_at_root; then
          if open_file_sheet "receipt-0042.pdf"; then
            sleep 2
            if tap_label "Open"; then
              sleep 4
              capture "file-notpdf-preview" "receipt-0042.pdf"
              if ! grep -qiF "could not open it as a PDF" "$OUT/ui-file-notpdf-preview.xml" 2>/dev/null; then
                echo "PDF SENTENCE FAILED: a file that is not a PDF was not refused in a sentence (file-notpdf-preview.png)"
                IMAGE_FAIL=$((IMAGE_FAIL + 1))
              fi
              back_to_list || sweep_miss "coming back from the not-a-PDF viewer left the app"
            else
              sweep_miss "the not-a-PDF file's sheet offered no Open"
            fi
          else
            sweep_miss "could not open the not-a-PDF file's sheet"
          fi
        else
          sweep_miss "${LIST_WHY:-could not get back to the Files list for receipt-0042.pdf}"
        fi
      fi
      scroll_to_top
      select_bar_shot "${prefix}selection"
      if tap_desc "Switch to grid"; then
        sleep 2
        # The grid was required to show the row that had just been tapped, and a grid is not a
        # list: the file that was last tapped is usually below the fold, so the frame was kept
        # as unverified while being a perfectly good picture of the grid (run 52390851805). The
        # marker the grid does have, and the list does not, is the toggle itself.
        capture "${prefix}files-grid" "Switch to list"
        # The toggle lives in the toolbar, which scrolls away with the cards: a tap that cannot
        # see it said "could not switch back to the list" about a list that was one swipe up.
        scroll_to_top
        tap_desc "Switch to list" || echo "could not switch back to the list"

        sleep 1
      else
        sweep_miss "no view toggle on Files, the grid was not captured"
      fi
      # Inside a folder is a different header: the crumb trail, the chevron and the
      # way back out only exist there, and nothing used to photograph it. "Files" is
      # the trail's root, so a folder capture that shows only the bar's Files label
      # is caught by looking at the shot, not by this string.
      if tap_label "Archive"; then
        sleep 2
        capture "${prefix}folder-trail" "Archive"
        press_back "folder trail"
        sleep 1
      else
        sweep_miss "could not open the Archive folder, the trail was not captured"
      fi
    fi
  done
}

# Back is a claim a screenshot can test, so it is tested rather than reasoned about:
# open a destination, press system back, and read the screen that comes back. A tap
# that misses is SKIPPED (a harness fault); a screen that comes back wrong is FAIL.
#
# The string it greps for has to be one uiautomator actually reports. "Search this
# folder" is the search field's placeholder and never appears in the dump, so two
# probes read as failures on 2026-12-14 while their screenshots showed Files both
# times. "Upload" is the Files header's action and exists nowhere else, so it is
# what the probe asserts on; the label it prints stays readable.
BACK_FAIL=0
# A proof that could not run produced no evidence. Every skip is recorded here and fails the
# run at the end: this script exists to say whether a build's screens are evidence, and "we
# did not get that far" is not an answer to that question.
PROOFS_SKIPPED=""
skip_proof() { PROOFS_SKIPPED="${PROOFS_SKIPPED}${PROOFS_SKIPPED:+, }$1"; }
back_probe() {
  local where=$1 want=$2 shot=$3 label=${4:-$2}
  if ! tap_label "$where"; then
    echo "BACK PROBE SKIPPED: could not open $where"
    skip_proof "back probe ($where)"
    return 0
  fi
  sleep 2
  press_back "sheet"
  # wait_text re-dumps until the text appears, so a dump taken mid-transition no longer
  # reads as a wrong screen.
  if wait_text "$want" 15; then
    cp "$OUT/ui.xml" "$OUT/ui-back.xml" 2>/dev/null || true
  else
    # Whatever did come back is the evidence, so it is dumped as well as photographed:
    # a stale ui-back.xml from an earlier probe must never decide this one.
    adb shell rm -f /sdcard/ui.xml >/dev/null 2>&1 || true
    adb shell uiautomator dump /sdcard/ui.xml >/dev/null 2>&1 || true
    adb shell cat /sdcard/ui.xml 2>/dev/null > "$OUT/ui-back.xml" || true
  fi
  adb exec-out screencap -p > "$OUT/$shot.png" || true
  if grep -qF "$want" "$OUT/ui-back.xml" 2>/dev/null; then
    echo "BACK PROBE PASS: back from $where showed [$label] ($shot.png)"
  else
    echo "BACK PROBE FAIL: back from $where did not show [$label] ($shot.png)"
    BACK_FAIL=1
  fi
}

# Settings, then the two screens that live behind it.
shoot_settings() {
  local prefix=$1
  tap_label "Settings" || { echo "could not open Settings"; return 1; }
  sleep 2
  capture "${prefix}settings" "Design"
  # The Storage tiles are below the fold, and they are numbers: shoot them where
  # they can be read against server-settings.json in the same artifact.
  adb shell input swipe 540 1600 540 700 300 >/dev/null 2>&1 || true
  sleep 1
  adb shell input swipe 540 1600 540 700 300 >/dev/null 2>&1 || true
  sleep 1
  adb exec-out screencap -p > "$OUT/${prefix}settings-storage.png"
  echo "captured ${prefix}settings-storage.png"
  # And the bottom of the screen, where This device sits. The Storage frames stop above it, so
  # a change down there could ship with no picture of it at all: alpha.29's device name was
  # below the fold in every Settings frame the run wrote.
  # Reach the section by its own label instead of guessing at swipes: two long swipes ran past it
  # to the danger zone (run 52788040957) and one short swipe landed above it (run 52806037026).
  # The label is the thing the frame has to contain, so the scroll searches for it, bounded.
  scroll_to_label "Device name" 6 || echo "could not reach the Device name row"
  sleep 1
  adb exec-out screencap -p > "$OUT/${prefix}settings-device.png"
  echo "captured ${prefix}settings-device.png"
  # The frame has to contain the section it exists for. Run 52788040957 scrolled past it to the
  # danger zone and the capture still counted as a frame.
  rect_check "$prefix-settings-device" "" "This device" || echo "SETTINGS DEVICE FRAME WRONG: ${prefix}settings-device.png does not show the This device section"
  # Webhooks is the bar's now and is photographed from the bar by shoot_tabs and text_sweep.
  # The Settings row that used to open it is gone, and so is the scroll to the word: with a
  # bar label carrying it, scrolling would stop at the bar's own copy, which is always on
  # screen, and the capture would photograph Settings under the Webhooks name.
  # Back through the bar, not the Back key: the app switches tabs rather than
  # stacking them, so Back from a tab leaves the app and every later tap fails.
  tap_label "Settings" || true
  sleep 2
  scroll_to_label "Backups" || echo "no Backups row in Settings"
  sleep 2
  capture "${prefix}backups" "Camera backup"
  tap_label "Settings" || true
  sleep 2
}

# The acceptance item is "an interrupted upload resumes", and the thing in a person's
# hand is a phone on a network that drops. This runs the phone's own upload, cuts the
# network mid-flight, reloads the app the way the drop zone promises, restores the
# network, and then asks the server for the bytes: the sha256 it stored has to equal the
# sha256 of the file that was on the device. Both screenshots are evidence for a person
# rather than for the protocol: what the transfer said before the drop and after.
RESUME_FAIL=0
resume_test() {
  local name=resume-big.bin cookie local_sha bytes got id i waited
  cookie=$(curl -s -i -X POST -H 'content-type: application/json' -d '{"password":"benchpass"}' \
    http://127.0.0.1:8787/api/auth/login | awk 'tolower($1)=="set-cookie:"{print $2}' | cut -d';' -f1)
  # 256 MiB, so the upload is still moving when the network goes away. At 8 MiB the
  # first version of this proof finished the upload before the cut and then "passed" a
  # resume that never happened: the screenshot showed "8.0 MB uploaded in 00:01" while
  # the log claimed a dropped network. The check below makes that impossible to repeat.
  head -c 268435456 /dev/urandom > "/tmp/$name"
  local_sha=$(sha256sum "/tmp/$name" | cut -d' ' -f1)
  adb push "/tmp/$name" "/data/local/tmp/$name" >/dev/null 2>&1 || { echo "RESUME SKIPPED: could not push the file"; skip_proof "resume proof (could not push the file)"; return 0; }
  adb shell "run-as $PKG mkdir -p files/share" >/dev/null 2>&1 || true
  adb shell "run-as $PKG sh -c 'cat /data/local/tmp/$name > files/share/$name'" >/dev/null 2>&1 || true
  echo "resume: device file sha256 $local_sha"
  share_big() {
    adb shell am start -a android.intent.action.SEND -t application/octet-stream \
      --eu android.intent.extra.STREAM "content://$PKG.fileprovider/share/$name" \
      --grant-read-uri-permission -n "$PKG/com.kokofiles.app.MainActivity" >/dev/null 2>&1 || true
  }
  on_server() {
    curl -s -b "$cookie" "http://127.0.0.1:8787/api/files?path=/" | grep -q "$name"
  }
  share_big
  # Wait until the transfer row is actually on screen: the first version photographed
  # the file list one second in, before the row existed, so the "progress before the
  # drop" evidence showed no progress at all.
  for i in $(seq 1 20); do
    adb shell rm -f /sdcard/ui.xml >/dev/null 2>&1 || true
    adb shell uiautomator dump /sdcard/ui.xml >/dev/null 2>&1 || true
    adb shell cat /sdcard/ui.xml 2>/dev/null > "$OUT/ui-resume.xml" || true
    if grep -qF "$name" "$OUT/ui-resume.xml"; then break; fi
    sleep 0.5
  done
  adb exec-out screencap -p > "$OUT/resume-before-drop.png" || true
  echo "captured resume-before-drop.png (the transfer while it is moving)"
  # Both radios. Turning off wifi alone left the emulator's mobile data up, so the
  # upload could keep going over 3G and "recovered after the network came back" would
  # have been a claim about a network that never went away.
  adb shell svc wifi disable >/dev/null 2>&1 || true
  adb shell svc data disable >/dev/null 2>&1 || true
  sleep 2
  if adb shell "ping -c 1 -W 1 10.0.2.2" >/dev/null 2>&1; then
    echo "RESUME PROOF INVALID: the device can still reach the server after the network was cut"
    RESUME_FAIL=1
    return 1
  fi
  echo "resume: wifi and mobile data off, and the device cannot reach the host"
  # The interruption has to interrupt something. If the whole file is already on the
  # server, the drop proved nothing and saying PASS would be a lie with a screenshot.
  if on_server; then
    echo "RESUME PROOF INVALID: the upload had already finished before the network was cut"
    RESUME_FAIL=1
    return 1
  fi
  sleep 6
  adb exec-out screencap -p > "$OUT/resume-dropped.png" || true
  # What the row actually says with the network gone. Read from the dump rather than
  # described, because the copy in this report has to be the copy on the screen.
  adb shell rm -f /sdcard/ui.xml >/dev/null 2>&1 || true
  adb shell uiautomator dump /sdcard/ui.xml >/dev/null 2>&1 || true
  adb shell cat /sdcard/ui.xml 2>/dev/null > "$OUT/ui-dropped.xml" || true
  paused_line=$(tr '<' '\n' < "$OUT/ui-dropped.xml" 2>/dev/null \
    | grep -o 'text="Paused[^"]*"' | head -1 | sed 's/^text="//;s/"$//')
  if [ -n "$paused_line" ]; then
    echo "resume: the row says \"$paused_line\""
  else
    echo "resume: the row shows no paused state; here is what it does show"
    tr '<' '\n' < "$OUT/ui-dropped.xml" 2>/dev/null | grep -o 'text="[^"]*"' | head -12 | sed 's/^/  /'
  fi
  echo "captured resume-dropped.png (what the app says with the network gone)"
  adb shell svc data enable >/dev/null 2>&1 || true
  adb shell svc wifi enable >/dev/null 2>&1 || true
  echo "resume: network back"
  # Does it pick itself up? Give it a minute before any human step.
  waited=0
  while [ $waited -lt 60 ] && ! on_server; do sleep 3; waited=$((waited + 3)); done
  if on_server; then
    echo "resume: the upload finished on its own $waited s after the network came back"
  elif tap_label "Continue"; then
    # The button the paused row offers, pressed the way a person would press it.
    echo "resume: the row offered Continue; pressing it"
    waited=0
    while [ $waited -lt 60 ] && ! on_server; do sleep 3; waited=$((waited + 3)); done
    if on_server; then
      echo "resume: it finished $waited s after Continue was pressed"
    else
      echo "resume: Continue did not finish it in ${waited}s"
    fi
  else
    # The acceptance item says "reload, finish", so the reload is tested before any
    # human step: the app is killed and started again with the network up, and the
    # queue written to disk is what has to pick the upload back up.
    echo "resume: it did not finish on its own in ${waited}s; reloading the app"
    adb shell am force-stop "$PKG" >/dev/null 2>&1 || true
    sleep 2
    adb shell am start -W -n "$PKG/com.kokofiles.app.MainActivity" >/dev/null 2>&1 || true
    waited=0
    while [ $waited -lt 90 ] && ! on_server; do sleep 3; waited=$((waited + 3)); done
    if on_server; then
      echo "resume: it finished $waited s after the app was reloaded"
    else
      echo "resume: it did not finish after the reload in ${waited}s; choosing the same file again"
      share_big
      waited=0
      while [ $waited -lt 90 ] && ! on_server; do sleep 3; waited=$((waited + 3)); done
    fi
  fi
  adb exec-out screencap -p > "$OUT/resume-finished.png" || true
  echo "captured resume-finished.png (the end state a person sees)"
  id=$(curl -s -b "$cookie" "http://127.0.0.1:8787/api/files?path=/" \
    | python3 -c "import json,sys
try:
    payload=json.load(sys.stdin)
except Exception:
    payload=[]
files = payload.get('files', payload) if isinstance(payload, dict) else payload
print(next((f['id'] for f in files if f.get('name')=='$name'), ''))" 2>/dev/null)
  if [ -z "$id" ]; then
    echo "RESUME PROOF FAIL: $name never reached the server"
    RESUME_FAIL=1
    return 1
  fi
  curl -s -b "$cookie" "http://127.0.0.1:8787/api/files/$id" > "/tmp/$name.back"
  got=$(sha256sum "/tmp/$name.back" | cut -d' ' -f1)
  bytes=$(stat -c%s "/tmp/$name.back")
  echo "resume: server holds $bytes bytes, sha256 $got"
  if [ "$got" = "$local_sha" ] && [ "$bytes" = "268435456" ]; then
    echo "RESUME PROOF PASS: the bytes on the server are the bytes that were on the phone"
    return 0
  fi
  echo "RESUME PROOF FAIL: the bytes on the server are not the bytes that were on the phone"
  RESUME_FAIL=1
  return 1
}

SHARE_FAIL=0
# before the tab sweep: a share has to be uploaded, and the shot proves it landed
# A second share, with a password, so the Shares screen has two rows: the divider
# between them and the password badge are the two things that row item was about, and
# one share could never show either.
if share_test; then
  cookie=$(curl -s -i -X POST -H 'content-type: application/json' -d '{"password":"benchpass"}' \
    http://127.0.0.1:8787/api/auth/login | awk 'tolower($1)=="set-cookie:"{print $2}' | cut -d';' -f1)
  second_id=$(curl -s -b "$cookie" "http://127.0.0.1:8787/api/files?path=/" \
    | python3 -c "import json,sys
try: payload=json.load(sys.stdin)
except Exception: payload=[]
rows = payload.get('files', payload) if isinstance(payload, dict) else payload
print(next((f['id'] for f in rows if f.get('name')=='budget-2026.csv'), ''))" 2>/dev/null)
  if [ -n "$second_id" ]; then
    curl -s -b "$cookie" -X POST -H 'content-type: application/json' \
      -d "{\"file_id\":\"$second_id\",\"password\":\"bench\"}" http://127.0.0.1:8787/api/shares > /dev/null \
      && echo "a second share (password protected) was created for the Shares screen"
  else
    echo "could not find budget-2026.csv, so the Shares screen keeps one row"
  fi
  tap_label "Shares" >/dev/null 2>&1 || true
  sleep 2
  tap_label "Files" >/dev/null 2>&1 || true
  sleep 3
  if scroll_until_desc "More about shared-from-another-app.txt" 8; then
    capture "shared-file-files" "shared-from-another-app.txt"
  else
    sweep_miss "shared-file-files: could not bring the shared file row into view"
  fi
else
  # Sharing a file from another app is one of the two ways a file gets in. A failed share
  # used to print "SHARE FAILED" and let the run carry on to a green summary.
  SHARE_FAIL=1
fi
resume_test || true

# What the device list says a device is, from the list itself rather than from the app's
# screen: the app's own pairing made a row, and a claim that sends no platform makes another.
# The server used to fill that field with "android" for every claim that said nothing, which
# is why every device read Android whatever it was.
PAIR_PROBE_COOKIE=$(curl -s -i -X POST -H 'content-type: application/json' -d '{"password":"benchpass"}' \
  http://127.0.0.1:8787/api/auth/login | awk 'tolower($1)=="set-cookie:"{print $2}' | cut -d';' -f1)
PAIR_FAIL=0
if ! python3 scripts/android-pair-probe.py http://127.0.0.1:8787 "$PAIR_PROBE_COOKIE"; then
  PAIR_FAIL=1
fi

shoot_tabs ""

# The web client's phone layout is 360 dp wide and every app frame so far is 411 dp: 1080 px
# on this panel at density 420. Two different widths are not a comparison, so the list is
# photographed once at 360 dp - density 480 on the same panel - and the width is printed with
# it instead of assumed. The density is put back immediately: every later frame is a 411 dp
# frame and a forgotten override would quietly relabel all of them.
adb shell wm density 480 >/dev/null 2>&1 || true
sleep 3
ensure_nav_bar
tap_label "Files" >/dev/null 2>&1 || true
sleep 3
DENSITY=$(adb shell wm density | tail -1 | sed 's/.*: //' | tr -d '\r')
PANEL=$(adb shell wm size | tail -1 | sed 's/.*: //' | tr -d '\r')
echo "files-360: ${PANEL} at density ${DENSITY} = $(( ${PANEL%x*} * 160 / ${DENSITY:-1} )) dp wide"
capture "files-360" "Name"
# And the grid at the same width, with an image card in view. The empty-space question is
# about a thumbnail well with a picture in it, and every grid frame so far has held folders
# and a CSV: a well full of glyphs says nothing about a well with a photo in it.
if tap_desc "Switch to grid"; then
  sleep 2
  if scroll_until_desc "photo-of-the-roof.jpg" 8; then
    # The toolbar scrolls away with the cards, so "Switch to list" is not a marker that
    # survives bringing a card into view: run 52400105530 kept this frame as unverified while
    # it was a good picture of the grid. What the frame must carry is both image cards - the
    # one whose thumbnail the server can make and the one it cannot - and what it must not
    # carry is the facts sheet's own words.
    capture "files-360-grid" "photo-of-the-roof.jpg"
    if [ -f "$OUT/ui-files-360-grid.xml" ]; then
      for want in photo-of-the-roof.jpg photo-of-the-roof-broken.jpg; do
        grep -qF "$want" "$OUT/ui-files-360-grid.xml" \
          || sweep_miss "files-360-grid: $want is not in the frame"
      done
      for wrong in "Move to trash" "sha256"; do
        if grep -qF "$wrong" "$OUT/ui-files-360-grid.xml"; then
          sweep_miss "files-360-grid shows a facts sheet (it carries \"$wrong\"), not the grid"
        fi
      done
    fi
  else
    sweep_miss "files-360-grid: ${SCROLL_WHY:-could not bring the image card into view}"
  fi
  scroll_to_top
  tap_desc "Switch to list" || echo "could not switch back to the list"
  sleep 1
  remembered_view_proof
  upgrade_probe
else
  sweep_miss "no view toggle on Files, the grid at 360 dp was not captured"
fi
adb shell wm density reset >/dev/null 2>&1 || true
sleep 3
ensure_nav_bar
tap_label "Files" >/dev/null 2>&1 || true
sleep 2

# The rail. The app draws it at 600dp and wider, and every frame this harness had ever taken
# was a phone frame, so the first thing a tablet sees had never been photographed or checked.
# Density 240 puts this panel at 720dp wide; the six destinations are the same six words in
# both shapes, so the dump is read by where they sit (scripts/android-nav-shape.py), not by
# what they say.
adb shell wm density 240 >/dev/null 2>&1 || true
sleep 3
adb shell am force-stop "$PKG" >/dev/null 2>&1 || true
adb shell am start -W -n "$PKG/com.kokofiles.app.MainActivity" >/dev/null 2>&1 || true
sleep 4
RAIL_DENSITY=$(adb shell wm density | tail -1 | sed 's/.*: //' | tr -d '\r')
RAIL_PANEL=$(adb shell wm size | tail -1 | sed 's/.*: //' | tr -d '\r')
RAIL_W=${RAIL_PANEL%x*}; RAIL_H=${RAIL_PANEL#*x}
echo "rail: ${RAIL_PANEL} at density ${RAIL_DENSITY} = $(( RAIL_W * 160 / ${RAIL_DENSITY:-1} )) dp wide"
capture "files-rail" "Name"
if [ -f "$OUT/ui-files-rail.xml" ]; then
  python3 scripts/android-nav-shape.py "$OUT/ui-files-rail.xml" "$RAIL_W" "$RAIL_H" rail \
    || sweep_miss "the wide window drew a bottom bar, not a rail"
  python3 scripts/android-nav-fit.py "$OUT/ui-files-rail.xml" 12 \
    || sweep_miss "a destination's name is cut off in the rail"
fi
# Two more screens from the rail, so this is not one screen's accident.
if tap_label "Webhooks"; then
  sleep 2
  capture "webhooks-rail" "No tokens yet"
else
  sweep_miss "could not open Webhooks from the rail"
fi
if tap_label "Settings"; then
  sleep 2
  capture "settings-rail" "Design"
  if [ -f "$OUT/ui-settings-rail.xml" ]; then
    python3 scripts/android-nav-shape.py "$OUT/ui-settings-rail.xml" "$RAIL_W" "$RAIL_H" rail \
      || sweep_miss "the rail was not the rail on Settings"
  fi
else
  sweep_miss "could not open Settings from the rail"
fi
# The rail at a text scale the harness had never shot. Every rail frame in this pass was at
# 100% or 200%, and the two steps the system offers between them - 120% and 150% - were never
# photographed: a column that fits the six names at 200% is not automatically the one that fits
# at 150%, because a label's weight and the row's padding grow together and the tightest fit can
# sit in the middle. Each capture gets the same two checks the other rail frames get, so a
# clipped or ellipsised name fails the run instead of being described in a report.
rail_scale_shot() {
  local scale=$1 name=$2
  adb shell settings put system font_scale "$scale" >/dev/null 2>&1 || true
  sleep 2
  adb shell am force-stop "$PKG" >/dev/null 2>&1 || true
  adb shell am start -W -n "$PKG/com.kokofiles.app.MainActivity" >/dev/null 2>&1 || true
  sleep 4
  ensure_nav_bar
  capture "$name" "Name"
  if [ -f "$OUT/ui-$name.xml" ]; then
    python3 scripts/android-nav-shape.py "$OUT/ui-$name.xml" "$RAIL_W" "$RAIL_H" rail \
      || sweep_miss "at ${scale}x text the wide window drew a bottom bar, not a rail"
    python3 scripts/android-nav-fit.py "$OUT/ui-$name.xml" 12 \
      || sweep_miss "at ${scale}x text a destination's name is cut off in the rail"
  fi
}
rail_scale_shot 1.2 files-rail-120
rail_scale_shot 1.5 files-rail-150
# And the rail at 200% text. A rail that works at the normal scale and breaks at 200% is a
# real defect for anyone who needs the larger text, and the wide window is the one place the
# six labels have a column to themselves. The rectangle check runs on the capture, so a
# clipped or ellipsised label fails the run rather than being described in a report.
adb shell settings put system font_scale 2.0 >/dev/null 2>&1 || true
sleep 2
adb shell am force-stop "$PKG" >/dev/null 2>&1 || true
adb shell am start -W -n "$PKG/com.kokofiles.app.MainActivity" >/dev/null 2>&1 || true
sleep 4
capture "files-rail-200" "Name"
if [ -f "$OUT/ui-files-rail-200.xml" ]; then
  python3 scripts/android-nav-shape.py "$OUT/ui-files-rail-200.xml" "$RAIL_W" "$RAIL_H" rail \
    || sweep_miss "at 200% text the wide window drew a bottom bar, not a rail"
  # And whether each name still fits the column it is in: a name clipped to "Webh..." is a
  # destination nobody can read, and the shape check cannot see it. 12px is the rail's 4dp of
  # padding on each side at this pass's 240dpi.
  python3 scripts/android-nav-fit.py "$OUT/ui-files-rail-200.xml" 12 \
    || sweep_miss "at 200% text a destination's name is cut off in the rail"
fi
adb shell settings put system font_scale 1.0 >/dev/null 2>&1 || true
sleep 2
adb shell wm density reset >/dev/null 2>&1 || true
sleep 3
adb shell am force-stop "$PKG" >/dev/null 2>&1 || true
adb shell am start -W -n "$PKG/com.kokofiles.app.MainActivity" >/dev/null 2>&1 || true
sleep 4
ensure_nav_bar
tap_label "Files" >/dev/null 2>&1 || true
sleep 2

# The dark theme. The app has carried the design since the first build and no run had ever
# photographed it, so "the app has a dark theme" was a claim nothing measured. The switch is
# the Theme row in Settings; the frames are then measured by mean luma, and the switch is put
# back to System with a frame that proves the light screen came back.
tap_label "Settings" >/dev/null 2>&1 || true
sleep 2
if tap_label "Dark"; then
  sleep 3
  tap_label "Files" >/dev/null 2>&1 || true
  sleep 3
  capture "files-dark" "Name"
  frame_check "files-dark darkness" darkness "$OUT/files-dark.png" 0.06 0.15 0.94 0.75 dark 100 || true
  if tap_label "Webhooks"; then
    sleep 2
    capture "webhooks-dark" "No tokens yet"
    frame_check "webhooks-dark darkness" darkness "$OUT/webhooks-dark.png" 0.06 0.15 0.94 0.75 dark 100 || true
  else
    sweep_miss "could not open Webhooks in the dark theme"
  fi
  # The rest of the tabs and the one Settings page that scrolls. "The app has a dark theme" was
  # measured on two screens out of six; a screen that is light in the dark theme is a white flash
  # in a dark room, and nothing here had ever photographed the others. Each is the same capture and
  # the same mean-luma check the two above get, and each is added to EXPECTED_FRAMES so a run that
  # stops producing them goes red rather than quieter.
  for pair in "Shares:shares-dark:LINKS ANYONE CAN OPEN" "Trash:trash-dark:Trash"; do
    label=$(echo "$pair" | cut -d: -f1)
    name=$(echo "$pair" | cut -d: -f2)
    want=$(echo "$pair" | cut -d: -f3)
    if tap_label "$label"; then
      sleep 2
      capture "$name" "$want"
      frame_check "$name darkness" darkness "$OUT/$name.png" 0.06 0.15 0.94 0.75 dark 100 || true
    else
      sweep_miss "could not open $label in the dark theme"
    fi
  done
  if tap_label "Settings"; then
    sleep 2
    capture "settings-dark" "Design"
    frame_check "settings-dark darkness" darkness "$OUT/settings-dark.png" 0.06 0.15 0.94 0.75 dark 100 || true
    # The Backups row is below the fold on Settings: tap_label alone looked for it in a dump
    # that had not composed it, which is why run 53148148228 reported "could not open Backups in
    # the dark theme" and the frame went missing. scroll_to_label is what the light-theme step
    # above uses for the same row.
    if scroll_to_label "Backups" && tap_label "Backups"; then
      sleep 2
      capture "backups-dark" "Camera backup"
      frame_check "backups-dark darkness" darkness "$OUT/backups-dark.png" 0.06 0.15 0.94 0.75 dark 100 || true
      tap_label "Settings" >/dev/null 2>&1 || true
      sleep 2
    else
      sweep_miss "could not open Backups in the dark theme"
    fi
  else
    sweep_miss "could not open Settings in the dark theme"
  fi
  tap_label "Settings" >/dev/null 2>&1 || true
  sleep 2
  if tap_label "System"; then
    sleep 3
    tap_label "Files" >/dev/null 2>&1 || true
    sleep 3
    capture "files-light-restored" "Name"
    frame_check "files-light-restored darkness" darkness "$OUT/files-light-restored.png" 0.06 0.15 0.94 0.75 light 150 || true
  else
    sweep_miss "could not put the theme back to System"
  fi
else
  sweep_miss "no Dark button in Settings, the dark theme was not captured"
fi

# The same bar at 200% text. The scale is put back immediately: every capture after this
# one is a 1.0 capture, and a forgotten font scale would quietly re-label them all.
adb shell settings put system font_scale 2.0 >/dev/null 2>&1 || true
sleep 2
adb shell am force-stop "$PKG" >/dev/null 2>&1 || true
adb shell am start -W -n "$PKG/com.kokofiles.app.MainActivity" >/dev/null 2>&1 || true
sleep 4
tap_label "Files" >/dev/null 2>&1 || true
sleep 2
select_bar_shot "font200-selection"
# The sheets a person opens in their first minute, at 200%. The gate captured exactly one
# dialog of the twenty-four the app has, and never at a large text scale, so a sheet could
# clip its own words and no run would say so.
sheet_sweep "font200"
# Batch three: the screens behind a tap, at 200%. The storage row and a file's details
# were photographed at 1.0 and never checked at a large scale, and the empty folder -
# where our own layout defects have been - was only ever captured before the seed.
deep_sweep "font200"
# Every screen at 200% text, checked rather than looked at. The selection bar was found
# by looking at one screenshot, which is a way to find exactly one defect: the same
# picture also had "Conne…" and "Settin…" in the bar and names breaking through their
# extensions. This walks the screens and reports what clips, so the next one is found by
# the check and not by whoever happens to open the picture.
text_sweep "font200-"
adb shell settings put system font_scale 1.0 >/dev/null 2>&1 || true
sleep 2
adb shell am force-stop "$PKG" >/dev/null 2>&1 || true
adb shell am start -W -n "$PKG/com.kokofiles.app.MainActivity" >/dev/null 2>&1 || true
sleep 4

# Back from a primary tab lands on Files, which is where the app opens; back from a
# screen that lives behind Settings lands on Settings. "Upload" is only on Files and
# "Design" is only on Settings, so each assertion names one screen.
back_probe "Trash" "Upload" "back-from-trash" "the Files screen"
back_probe "Settings" "Upload" "back-from-settings" "the Files screen"
# Webhooks joined the bar, so Back from it follows the rule every primary tab follows and
# lands on Files. Before this it was reached from Settings and Back went to Settings, which
# is why this probe used to assert "Design".
back_probe "Webhooks" "Upload" "back-from-webhooks" "the Files screen"
# Backups is the one destination the site does not have, so it is the one still reached from
# Settings, and Back from it has to land there. "Camera backup" is only on Backups and
# "Design" only on Settings, so the assertion names one screen each way.
tap_label "Settings" >/dev/null 2>&1 || true
sleep 2
scroll_until_label "Backups" >/dev/null 2>&1 || true
sleep 1
if tap_label "Backups"; then
  sleep 2
  press_back "backups screen"
  sleep 2
  adb shell rm -f /sdcard/ui.xml >/dev/null 2>&1 || true
  adb shell uiautomator dump /sdcard/ui.xml >/dev/null 2>&1 || true
  adb shell cat /sdcard/ui.xml 2>/dev/null > "$OUT/ui-back-backups.xml" || true
  adb exec-out screencap -p > "$OUT/back-from-backups.png" || true
  if grep -qF "Design" "$OUT/ui-back-backups.xml"; then
    echo "BACK PROBE PASS: back from Backups showed [Design] (back-from-backups.png)"
  else
    echo "BACK PROBE FAIL: back from Backups did not show [Design] (back-from-backups.png)"
    BACK_FAIL=1
  fi
else
  echo "BACK PROBE SKIPPED: could not open Backups from Settings"
  skip_proof "back probe (Backups from Settings)"
fi
tap_label "Files" >/dev/null 2>&1 || true
sleep 2
shoot_settings ""
tap_label "Files" || true
sleep 2

# The second design: the switch lives in Settings, and the screens are captured
# again under the other name. Missing labels are reported, never silently skipped.
shoot_trove() {
  tap_label "Settings" || { echo "could not open Settings for the design switch"; return 1; }
  sleep 2
  tap_label "Trove" || { echo "no Trove button in Settings"; return 1; }
  sleep 2
  shoot_tabs "trove-"
  shoot_settings "trove-"
}
shoot_trove || echo "trove capture incomplete"

# The other design at 200% text, because both designs ship and a screen is not checked
# until it has been checked in the design the person is actually using.
adb shell settings put system font_scale 2.0 >/dev/null 2>&1 || true
sleep 2
adb shell am force-stop "$PKG" >/dev/null 2>&1 || true
adb shell am start -W -n "$PKG/com.kokofiles.app.MainActivity" >/dev/null 2>&1 || true
sleep 4
tap_label "Files" >/dev/null 2>&1 || true
sleep 2
text_sweep "trove-font200-"
adb shell settings put system font_scale 1.0 >/dev/null 2>&1 || true
sleep 2
adb shell am force-stop "$PKG" >/dev/null 2>&1 || true
adb shell am start -W -n "$PKG/com.kokofiles.app.MainActivity" >/dev/null 2>&1 || true
sleep 4

tap_label "Files" || true
sleep 2

size=$(adb shell wm size | sed 's/.*: //')
w=${size%x*}
h=${size#*x}
# The spec's scroll budget is 60 fps over a 1,000-item list, so the list has to
# have a thousand items in it. The files are one byte each and identical, which
# means dedup stores a single blob: the rows are what is being measured, not bytes.
COOKIE=$(curl -s -i -X POST -H 'content-type: application/json' -d '{"password":"benchpass"}' \
  http://127.0.0.1:8787/api/auth/login | awk 'tolower($1)=="set-cookie:"{print $2}' | cut -d';' -f1)
printf 'x' > /tmp/tiny.txt
# How many rows the list actually holds. The frame numbers below describe whatever the app
# was showing, so a seeding loop that half failed would measure four files and print a
# beautiful 60 fps under a shot named perf-1000-files.
SETUP_FAIL=0
perf_rows() {
  curl -s -b "$COOKIE" "http://127.0.0.1:8787/api/files?path=/&limit=2000" \
    | python3 -c "import json,sys
try:
    d = json.load(sys.stdin)
except Exception:
    print(-1); raise SystemExit
print(sum(1 for f in d.get('files', []) if f['name'].startswith('perf-')))" 2>/dev/null || echo -1
}
# How many files the folder holds, from the server's own count rather than from a page of
# them. The listing stops at 2,000 rows, so counting a page undercounts any folder bigger
# than that: on 2026-12-14 the cap step added 1,200 files to a folder of 1,000, counted the
# 2,000-row page it got back and read 798, which is the number it failed the run with.
perf_total() {
  curl -s -b "$COOKIE" "http://127.0.0.1:8787/api/files?path=/&limit=1" \
    | python3 -c "import json,sys
try:
    d = json.load(sys.stdin)
except Exception:
    print(-1); raise SystemExit
print(d.get('total_files', -1))" 2>/dev/null || echo -1
}
# Seeded to the count, not by firing a thousand requests and hoping: on 2026-12-14 the
# loop landed 798 rows and the run went red on its own check, which is right, but a
# thousand curls into a busy server is a request that can be refused and nobody reads the
# reply. Each name is sent once, the list is counted, and the missing names are sent
# again, up to three passes.
for pass in 1 2 3; do
  have=$(perf_rows)
  [ "$have" = "1000" ] && break
  curl -s -b "$COOKIE" "http://127.0.0.1:8787/api/files?path=/&limit=2000" > /tmp/perf-list.json
  for i in $(seq 1 1000); do
    if [ "$pass" -eq 1 ] || ! grep -q "\"name\":\"perf-$i.txt\"" /tmp/perf-list.json; then
      curl -s -b "$COOKIE" -X POST --data-binary "@/tmp/tiny.txt" \
        "http://127.0.0.1:8787/api/files/raw?path=/&name=perf-$i.txt" >/dev/null
    fi
  done
  echo "perf seeding pass $pass: the list holds $(perf_rows) of 1000"
done
# Back to Ink, then leave Files and come back: the screen reloads its listing when
# it is recreated, and a tab that is already showing Files does not reload. Without
# this the perf shot showed the four seeded files and the swipes scrolled nothing,
# which is exactly what the unverified capture said.
switch_design "Ink" || echo "could not switch to Ink for the perf step"
tap_label "Files" || true
sleep 2
tap_label "Shares" || true
sleep 2
tap_label "Files" || true
sleep 4
seeded=$(perf_rows)
echo "perf rows the app can list: $seeded (asked for 1000)"
if [ "$seeded" != "1000" ]; then
  echo "PERF SETUP FAILED: $seeded of 1000 rows landed, so the frame numbers below describe a different list"
  SETUP_FAIL=1
fi
capture "perf-1000-files" "perf-1.txt"

# Jank is read from the app's own frame statistics rather than a stopwatch: reset,
# scroll a fixed number of swipes, then read what the pipeline recorded.
adb shell dumpsys gfxinfo "$PKG" reset >/dev/null 2>&1 || true
n=0
while [ $n -lt 12 ]; do
  adb shell input swipe $((w / 2)) $((h * 3 / 4)) $((w / 2)) $((h / 4)) 120
  n=$((n + 1))
done
sleep 2
adb shell dumpsys gfxinfo "$PKG" > "$OUT/gfxinfo-1000.txt" || true
echo "--- 1,000-item scroll, frames as the app recorded them ---"
grep -E "Total frames rendered|Janky frames|50th percentile|90th percentile|95th percentile|99th percentile|Number Missed Vsync|Number Slow UI thread" "$OUT/gfxinfo-1000.txt" | head -10 || true
adb shell dumpsys gfxinfo "$PKG" > "$OUT/gfxinfo.txt" || true

# The swipes left the list part way down, which is where a card drawn as one
# composable would have shown a gap or a border that stayed behind. Shot here,
# after the frame numbers are read, so the screencap cannot pollute them.
adb exec-out screencap -p > "$OUT/perf-1000-midscroll.png"
echo "captured perf-1000-midscroll.png part way down the 1,000-item list"

# The cap has to be visible, not just returned. The app asks for 2,000 rows, so a
# folder needs more than that before the notice has anything to say. These are
# added after the measurement so the measured list stays the 1,000 the spec names.
for i in $(seq 1 1200); do
  curl -s -b "$COOKIE" -X POST --data-binary "@/tmp/tiny.txt" \
    "http://127.0.0.1:8787/api/files/raw?path=/&name=cap-$i.txt" >/dev/null
done
tap_label "Shares" || true
sleep 2
tap_label "Files" || true
sleep 4
capped=$(perf_total)
echo "files in the folder after the extra 1200: $capped (the notice needs more than 2000)"
if [ "$capped" -lt 2200 ] 2>/dev/null; then
  echo "PERF SETUP FAILED: only $capped rows exist, so the cap notice has nothing to say and the shot claims one"
  SETUP_FAIL=1
fi
capture "perf-cap-notice" "Showing the first"

adb shell dumpsys meminfo "$PKG" > "$OUT/meminfo.txt" || true
grep -E "TOTAL PSS|TOTAL RSS|Native Heap|Dalvik Heap" "$OUT/meminfo.txt" | head -6 || true

# The server's own view of the same numbers the screens print, saved next to the
# screenshots. Without it, checking a figure on a screen means guessing what was
# seeded; with it, every number on the app can be compared to the source of truth.
curl -s -b "$COOKIE" http://127.0.0.1:8787/api/settings > "$OUT/server-settings.json" || true
curl -s -b "$COOKIE" http://127.0.0.1:8787/api/files?path=/ > "$OUT/server-files.json" || true
curl -s -b "$COOKIE" http://127.0.0.1:8787/api/trash > "$OUT/server-trash.json" || true
curl -s -b "$COOKIE" http://127.0.0.1:8787/api/shares > "$OUT/server-shares.json" || true
curl -s -b "$COOKIE" http://127.0.0.1:8787/api/devices > "$OUT/server-devices.json" || true
curl -s -b "$COOKIE" http://127.0.0.1:8787/api/webhooks/tokens > "$OUT/server-webhooks.json" || true

# The whole buffer, no tag filter, and the app's own buffer by pid beside it: a filter names the
# tags someone expected, and four times tonight the line that mattered was logged under a tag the
# filter did not name - the PDF page-failure reason went missing from the artifact for exactly that
# reason. Grepping happens afterwards, on the artifact, where trying several tags costs nothing.
adb logcat -d > "$OUT/logcat.txt" || true
pid=$(adb shell pidof "$PKG" 2>/dev/null | tr -d '\r')
echo "$pid" > "$OUT/app-pid.txt" 2>/dev/null || true
[ -n "$pid" ] && adb logcat -d --pid "$pid" > "$OUT/logcat-app.txt" 2>/dev/null || true

# Dead controls, before the tests: the audit resets and relaunches the app a lot,
# which would pollute the frame numbers read above if it ran earlier.
bash scripts/android-audit.sh 2>&1 | grep -E '^AUDIT' || true

# CameraBackupScaleTest seeds its own folder past the server's page size through its
# own token, and prints which server, which account and which folder it is talking
# about before it asserts anything. It used to depend on a loop here, and that broke
# in a way the test could not explain from the inside: this loop proved 2,000 rows in
# /Camera Roll while the test's own client saw 24.

# tests last
#
# With the same version stamp the workflow built the APKs with. connectedDebugAndroidTest
# rebuilds app-debug.apk, and without -PkfVersion/-PkfVersionCode that rebuild is the default
# 14 - which the device then refuses to install over the 100133 already on it:
# "INSTALL_FAILED_VERSION_DOWNGRADE: Update version code 14 is older than current" (run
# 53131590442, where the whole test step produced 0 tests because of it). The file the
# workflow reads is the one source for both.
TESTS_STAMP=$(cat android/version.txt 2>/dev/null | tr -d '[:space:]' || true)
TESTS_CODE=""
if [ -n "$TESTS_STAMP" ]; then
  TESTS_CODE=$(bash scripts/android-version-code.sh "$TESTS_STAMP")
  echo "tests: rebuilding with the same stamp as the build, $TESTS_STAMP+test.${GITHUB_SHA:0:7} / $TESTS_CODE"
fi
gradle -p android connectedDebugAndroidTest --no-daemon --stacktrace \
  ${TESTS_STAMP:+-PkfVersion="$TESTS_STAMP+test.${GITHUB_SHA:0:7}"} ${TESTS_CODE:+-PkfVersionCode="$TESTS_CODE"}
STATUS=$?
# A green exit code is not proof the tests ran. Several of them skip themselves
# when no server answers, and a run made entirely of skips exits zero: the first
# run of the numbers test was reported green by a workflow that had only compiled
# it, and nothing in the exit code would have caught that. The results XML says how
# many tests actually executed, so the gate is a count, not an exit status.
# What the scale test measured, as numbers rather than as a green tick. Pulled before
# the gate rather than after it: the gate requires these numbers, because a run that
# passes its tests but cannot say what it measured is a green tick and nothing more.
# The instrumented tests run the debug variant, whose application id carries the
# `.debug` suffix, so this has to read $PKG rather than the release id: it used to
# hardcode com.kokofiles.app, which is not installed in this job, and every run then
# reported that the scale test "left no numbers behind" while all sixteen tests passed.
adb shell "run-as $PKG cat files/scale-result.txt" 2>/dev/null | tr -d '\r' > "$OUT/scale-result.txt" || true
# connectedAndroidTest uninstalls the app when it finishes, so the private file above
# is gone by the time this reads it and the copy comes back empty on a green run. The
# test also prints the same lines with println, which Android writes to logcat, and
# logcat outlives the uninstall: read them from there before giving up on the numbers.
if ! grep -q '^seeded=' "$OUT/scale-result.txt" 2>/dev/null; then
  adb logcat -d -v brief 2>/dev/null > "$OUT/logcat.txt" || true
  python3 - "$OUT/logcat.txt" > "$OUT/scale-from-logcat.txt" <<'PY2'
import sys
lines = []
try:
    with open(sys.argv[1], encoding="utf-8", errors="replace") as fh:
        lines = fh.read().splitlines()
except OSError:
    pass
start = None
for i, line in enumerate(lines):
    if "SCALE RESULT" in line:
        start = i
if start is not None:
    for line in lines[start:start + 12]:
        if "): " in line:
            line = line.split("): ", 1)[1]
        print(line)
PY2
  if grep -q '^seeded=' "$OUT/scale-from-logcat.txt" 2>/dev/null; then
    cp "$OUT/scale-from-logcat.txt" "$OUT/scale-result.txt"
    echo "(the app is uninstalled by the test run, so the numbers came from logcat)"
  fi
fi
echo "--- scale test numbers"
cat "$OUT/scale-result.txt" 2>/dev/null || echo "(the scale test left no numbers behind)"
if ! grep -q '^seeded=' "$OUT/scale-result.txt" 2>/dev/null; then
  echo "--- why the numbers are missing"
  echo "package installed after the run: $(adb shell pm list packages 2>/dev/null | grep -c "$PKG" || true)"
  echo "logcat lines captured: $(wc -l < "$OUT/logcat.txt" 2>/dev/null || echo 0)"
  echo "SCALE RESULT lines in logcat: $(grep -c 'SCALE RESULT' "$OUT/logcat.txt" 2>/dev/null || true)"
fi

python3 - "$PWD/android/app/build/outputs/androidTest-results" "$OUT/scale-result.txt" <<'PY'
import glob, os, sys
import xml.etree.ElementTree as ET

EXPECTED_AT_LEAST = 16  # bump when a test is added: the gate has to fail on a skip
# The scale test is the one that must not quietly disappear: the count above would
# still pass at fifteen with it gone, so it is named here as well.
REQUIRED = "aFolderPastThePageSizeStillBacksUpOnlyWhatIsNew"
root = sys.argv[1]
files = glob.glob(root + "/**/*.xml", recursive=True)
tests = failures = errors = skipped = 0
found_required = False
required_skipped = False
for f in files:
    try:
        top = ET.parse(f).getroot()
    except Exception:
        continue
    if top.tag != "testsuites" and top.tag != "testsuite":
        continue
    for suite in ([top] if top.tag == "testsuite" else top.findall("testsuite")):
        tests += int(suite.get("tests") or 0)
        for case in suite.findall("testcase"):
            if REQUIRED in (case.get("name") or ""):
                found_required = True
                if case.find("skipped") is not None:
                    required_skipped = True
        failures += int(suite.get("failures") or 0)
        errors += int(suite.get("errors") or 0)
        skipped += int(suite.get("skipped") or 0)
print(f"TESTS executed={tests} failures={failures} errors={errors} skipped={skipped} from {len(files)} result file(s)")
bad = []
if tests < EXPECTED_AT_LEAST:
    bad.append(f"only {tests} tests executed, expected at least {EXPECTED_AT_LEAST}")
if skipped:
    bad.append(f"{skipped} test(s) skipped, which proves nothing")
if failures or errors:
    bad.append(f"{failures} failure(s), {errors} error(s)")
if not found_required:
    bad.append(f"{REQUIRED} did not run, and it is the test this run exists to prove")
if required_skipped:
    bad.append(f"{REQUIRED} skipped itself")

# The numbers the parent asks for by name. The test writes them to files/scale-result.txt
# and the evidence run pulls that file; a missing file, an empty one, or a value that is
# not a number means nobody can say what the scale test measured, so the gate refuses.
NUMBERS_REQUIRED = ("seeded", "first_pass_uploaded", "second_pass_uploaded")
numbers_path = sys.argv[2] if len(sys.argv) > 2 else ""
numbers = {}
try:
    with open(numbers_path, encoding="utf-8", errors="replace") as fh:
        for line in fh:
            if "=" in line:
                k, v = line.split("=", 1)
                numbers[k.strip()] = v.strip()
except OSError:
    pass

# The device file is the direct route, but it depends on `run-as` reading the app's private
# storage, which came back empty on every run while the tests themselves passed. Gradle
# captures the test's stdout in the results XML and the test prints the same lines, so read
# them from there rather than lose a green run to a copy step that is not about the app.
if any(not numbers.get(k, "").isdigit() for k in NUMBERS_REQUIRED):
    for f in files:
        try:
            top = ET.parse(f).getroot()
        except Exception:
            continue
        for node in top.iter("system-out"):
            for line in (node.text or "").splitlines():
                if "=" not in line:
                    continue
                k, v = line.split("=", 1)
                k, v = k.strip(), v.strip()
                if k in NUMBERS_REQUIRED and v.isdigit() and not numbers.get(k, "").isdigit():
                    numbers[k] = v
missing_numbers = [k for k in NUMBERS_REQUIRED if not numbers.get(k, "").isdigit()]
if missing_numbers:
    bad.append("the scale test left no numbers behind (missing or not a number: " + ", ".join(missing_numbers) + ")")
if bad:
    print("UNIT TESTS FAILED: " + "; ".join(bad))
    sys.exit(1)
print("UNIT TESTS PASSED")
PY
GATE=$?
[ $GATE -ne 0 ] && STATUS=1

kill $SERVER 2>/dev/null || true
if [ "$BACK_FAIL" = "1" ]; then
  echo "BACK PROBE FAILED: system back did not land where the nav bar says it should"
  STATUS=1
fi
if [ "$RESUME_FAIL" = "1" ]; then
  echo "RESUME PROOF FAILED: an upload did not survive a dropped network and a reload"
  STATUS=1
fi
if [ -f "$OUT/wrong-code-failed" ]; then
  echo "PAIRING MESSAGE FAILED: a wrong pairing code drew nothing a person could act on (pair-wrong-code.png)"
  STATUS=1
fi
if [ -f "$OUT/wrong-code-skipped" ]; then
  echo "PAIRING MESSAGE SKIPPED: the wrong-code message was never tested, so there is no evidence for it"
  STATUS=1
fi
# Every frame this run promises, by name, checked against what was actually written. A step
# that silently does nothing shrinks the evidence while every counter stays at zero: run
# 52329588824 came back green with two of its four selection frames missing, because the step
# said "could not select a row" in a sentence and the gate only counted what had run. This
# list does not depend on any step remembering to be honest, and it is every frame both known
# good runs wrote (52253008022 and 52329588824) plus the four this batch added.
EXPECTED_FRAMES="files-360 files-360-grid files-image-rows trove-files-image-rows file-details file-text-preview files-grid folder-trail trove-file-details trove-file-text-preview 0-files-empty 0-paired 1-files back-from-backups back-from-settings back-from-trash back-from-webhooks files-dark settings-dark shares-dark trash-dark backups-dark files-light-restored files-rail files-rail-120 files-rail-150 files-rail-200 settings-rail upgrade-before upgrade-first-start webhooks-dark webhooks-rail backups connect file-image-preview files font200-backups font200-connect font200-empty-folder font200-file-details font200-file-preview font200-files font200-new-folder font200-selection font200-settings-storage font200-settings font200-share font200-shares font200-sort font200-trash font200-webhooks pair-wrong-code perf-1000-files perf-1000-midscroll perf-cap-notice resume-before-drop resume-dropped resume-finished settings-storage settings-device settings shared-file-files shares trash trove-0-files-empty trove-backups trove-connect trove-file-image-preview trove-files trove-font200-backups trove-font200-connect trove-font200-files trove-font200-settings trove-font200-shares trove-font200-trash trove-font200-webhooks trove-settings-storage trove-settings-device trove-settings trove-shares trove-trash trove-webhooks webhooks file-big-preview file-empty-preview selection selection-scrolled file-notpdf-preview file-pdf-long file-pdf-opening file-pdf-page-2 file-pdf-preview file-truncated-preview files-view-remembered"
MISSING_FRAMES=""
for expected in $EXPECTED_FRAMES; do
  [ -s "$OUT/$expected.png" ] || MISSING_FRAMES="$MISSING_FRAMES $expected"
done
if [ -n "$MISSING_FRAMES" ]; then
  echo "MISSING FRAMES:$MISSING_FRAMES - the run promised these pictures and did not write them"
  STATUS=1
fi
echo "FRAMES expected=$(echo $EXPECTED_FRAMES | wc -w) missing=$(echo $MISSING_FRAMES | wc -w)"
echo "TEXT SWEEP checked=$RECT_CHECKED skipped=$RECT_SKIPPED failed=$RECT_FAIL unreached=$SWEEP_FAIL not-in-front=$RECT_OFFAPP"
if [ "$RECT_FAIL" != "0" ]; then
  echo "TEXT SWEEP FAILED: $RECT_FAIL screen(s) at 200% text could not show their own words (rect-findings.txt)"
  STATUS=1
fi
# A skipped screen produced no evidence at all. Every screen skipping - a crashed app, a
# dead uiautomator, an emulator that never drew - used to leave RECT_FAIL at 0 and pass this
# gate, which is the one thing the sweep exists to decide.
if [ "$RECT_CHECKED" = "0" ]; then
  echo "TEXT SWEEP FAILED: no screen produced a dump, so nothing was checked ($RECT_SKIPPED skipped)"
  STATUS=1
fi
echo "CAPTURES verified=$CAPTURES_OK unverified=${CAPTURES_UNVERIFIED:-none}"
if [ -n "$CAPTURES_UNVERIFIED" ]; then
  echo "CAPTURES UNVERIFIED: $CAPTURES_UNVERIFIED - the screen each was meant to show was not on screen"
  STATUS=1
fi
if [ "$PAIR_FAIL" != "0" ]; then
  echo "PAIR PLATFORM FAILED: the device list does not say what each device is, so the platform on a row is not evidence"
  STATUS=1
fi
if [ "$SHARE_FAIL" != "0" ]; then
  echo "SHARE PROOF FAILED: a file shared from another app never reached the server (share-attempt.png)"
  STATUS=1
fi
if [ "$RECT_OFFAPP" != "0" ]; then
  echo "SCREEN NOT IN FRONT: $RECT_OFFAPP screen(s) were checked while the app was not in front, so those pictures are of something else"
  STATUS=1
fi
if [ "$FRAME_FAIL" != "0" ]; then
  echo "FRAME CHECK FAILED: $FRAME_FAIL picture(s) are wrong in a way the text dump cannot show (frame-findings.txt)"
  STATUS=1
fi
if [ "$IMAGE_FAIL" != "0" ]; then
  echo "IMAGE VIEWER FAILED: $IMAGE_FAIL finding(s) about the viewer - a real image came back as a failure, or a file that is not an image was not told so"
  STATUS=1
fi
if [ "$SWEEP_FAIL" != "0" ]; then
  echo "SWEEP UNREACHED: $SWEEP_FAIL sweep step(s) could not open their screen, so what is behind them was never checked"
  STATUS=1
fi
if [ "$SEED_FAIL" != "0" ]; then
  echo "SEED FAILED: $SEED_FAIL seeded file(s) never reached the server, so the steps that open them had nothing to open"
  STATUS=1
fi
if [ "$SETUP_FAIL" != "0" ]; then
  echo "PERF SETUP FAILED: the list the frame numbers and the perf shots describe was not the list that was asked for"
  STATUS=1
fi
if [ -n "$PROOFS_SKIPPED" ]; then
  echo "PROOFS SKIPPED: $PROOFS_SKIPPED - this run produced no evidence for them"
  STATUS=1
fi
exit $STATUS
