"""Turn contrast.json (from contrast.mjs) into the numbers the audit quotes.

    python3 contrast.py /workspace/web-audit-tools/contrast-before/contrast.json

For each page: how many text elements were measured, how many fall under 4.5:1, and the
five worst with their selector, size and text. The ratio is computed from the darkest and
lightest pixel inside each element's box in the screenshot, so antialiased 10 px text is
scored on what the screen actually shows.
"""
import json
import sys
from PIL import Image

REL = {"r": 0.2126, "g": 0.7152, "b": 0.0722}


def lin(c):
    c = c / 255
    return c / 12.92 if c <= 0.03928 else ((c + 0.055) / 1.055) ** 2.4


def lum(px):
    return 0.2126 * lin(px[0]) + 0.7152 * lin(px[1]) + 0.0722 * lin(px[2])


def ratio(a, b):
    la, lb = lum(a), lum(b)
    hi, lo = max(la, lb), min(la, lb)
    return (hi + 0.05) / (lo + 0.05)


def measure(img, rect, scale):
    x0 = max(0, int(rect["x"] * scale))
    y0 = max(0, int(rect["y"] * scale))
    x1 = min(img.width, int((rect["x"] + rect["w"]) * scale))
    y1 = min(img.height, int((rect["y"] + rect["h"]) * scale))
    if x1 - x0 < 2 or y1 - y0 < 2:
        return None
    crop = img.crop((x0, y0, x1, y1)).convert("RGB")
    px = list(crop.getdata())
    dark = min(px, key=lum)
    light = max(px, key=lum)
    return ratio(dark, light), dark, light


def main(path):
    total_low = 0
    pages = json.load(open(path))
    for page in pages:
        img = Image.open(page["file"])
        rows = []
        skipped = 0
        for el in page["elements"]:
            if el.get("clipped"):
                skipped += 1
                continue
            got = measure(img, el["rect"], page["scale"])
            if not got:
                skipped += 1
                continue
            r, dark, light = got
            if dark == light:  # a flat crop caught no glyph: not a measurement
                skipped += 1
                continue
            rows.append({**el, "ratio": round(r, 2), "ink": dark, "paper": light})
        low = [r for r in rows if r["ratio"] < 4.5]
        rows.sort(key=lambda r: r["ratio"])
        print(f"\n== {page['name']}  {page['width']}px  zoom {page['zoom']}  "
              f"{len(rows)} measured, {len(low)} under 4.5, {skipped} not measurable")
        for r in rows[:5]:
            tag = "current" if r["current"] else ""
            print(f"   {r['ratio']:>5.2f}  {r['size']:>4.1f}px {r['weight']:>3}  {tag:>7}  "
                  f"{r['text'][:38]!r:42} {r['sel'][:60]}")
        if low:
            worst = min(low, key=lambda r: r["ratio"])
            print(f"   worst: {worst['ratio']:.2f} on {worst['sel'][:60]}")
        total_low += len(low)

    # A table nobody has to read is worth more than one somebody might: this exits non-zero
    # when any measured text is under 4.5:1, so a green step means the number was checked.
    if total_low:
        print(f"\n{total_low} piece(s) of text under 4.5:1")
        return 1
    print("\n0 pieces of text under 4.5:1")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1]))
