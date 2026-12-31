#!/usr/bin/env python3
"""Find text that a screen cannot show, from a uiautomator dump.

    python3 scripts/android-rect-check.py dump.xml 1080 2400 "Files"

Three things are reported, and each one is a way a person loses information:

  EDGE       a node whose box leaves the screen, so part of it is not drawn at all:
             text, or an icon button a person has to hit
  TRUNCATED  a node whose text ends in an ellipsis: the app is showing a shortened
             name or label and the full one is somewhere else
  PREFIX     a node whose text is the beginning of a label the screen is known to
             carry, with the rest missing: "Conne" where the label is "Connect". An
             ellipsis is one way to lose the end of a word, not the only one.
  OVERLAP    two text nodes drawn on top of each other, which makes both unreadable

Nodes inside a scrollable container are exempt from the EDGE check, because a list
item below the fold is off the screen by design. Everything else is a finding: this
is the check that found the selection bar clipped to "Mo" at 200% text, and the
bottom bar reading "Conne…" and "Settin…".

Exit code is 1 when anything was found, so a capture can fail on it.
"""
import re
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
    args = [a for a in sys.argv[1:] if not a.startswith("--")]
    expect = []
    require = []
    for a in sys.argv[1:]:
        if a.startswith("--expect="):
            expect = [x.strip() for x in a.split("=", 1)[1].split(",") if x.strip()]
        if a.startswith("--require="):
            require = [x.strip() for x in a.split("=", 1)[1].split(",") if x.strip()]
    path, width, height = args[0], int(args[1]), int(args[2])
    screen = args[3] if len(args) > 3 else "screen"
    tree = ET.parse(path)
    root = tree.getroot()

    findings = []
    texts = []

    def walk(node, in_scroll):
        scrollable = in_scroll or node.get("scrollable") == "true"
        text = (node.get("text") or "").strip()
        desc = (node.get("content-desc") or "").strip()
        clickable = node.get("clickable") == "true"
        box = rect(node)
        if box and (text or desc or clickable):
            l, t, r, b = box
            if not scrollable and (l < 0 or t < 0 or r > width or b > height):
                findings.append(("EDGE", text or desc or "(unlabelled control)", box))
        if text and box:
            l, t, r, b = box
            if not scrollable and (l < 0 or t < 0 or r > width or b > height):
                findings.append(("EDGE", text, box))
            # A label the app writes with an ellipsis on purpose - the selection bar's
            # "Move to…" - is the same characters as a clipped label, and the difference
            # is whether the words before the ellipsis are one of the screen's own labels.
            # A sentence is not a label: the viewer says "Opening big-doc.pdf…" and the
            # ellipsis is its own punctuation, so a sentence that starts with the words this
            # capture required is deliberate too (run 53001577943 called it TRUNCATED, the
            # only red left in an otherwise green run). A genuinely clipped sentence is
            # shorter than the words required, so it still fails.
            bare = text[:-1].strip() if text.endswith("…") else (
                text[:-3].strip() if text.endswith("...") else text)
            deliberate = bare in expect or any(bare.startswith(r) for r in require)
            if (text.endswith("…") or text.endswith("...")) and not deliberate:
                findings.append(("TRUNCATED", text, box))
            # A node showing the start of a known label. "Share" is a whole label of its
            # own and also the start of "Shares", so an exact match is not a shortening.
            # "Share" is a label of its own and also the first five letters of "Shares";
            # a word that is exactly one of the screen's labels is not a shortened one.
            if text not in expect:
                for want in expect:
                    if want.startswith(text) and len(text) >= 3:
                        findings.append(("PREFIX", f"{text!r} (label is {want!r})", box))
                        break
            texts.append((text, box))
        # Two labels drawn on top of each other share the container that lays them out. A
        # label from a panel drawn over the list does not share a container with the row it
        # covers, and the dump keeps both: comparing every text with every other text made
        # the viewer's own title "overlap" the row behind it, and the selection bar overlap
        # the folder underneath it, seven findings on one run that were the dump's shape
        # rather than anything on the screen.
        siblings = [(text, box)] + [
            ((c.get("text") or "").strip(), rect(c))
            for c in node
            if (c.get("text") or "").strip() and rect(c)
        ]
        for i in range(len(siblings)):
            for j in range(i + 1, len(siblings)):
                (ta, ba), (tb, bb) = siblings[i], siblings[j]
                if not ta or not tb:
                    continue
                shared = overlap(ba, bb)
                if shared and shared > 0.2 * min(area(ba), area(bb)):
                    findings.append(("OVERLAP", f"{ta!r} / {tb!r}", ba))
        for child in node:
            walk(child, scrollable)

    walk(root, False)

    # A label the screen is known to carry and that no node shows: the control is missing,
    # not shortened. Without this a dump of the wrong screen, or a screen whose control was
    # dropped, reported "RECT OK" because there was nothing there to be in the wrong place.
    # Only the labels this screen is required to carry. The full label list is for
    # recognising a shortened word; demanding all of it on every screen made nine
    # "missing" findings on Files for labels that live on Settings.
    # A requirement is met when its words are on the screen, wherever they are: at a large
    # text scale a heading wraps into two nodes, and an icon-only button carries its name
    # in the content description rather than as text. Demanding one exact node failed the
    # Shares header and the trash button for being split and icon-only.
    # Words, not characters. A requirement is a sequence of words and it has to appear as that
    # sequence: stripping punctuation alone fixed "it." and would still join the end of one word
    # to the start of the next where the text runs them together, and matching a bag of words can
    # report a sentence as present when its words are scattered across the screen. The comparison
    # is therefore token against token, in order, with the tokens of one text and of that text
    # joined to the next - the join is there because at a large text scale a heading wraps into
    # two nodes and the words end up in separate ones.
    def tokens(text):
        return [t for t in (re.sub(r"^[^\w]+|[^\w]+$", "", w) for w in text.upper().split()) if t]

    haystacks = []
    previous = None
    for t, _ in texts:
        haystacks.append(tokens(t))
        if previous is not None:
            haystacks.append(previous + tokens(t))
        previous = tokens(t)
    for node in root.iter("node"):
        desc = node.get("content-desc") or ""
        if desc:
            haystacks.append(tokens(desc))

    def contains(needle, hay):
        if not needle or len(hay) < len(needle):
            return False
        return any(hay[i:i + len(needle)] == needle for i in range(len(hay) - len(needle) + 1))

    for want in require:
        needle = tokens(want)
        if not any(contains(needle, hay) for hay in haystacks):
            # The message carries what the screen said. A check that says a word is missing and
            # does not show the line it searched sends the next person looking for a bug in the
            # app - which is what run 53027884759 spent a run on.
            seen = " / ".join(t for t, _ in texts[:4]) or "(no text on the screen)"
            findings.append(
                ("MISSING", f"label {want!r} is not on the screen; it read: {seen!r}", (0, 0, 0, 0)),
            )

    # A dump with no text at all is a screen that did not draw: a crashed app, the launcher,
    # a capture taken a second too early. Every check below would pass on it.
    if not texts:
        print(f"RECT NOTHING [{screen}] the dump has no text nodes: this is not the app's screen")
        return 1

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
