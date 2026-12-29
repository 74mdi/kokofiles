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


def colours_in(img, x0, y0, x1, y1, step=6):
    """How many distinct colours a region holds, quantised to five bits a channel.

    This is the one check that can tell a drawn picture from an empty area, and it is
    only as good as its threshold: run 52441205867's failed viewer measured 41 colours
    where the drawn one measured 442, and the threshold was 40, so a screen showing
    nothing passed by a single colour.
    """
    width, height, _, _ = img
    seen = set()
    for y in range(max(0, int(y0)), min(height, int(y1)), step):
        for x in range(max(0, int(x0)), min(width, int(x1)), step):
            r, g, b = pixel(img, x, y)
            seen.add((r >> 3, g >> 3, b >> 3))
    return len(seen)


def mean_luma(img, x0, y0, x1, y1, step=6):
    """How bright a region is, 0 to 255.

    The dark theme was in the app and in no frame: a run could not say whether the design it
    shipped was dark or whether the switch did anything. Mean luma is the crude question that
    has a clear answer - a dark surface is under 40, a light one is over 200 - and the
    selftest proves it on a black picture and a white one before any frame is measured.
    """
    width, height, _, _ = img
    total = 0
    count = 0
    for y in range(max(0, int(y0)), min(height, int(y1)), step):
        for x in range(max(0, int(x0)), min(width, int(x1)), step):
            r, g, b = pixel(img, x, y)
            total += (299 * r + 587 * g + 114 * b) // 1000
            count += 1
    return total / count if count else 0.0


def near(a, b, tolerance=12):
    return all(abs(x - y) <= tolerance for x, y in zip(a, b))



def build_png(width, height, rows, colour=2):
    """A PNG built here, with the values this test already knows.

    Each row is (filter_type, pixels). Encoding is the inverse of what read_png does, so a
    decoder that gets a filter or a channel order wrong comes back with different numbers.
    """
    channels = {0: 1, 2: 3, 4: 2, 6: 4}[colour]
    raw = bytearray()
    prev = bytearray(width * channels)
    for f, pixels in rows:
        line = bytearray()
        for p in pixels:
            line += bytes(p if isinstance(p, (bytes, bytearray)) else p)
        enc = bytearray(len(line))
        for i in range(len(line)):
            a = line[i - channels] if i >= channels else 0
            b = prev[i]
            c = prev[i - channels] if i >= channels else 0
            if f == 0:
                pred = 0
            elif f == 1:
                pred = a
            elif f == 2:
                pred = b
            elif f == 3:
                pred = (a + b) >> 1
            else:
                pa, pb, pc = abs(b - c), abs(a - c), abs(a + b - 2 * c)
                pred = a if (pa <= pb and pa <= pc) else (b if pb <= pc else c)
            enc[i] = (line[i] - pred) & 0xFF
        raw.append(f)
        raw += enc
        prev = line

    def chunk(tag, data):
        return (struct.pack(">I", len(data)) + tag + data
                + struct.pack(">I", zlib.crc32(tag + data) & 0xFFFFFFFF))

    return (b"\x89PNG\r\n\x1a\n"
            + chunk(b"IHDR", struct.pack(">IIBBBBB", width, height, 8, colour, 0, 0, 0))
            + chunk(b"IDAT", zlib.compress(bytes(raw), 9))
            + chunk(b"IEND", b""))


def selftest():
    """Decode pictures whose values are known, before trusting a single frame.

    The desktop client read its pixels big-endian where the format said LSBFirst and spent
    weeks describing a monochrome app as having a blue accent: every frame was shifted and
    nothing said so. The same failure here would show up as a band that matches when it does
    not, or a viewer that looks drawn when it is flat. So: build a picture with known values
    through every filter type this decoder claims, read it back with the same code the frames
    go through, and refuse to continue when a value is not the value that went in.
    """
    import os, tempfile
    known = [(255, 0, 0), (0, 255, 0), (0, 0, 255), (10, 200, 30)]
    rows = [
        (0, known),
        (1, [(200, 50, 25), (1, 2, 3), (250, 251, 252), (7, 8, 9)]),
        (2, [(9, 9, 9), (10, 10, 10), (11, 11, 11), (12, 12, 12)]),
        (3, [(1, 2, 3), (4, 5, 6), (7, 8, 9), (10, 11, 12)]),
        (4, [(30, 40, 50), (60, 70, 80), (90, 100, 110), (120, 130, 140)]),
    ]
    path = os.path.join(tempfile.mkdtemp(), "known-rgb.png")
    open(path, "wb").write(build_png(4, len(rows), rows, colour=2))
    img = read_png(path)
    bad = []
    for y, (_, pixels) in enumerate(rows):
        for x, want in enumerate(pixels):
            got = pixel(img, x, y)
            if tuple(want) != tuple(got):
                bad.append((y, x, tuple(want), tuple(got)))

    # Alpha must never be read as a colour: four channels, a value in each, and the first
    # three are the ones that come back.
    path2 = os.path.join(tempfile.mkdtemp(), "known-rgba.png")
    open(path2, "wb").write(build_png(2, 1, [(0, [(200, 50, 25, 128), (10, 20, 30, 255)])], colour=6))
    img2 = read_png(path2)
    for x, want in enumerate([(200, 50, 25), (10, 20, 30)]):
        got = pixel(img2, x, 0)
        if tuple(want) != tuple(got):
            bad.append((0, x, tuple(want), tuple(got)))

    if bad:
        print("FRAME DECODER FAILED: a known picture did not come back as itself")
        for y, x, want, got in bad[:6]:
            print(f"  at ({x},{y}) wanted {want} and read {got}")
        print("  nothing this run captures can be used for a colour claim until this is fixed")
        return 1
    # And the variety counter, on pictures whose answer is known: a flat screen and a
    # gradient. The viewer's drawn check is this counter with a threshold, so the counter
    # has to separate the two cases before any frame is measured with it.
    flat_path = os.path.join(tempfile.mkdtemp(), "flat.png")
    open(flat_path, "wb").write(build_png(300, 300, [(0, [(18, 18, 20)] * 300) for _ in range(300)], colour=2))
    flat_n = colours_in(read_png(flat_path), 0, 0, 300, 300)
    grad_path = os.path.join(tempfile.mkdtemp(), "gradient.png")
    grad_rows = [(0, [(x % 256, y % 256, 140) for x in range(300)]) for y in range(300)]
    open(grad_path, "wb").write(build_png(300, 300, grad_rows, colour=2))
    grad_n = colours_in(read_png(grad_path), 0, 0, 300, 300)
    if flat_n > 5 or grad_n < 200:
        print(f"FRAME DECODER FAILED: the variety counter read {flat_n} colours from a flat "
              f"picture and {grad_n} from a gradient, so it cannot tell them apart")
        return 1
    print(f"FRAME VARIETY OK: a flat picture counts {flat_n} colours and a gradient {grad_n}, "
          f"and the viewer's drawn check asks for 200")

    # And luma, on a black picture and a white one: the dark theme's check is this number
    # against a threshold, so the number has to come back as the picture says.
    black_path = os.path.join(tempfile.mkdtemp(), "black.png")
    open(black_path, "wb").write(build_png(40, 40, [(0, [(14, 14, 16)] * 40) for _ in range(40)], colour=2))
    white_path = os.path.join(tempfile.mkdtemp(), "white.png")
    open(white_path, "wb").write(build_png(40, 40, [(0, [(246, 246, 244)] * 40) for _ in range(40)], colour=2))
    black_luma = mean_luma(read_png(black_path), 0, 0, 40, 40)
    white_luma = mean_luma(read_png(white_path), 0, 0, 40, 40)
    if black_luma > 40 or white_luma < 200:
        print(f"FRAME DECODER FAILED: luma read {black_luma:.0f} from a dark picture and "
              f"{white_luma:.0f} from a light one, so a theme claim could not be checked")
        return 1
    print(f"FRAME DARKNESS OK: a dark picture reads {black_luma:.0f} and a light one {white_luma:.0f}")
    print(f"FRAME DECODER OK: {len(rows) * 4 + 2} known pixel(s) read back exactly "
          f"across filter types 0-4 and RGBA")
    return 0


def main(argv):
    if len(argv) < 2:
        print(__doc__)
        return 2
    mode = argv[1]
    if mode == "selftest":
        return selftest()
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
    if mode == "darkness":
        if len(argv) < 8:
            print("usage: android-frame-check.py darkness <png> <x0> <y0> <x1> <y1> <dark|light> [threshold]", file=sys.stderr)
            return 2
        path = argv[2]
        fx0, fy0, fx1, fy1 = (float(v) for v in argv[3:7])
        want = argv[7]
        limit = float(argv[8]) if len(argv) > 8 else (100.0 if want == "dark" else 150.0)
        img = read_png(path)
        width, height, _, _ = img
        luma = mean_luma(img, width * fx0, height * fy0, width * fx1, height * fy1)
        if want == "dark" and luma > limit:
            print(f"FRAME DARKNESS FAIL {path}: mean luma {luma:.0f} is brighter than {limit:.0f}, so this is not a dark screen")
            return 1
        if want == "light" and luma < limit:
            print(f"FRAME DARKNESS FAIL {path}: mean luma {luma:.0f} is darker than {limit:.0f}, so this is not a light screen")
            return 1
        print(f"FRAME DARKNESS OK {path}: mean luma {luma:.0f} is {want}")
        return 0
    if mode == "variety-frac":
        if len(argv) < 8:
            print("usage: android-frame-check.py variety-frac <png> <x0> <y0> <x1> <y1> <min-colours> (fractions of width/height)", file=sys.stderr)
            return 2
        path = argv[2]
        fx0, fy0, fx1, fy1 = (float(v) for v in argv[3:7])
        want = int(argv[7])
        img = read_png(path)
        width, height, _, _ = img
        seen = colours_in(img, width * fx0, height * fy0, width * fx1, height * fy1)
        if seen < want:
            print(f"FRAME VARIETY FAIL {path}: {seen} colours in the region, expected at least {want}")
            return 1
        print(f"FRAME VARIETY OK {path}: {seen} colours in the region")
        return 0
    if mode == "variety":
        if len(argv) < 8:
            print("usage: android-frame-check.py variety <png> <x0> <y0> <x1> <y1> <min-colours>", file=sys.stderr)
            return 2
        path = argv[2]
        x0, y0, x1, y1, want = (int(v) for v in argv[3:8])
        img = read_png(path)
        seen = colours_in(img, x0, y0, x1, y1)
        if seen < want:
            print(f"FRAME VARIETY FAIL {path}: {seen} colours in the region, expected at least {want}")
            return 1
        print(f"FRAME VARIETY OK {path}: {seen} colours in the region")
        return 0
    print(f"unknown mode: {mode}", file=sys.stderr)
    return 2


if __name__ == "__main__":
    sys.exit(main(sys.argv))
