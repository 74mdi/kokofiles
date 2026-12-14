#!/usr/bin/env python3
"""Find text that a screen cannot show, from a uiautomator dump.

    python3 scripts/android-rect-check.py dump.xml 1080 2400 "Files"

Three things are reported, and each one is a way a person loses information:

  EDGE       a text node whose box leaves the screen, so part of the words is not
             drawn at all
  TRUNCATED  a node whose text ends in an ellipsis: the app is showing a shortened
             name or label and the full one is somewhere else
  OVERLAP    two text nodes drawn on top of each other, which makes both unreadable

Nodes inside a scrollable container are exempt from the EDGE check, because a list
item below the fold is off the screen by design. Everything else is a finding: this
is the check that found the selection bar clipped to "Mo" at 200% text, and the
bottom bar reading "Conne…" and "Settin…".

Exit code is 1 when anything was found, so a capture can fail on it.
"""
import sys
import xml.etree.ElementTree as ET

BOUNDS = r"\[(-?\d+),(-?\d+)\]\[(-?\d+),(-?\d+)\]"


def rect(node):
    import re

    m = re.search(BOUNDS, node.get("bounds", ""))
    if not m:
        return None
    l, t, r, b = (int(x) for x in m.groups())
    if r <= l or b <= t:
        return None
    return (l, t, r, b)


def area(a):
    return max(0, a[2] - a[0]) * max(0, a[3] - a[1])


def overlap(a, b):
    w = min(a[2], b[2]) - max(a[0], b[0])
    h = min(a[3], b[3]) - max(a[1], b[1])
    if w <= 0 or h <= 0:
        return 0
    return w * h


def main():
    path, width, height = sys.argv[1], int(sys.argv[2]), int(sys.argv[3])
    screen = sys.argv[4] if len(sys.argv) > 4 else "screen"
    tree = ET.parse(path)
    root = tree.getroot()

    findings = []
    texts = []

    def walk(node, in_scroll):
        scrollable = in_scroll or node.get("scrollable") == "true"
        text = (node.get("text") or "").strip()
        box = rect(node)
        if text and box:
            l, t, r, b = box
            if not scrollable and (l < 0 or t < 0 or r > width or b > height):
                findings.append(("EDGE", text, box))
            if text.endswith("…") or text.endswith("..."):
                findings.append(("TRUNCATED", text, box))
            texts.append((text, box))
        for child in node:
            walk(child, scrollable)

    walk(root, False)

    for i in range(len(texts)):
        for j in range(i + 1, len(texts)):
            (ta, ba), (tb, bb) = texts[i], texts[j]
            shared = overlap(ba, bb)
            if shared and shared > 0.2 * min(area(ba), area(bb)):
                findings.append(("OVERLAP", f"{ta!r} / {tb!r}", ba))

    seen = set()
    for kind, text, box in findings:
        key = (kind, text)
        if key in seen:
            continue
        seen.add(key)
        print(f"RECT {kind} [{screen}] {text!r} at {box}")
    if not findings:
        print(f"RECT OK [{screen}] no text leaves the screen, is ellipsised or overlaps")
        return 0
    print(f"RECT FAIL [{screen}] {len(seen)} finding(s)")
    return 1


if __name__ == "__main__":
    sys.exit(main())
