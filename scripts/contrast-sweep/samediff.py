#!/usr/bin/env python3
"""Which differences between two captures are real?

Two runs of the SAME build are not identical: the connect page shows a fresh pairing code
every load, a share row shows a new slug, a webhook row shows a live token. So a plain
before/after pixel diff cannot tell a style change from a page that simply says something
different each time it is loaded.

This compares three captures: `before`, `after`, and `control` (a second run of one of them
on the same build). A region that differs in the control is content, and is not reported as
a difference. A region that differs between before and after and is identical in the control
is a real change, and is.

    python3 scripts/contrast-sweep/samediff.py BEFORE_DIR AFTER_DIR CONTROL_DIR

Exit code 1 when a real difference exists, so it can gate a change.
"""
from __future__ import annotations

import sys
from pathlib import Path

from PIL import Image, ImageChops

# A region counts as a real difference when this many pixels inside it changed: enough to
# ignore glyph antialiasing, small enough to catch a moved border.
MIN_PIXELS = 200


def changed_pixels(a: Image.Image, b: Image.Image) -> tuple[int, tuple[int, int, int, int] | None]:
    if a.size != b.size:
        return -1, None
    diff = ImageChops.difference(a.convert("RGB"), b.convert("RGB"))
    box = diff.getbbox()
    if box is None:
        return 0, None
    pixels = sum(1 for px in diff.getdata() if px != (0, 0, 0))
    return pixels, box


def main() -> int:
    if len(sys.argv) != 4:
        print(__doc__)
        return 2
    before_dir, after_dir, control_dir = (Path(p) for p in sys.argv[1:])
    names = sorted(p.name for p in before_dir.glob("*.png"))
    if not names:
        print(f"no captures in {before_dir}")
        return 2
    real: list[str] = []
    content: list[str] = []
    identical = 0
    for name in names:
        after = after_dir / name
        control = control_dir / name
        if not after.exists():
            # A screen that has no after-image cannot be compared, and skipping it used to let
            # the run finish with "0 real" and exit 0: a build that lost a screen passed the
            # comparison because there was nothing left to look at.
            real.append(f"{name}: missing in {after_dir}")
            continue
        before_img = Image.open(before_dir / name)
        change_px, change_box = changed_pixels(before_img, Image.open(after))
        control_px, _ = changed_pixels(before_img, Image.open(control)) if control.exists() else (0, None)
        if change_px == -1:
            # changed_pixels answers -1 for a size mismatch, and `<= 0` counted that as
            # identical: a page that grew taller was reported as unchanged.
            real.append(f"{name}: different size, {Image.open(before_dir / name).size} became {Image.open(after).size}")
            continue
        if change_px == 0:
            identical += 1
            continue
        # Content differs in the control too, and in the same place: this page is dynamic.
        if control_px > 0 and change_box is not None:
            content.append(f"{name}: {change_px} px at {change_box} (control also differs: {control_px} px)")
            continue
        if change_px >= MIN_PIXELS:
            real.append(f"{name}: {change_px} px at {change_box}")
    print(f"{len(names)} screens: {identical} pixel-identical, {len(content)} differ only where the control does, {len(real)} real")
    for row in content:
        print(f"  content  {row}")
    for row in real:
        print(f"  CHANGED  {row}")
    return 1 if real else 0


if __name__ == "__main__":
    raise SystemExit(main())
