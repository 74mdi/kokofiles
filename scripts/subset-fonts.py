#!/usr/bin/env python3
"""Cut the self-hosted typefaces down to the glyphs this app can actually show.

The fonts are the biggest single item in the first visit's bytes, and a full Latin
typeface carries hundreds of glyphs no screen in this app ever paints. Subsetting keeps
the same typeface, the same weights and the same rendering for every string the client
can render; it only drops the glyphs nothing asks for.

The character set is the union of every character in the web client's and the server's
source, every printable ASCII character, Latin-1, and the typographic marks the copy
uses. Anything a person types (a file name in a script the font does not cover) fell back
to a system font before this change and still does.

    python3 scripts/subset-fonts.py            # rewrite web/public/fonts in place
    python3 scripts/subset-fonts.py --check    # report coverage and sizes, change nothing
"""
from __future__ import annotations

import subprocess
import sys
from pathlib import Path

from fontTools.ttLib import TTFont

ROOT = Path(__file__).resolve().parent.parent
FONT_DIR = ROOT / "web" / "public" / "fonts"
SOURCES = [ROOT / "web" / "src", ROOT / "server" / "src", ROOT / "web" / "index.html"]

# Marks that are part of the copy rather than of any one file: the middle dot in
# "2.9 KB · PDF", the ellipsis in "Loading…", the curly quotes around a file name, the
# multiplication sign in a zoom control.
EXTRA = "·–—…‘’“”×÷°±µ€£¥§¶•‰‹›«»→←↑↓½¼¾✓✕№"


def wanted() -> set[str]:
    chars = set(chr(c) for c in range(0x20, 0x7F))          # printable ASCII
    chars |= set(chr(c) for c in range(0xA0, 0x100))        # Latin-1
    chars |= set(EXTRA)
    for src in SOURCES:
        files = [src] if src.is_file() else list(src.rglob("*"))
        for path in files:
            if path.is_file() and path.suffix in {".ts", ".html", ".css"}:
                chars |= set(path.read_text(encoding="utf-8", errors="ignore"))
    return {c for c in chars if c.isprintable()}


def main() -> int:
    check = "--check" in sys.argv
    chars = wanted()
    text = "".join(sorted(chars))
    print(f"character set: {len(chars)} characters")
    total_before = total_after = 0
    missing: dict[str, list[str]] = {}
    for font_path in sorted(FONT_DIR.glob("*.woff2")):
        before = font_path.stat().st_size
        total_before += before
        if not check:
            out = font_path.with_suffix(".subset.woff2")
            subprocess.run(
                ["pyftsubset", str(font_path), f"--text-file=/tmp/kfiles-charset.txt",
                 "--flavor=woff2", "--layout-features=*",
                 f"--output-file={out}"],
                check=True,
            )
            out.replace(font_path)
        after = font_path.stat().st_size
        total_after += after
        cmap = TTFont(font_path).getBestCmap()
        gaps = sorted(c for c in chars if ord(c) not in cmap)
        # A gap is only a regression if the font had the glyph before; fonts legitimately
        # differ, and the browser already falls back per glyph.
        missing[font_path.name] = gaps
        print(f"  {font_path.name:34s} {before:6d} -> {after:6d} bytes"
              f"  glyphs={len(cmap):4d}  not in font={len(gaps)}")
    print(f"fonts total: {total_before} -> {total_after} bytes "
          f"({(total_before - total_after) / 1024:.1f} KiB less)")
    interesting = {k: v for k, v in missing.items() if v}
    if interesting:
        for name, gaps in interesting.items():
            print(f"  {name} has no glyph for: {''.join(gaps[:40])}"
                  f"{' …' if len(gaps) > 40 else ''}")
    return 0


if __name__ == "__main__":
    Path("/tmp/kfiles-charset.txt").write_text("".join(sorted(wanted())), encoding="utf-8")
    raise SystemExit(main())
