#!/usr/bin/env python3
"""Whether each destination's name fits in the room the rail gives it.

The rail is a column of six names, and a name too wide for its column is drawn with an
ellipsis: at 200% text a fixed 88dp column drew "Webh...", "Conne..." and "Settin..." and
nothing else. No rectangle check sees that - the text node is there, in the right place, at
the right size - and the dump keeps the whole word in its text attribute, so the word cannot
say it either. What it leaves is the width: a clipped label is drawn exactly as wide as the
room it has, so its rectangle ends where the item's padding begins.

    python3 scripts/android-nav-fit.py <dump.xml> <pad-px>

pad-px is the padding either side of a label inside its item, in pixels at the run's density
(the rail pads 4dp on each side, which is 12px at 240dpi). Exit 1 when a label fills its room,
and also when the six names cannot be found: a check that passes on a dump it could not parse
is the check this repository keeps finding.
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


def holder_of(node, parent):
    """The clickable box this label sits in, or None.

    A destination's name is also a screen heading, and a heading has no item around it, so a
    label only counts when the thing holding it is clickable: that is the rail's own row for
    that destination.
    """
    holder = parent.get(node)
    for _ in range(3):
        if holder is None:
            return None
        if holder.get("clickable") == "true":
            return holder
        holder = parent.get(holder)
    return None


def main():
    if len(sys.argv) < 3:
        print(__doc__)
        return 2
    path, pad = sys.argv[1], int(sys.argv[2])
    root = ET.parse(path).getroot()
    parent = {child: node for node in root.iter("node") for child in node}
    found = {}
    for node in root.iter("node"):
        text = (node.get("text") or "").strip()
        if text not in DESTINATIONS:
            continue
        box, holder = rect(node), holder_of(node, parent)
        if box is None or holder is None:
            continue
        hbox = rect(holder)
        if hbox is None:
            continue
        found.setdefault(text, []).append((box[2] - box[0], hbox[2] - hbox[0]))

    missing = [d for d in DESTINATIONS if d not in found]
    if missing:
        print(f"NAV FIT NOTHING [{path}]: no {', '.join(missing)} label inside a destination: "
              f"this dump cannot say whether a name fits")
        return 1

    room_for, clipped = {}, []
    for name, spots in found.items():
        width, holder_width = max(spots)
        room = holder_width - pad
        room_for[name] = (width, room)
        if width >= room:
            clipped.append(name)
    if clipped:
        detail = ", ".join(f"{n} {room_for[n][0]}px of {room_for[n][1]}px of room" for n in clipped)
        print(f"NAV FIT FAIL [{path}]: {detail} - a name drawn as wide as its room is drawn "
              f"with an ellipsis")
        return 1
    widest = max(room_for.items(), key=lambda kv: kv[1][0])
    print(f"NAV FIT OK [{path}]: widest {widest[0]} {widest[1][0]}px of {widest[1][1]}px of room")
    return 0


if __name__ == "__main__":
    sys.exit(main())
