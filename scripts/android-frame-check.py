#!/usr/bin/env python3
"""Look at the pixels a text dump cannot see.

The rectangle check reads the accessibility dump, so it can only catch a wrong
*word*: a clipped label, two labels on top of each other, a node off the screen.
Everything else is invisible to it, and two grey bands over the status bar and the
navigation bar survived a green run for exactly that reason (runs 52226604863 and
52241437337) - there was no text in them to clip.

Two checks here, both on the PNG:

  bars    the band the status bar sits in and the band the navigation bar sits in
          must be the colour the screen itself is drawn in, not something else on
          top of it. A dialog that dims the app is fine: what this refuses is a
          band that does not match the screen just inside it.

  variety a region must contain at least N distinct colours. "Nothing was drawn" is
          the other thing a text check cannot see: an empty viewer is a blank area
          with no words in it, and a real image is not one flat colour.

    python3 scripts/android-frame-check.py bars shot.png
    python3 scripts/android-frame-check.py variety shot.png 40 300 680 1500 60
"""
import struct
import sys
import zlib


def read_png(path):
    data = open(path, "rb").read()
    if data[:8] != b"\x89PNG\r\n\x1a\n":
        raise SystemExit(f"not a PNG: {path}")
    pos, idat = 8, b""
    width = height = bit = colour = interlace = None
    while pos < len(data):
        length = struct.unpack(">I", data[pos:pos + 4])[0]
        tag = data[pos + 4:pos + 8]
        chunk = data[pos + 8:pos + 8 + length]
        pos += 12 + length
        if tag == b"IHDR":
            width, height, bit, colour, _, _, interlace = struct.unpack(">IIBBBBB", chunk)
        elif tag == b"IDAT":
            idat += chunk
        elif tag == b"IEND":
            break
    if bit != 8 or interlace != 0 or colour not in (0, 2, 4, 6):
        raise SystemExit(f"unsupported PNG: bit={bit} colour={colour} interlace={interlace}")
    channels = {0: 1, 2: 3, 4: 2, 6: 4}[colour]
    raw = zlib.decompress(idat)
    stride = width * channels
    out = bytearray(height * stride)
    prev = bytearray(stride)
    at = 0
    for y in range(height):
        f = raw[at]
        at += 1
        line = bytearray(raw[at:at + stride])
        at += stride
        if f == 1:
            for i in range(channels, stride):
                line[i] = (line[i] + line[i - channels]) & 0xFF
        elif f == 2:
            for i in range(stride):
                line[i] = (line[i] + prev[i]) & 0xFF
        elif f == 3:
            for i in range(stride):
                a = line[i - channels] if i >= channels else 0
                line[i] = (line[i] + ((a + prev[i]) >> 1)) & 0xFF
        elif f == 4:
            for i in range(stride):
                a = line[i - channels] if i >= channels else 0
                b = prev[i]
                c = prev[i - channels] if i >= channels else 0
                pa, pb, pc = abs(b - c), abs(a - c), abs(a + b - 2 * c)
                pr = a if (pa <= pb and pa <= pc) else (b if pb <= pc else c)
                line[i] = (line[i] + pr) & 0xFF
        out[y * stride:(y + 1) * stride] = line
        prev = line
    return width, height, channels, out


def pixel(img, x, y):
    width, _, channels, data = img
    at = (y * width + x) * channels
    if channels >= 3:
        return data[at], data[at + 1], data[at + 2]
    return (data[at],) * 3


def dominant(img, y0, y1, step=4):
    """The most common colour in a band, quantised so a gradient still has a mode."""
    width, height, _, _ = img
    counts = {}
    for y in range(max(0, y0), min(height, y1), step):
        for x in range(0, width, step):
            r, g, b = pixel(img, x, y)
            key = (r >> 3 << 3, g >> 3 << 3, b >> 3 << 3)
            counts[key] = counts.get(key, 0) + 1
    return max(counts.items(), key=lambda kv: kv[1])[0]


def near(a, b, tolerance=12):
    return all(abs(x - y) <= tolerance for x, y in zip(a, b))


def main(argv):
    if len(argv) < 2:
        print(__doc__)
        return 2
    mode = argv[1]
    if mode == "bars":
        if len(argv) < 3:
            print("usage: android-frame-check.py bars <png> [band-fraction, default 0.08]", file=sys.stderr)
            return 2
        path = argv[2]
        fraction = float(argv[3]) if len(argv) > 3 else 0.08
        img = read_png(path)
        width, height, _, _ = img
        # The screen's own colour, from the middle of the picture where nothing is a bar.
        # A dialog that dims the whole screen dims this too, so it still matches; a band
        # drawn over an undimmed screen does not.
        screen = dominant(img, int(height * 0.35), int(height * 0.65))
        band = max(1, int(height * fraction))
        top = dominant(img, 0, band)
        bottom = dominant(img, height - band, height)
        ok = True
        if not near(top, screen):
            print(f"FRAME BARS FAIL {path}: the status band is {top}, the screen is {screen}")
            ok = False
        if not near(bottom, screen):
            print(f"FRAME BARS FAIL {path}: the navigation band is {bottom}, the screen is {screen}")
            ok = False
        if ok:
            print(f"FRAME BARS OK {path}: both bands are the screen's colour {screen}")
        return 0 if ok else 1
    if mode == "variety":
        if len(argv) < 8:
            print("usage: android-frame-check.py variety <png> <x0> <y0> <x1> <y1> <min-colours>", file=sys.stderr)
            return 2
        path = argv[2]
        x0, y0, x1, y1, want = (int(v) for v in argv[3:8])
        img = read_png(path)
        width, height, _, _ = img
        seen = set()
        for y in range(max(0, y0), min(height, y1), 6):
            for x in range(max(0, x0), min(width, x1), 6):
                r, g, b = pixel(img, x, y)
                seen.add((r >> 3, g >> 3, b >> 3))
        if len(seen) < want:
            print(f"FRAME VARIETY FAIL {path}: {len(seen)} colours in the region, expected at least {want}")
            return 1
        print(f"FRAME VARIETY OK {path}: {len(seen)} colours in the region")
        return 0
    print(f"unknown mode: {mode}", file=sys.stderr)
    return 2


if __name__ == "__main__":
    sys.exit(main(sys.argv))
