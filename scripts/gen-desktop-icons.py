#!/usr/bin/env python3
"""Generate the desktop client's icon set from the web client's own icon map.

The web client draws its icons as inline SVG path data in `web/src/ui.ts`. The
desktop client cannot use DOM icons, so it needs files. Copying the paths by hand
would let the two drift, so this reads the map straight out of `ui.ts` and writes
one `.svg` per icon into `desktop/assets/icons/`.

    python3 scripts/gen-desktop-icons.py            # write the files
    python3 scripts/gen-desktop-icons.py --check    # fail if a file is stale

The stroke is fixed at #000000 and the client tints each icon with `colorize`, so
one file serves every theme and design.
"""

from __future__ import annotations

import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
SRC = ROOT / "web" / "src" / "ui.ts"
OUT = ROOT / "desktop" / "assets" / "icons"

TEMPLATE = (
    '<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" '
    'stroke="#000000" stroke-width="1.4" stroke-linecap="round" stroke-linejoin="round">'
    "{body}</svg>\n"
)


def icon_map() -> dict[str, str]:
    text = SRC.read_text(encoding="utf-8")
    start = text.index("const ICONS")
    block = text[start : text.index("};", start)]
    # Entries are `name: '<svg body>',` and every body uses single quotes, so the
    # value ends at the first quote that is followed by a comma or newline.
    found = re.findall(r"^\s{2}([a-zA-Z]+):\s*'((?:[^'\\]|\\.)*)',?\s*$", block, re.MULTILINE)
    return {name: body for name, body in found}


def main() -> int:
    icons = icon_map()
    if not icons:
        print("no icons found in web/src/ui.ts", file=sys.stderr)
        return 1
    OUT.mkdir(parents=True, exist_ok=True)
    stale = []
    for name, body in sorted(icons.items()):
        path = OUT / f"{name}.svg"
        content = TEMPLATE.format(body=body)
        if path.exists() and path.read_text(encoding="utf-8") == content:
            continue
        stale.append(name)
        if "--check" not in sys.argv:
            path.write_text(content, encoding="utf-8")
    if "--check" in sys.argv:
        if stale:
            print(f"{len(stale)} stale icon file(s): {' '.join(stale)}", file=sys.stderr)
            print("run: python3 scripts/gen-desktop-icons.py", file=sys.stderr)
            return 1
        print(f"{len(icons)} icons match web/src/ui.ts")
        return 0
    print(f"{len(icons)} icons in web/src/ui.ts, wrote {len(stale)} to desktop/assets/icons/")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
