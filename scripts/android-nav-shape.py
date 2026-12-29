#!/usr/bin/env python3
"""Where the app's destinations are: a row along the bottom, or a column down the left.

The app draws a bottom bar on a phone and a rail at 600dp and wider, and the same six labels
are in both, so a dump cannot be told apart by its words. Every frame in the evidence run was
a phone frame: the rail, which is the first thing a tablet sees, had never been photographed
or checked. This reads the six labels' own rectangles and says which shape they are in.

    python3 scripts/android-nav-shape.py <dump.xml> <width> <height> <rail|bar>

Exit 1 when the shape is not the one asked for, and also when the six labels cannot be found:
a check that passes on a dump it could not parse is the check this repository keeps finding.
"""
import re
import sys
import xml.etree.ElementTree as ET

BOUNDS = r"\[(-?\d+),(-?\d+)\]\[(-?\d+),(-?\d+)\]"
DESTINATIONS = ["Files", "Shares", "Webhooks", "Connect", "Trash", "Settings"]


def rect(node):
    m = re.search(BOUNDS, node.get("bounds", ""))
    if not m:
        return None
    l, t, r, b = (int(x) for x in m.groups())
    if r <= l or b <= t:
        return None
    return (l, t, r, b)


def main():
    if len(sys.argv) < 5:
        print(__doc__)
        return 2
    path, width, height, want = sys.argv[1], int(sys.argv[2]), int(sys.argv[3]), sys.argv[4]
    root = ET.parse(path).getroot()
    # A destination's name is also a screen heading: "Files" is the top of the list and the
    # first label of the bar. So every occurrence is kept and the shape is looked for among
    # them, rather than taking the first one and calling the heading a nav item.
    spots = {d: [] for d in DESTINATIONS}
    for node in root.iter("node"):
        text = (node.get("text") or "").strip()
        if text in spots:
            box = rect(node)
            if box:
                spots[text].append(((box[0] + box[2]) // 2, (box[1] + box[3]) // 2))
    missing = [d for d in DESTINATIONS if not spots[d]]
    if missing:
        print(f"NAV SHAPE NOTHING [{path}]: no {', '.join(missing)} label at all: this dump "
              f"cannot say where the bar is")
        return 1

    def fits(choice):
        xs = [p[0] for p in choice]
        ys = [p[1] for p in choice]
        # In the site's order, which is the other half of what this app promises: the labels
        # are DESTINATIONS' order left to right in a bar and top to bottom in a rail.
        ordered_x = all(a < b for a, b in zip(xs, xs[1:]))
        ordered_y = all(a < b for a, b in zip(ys, ys[1:]))
        if want == "bar":
            return min(ys) > height * 0.75 and min(xs) < width * 0.35 and max(xs) > width * 0.65 and ordered_x
        if want == "rail":
            # A rail is a column at the left, and the app packs its items at the top: the six
            # labels sat between y=188 and y=608 of a 2400px window in run 52483929455, and a
            # rule that demanded they span a quarter of the height called the real rail a
            # failure. What makes it a rail is one narrow column, in order, top to bottom.
            return max(xs) < width * 0.30 and (max(xs) - min(xs)) < width * 0.10 and ordered_y
        return False

    import itertools
    combinations = 1
    for d in DESTINATIONS:
        combinations *= len(spots[d])
    if combinations > 4096:
        print(f"NAV SHAPE NOTHING [{path}]: {combinations} ways to pick one label each, which is "
              f"not a screen this check can read")
        return 1
    for choice in itertools.product(*(spots[d] for d in DESTINATIONS)):
        if fits(choice):
            listed = " ".join(f"{d}@({p[0]},{p[1]})" for d, p in zip(DESTINATIONS, choice))
            print(f"NAV SHAPE OK [{path}]: {want}, {listed}")
            return 0
    every = " ".join(f"{d}@{spots[d]}" for d in DESTINATIONS)
    print(f"NAV SHAPE FAIL [{path}]: asked for a {want}, and no arrangement of these is one: {every}")
    return 1


if __name__ == "__main__":
    sys.exit(main())
