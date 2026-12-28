# Desktop client: open findings

## A screenshot of the root window is not a screenshot of this app

Found 2026-12-28 while trying to photograph the narrow layout against the published
binary. Written down because the wrong conclusion was reached first, carefully, and
reported before it was caught.

**What happened.** The app was resized with `xdotool windowsize` and captured with
`xwd -root` piped through `xwdtopnm`. After any resize the capture showed the whole window
as diagonal stripes: unreadable, and unchanged by switching pages or by minimizing and
restoring. At the default window size the same capture was clean, which made the resize
look like the cause. It was not.

**The check that settled it.** Capture the window itself rather than the root:
`xwd -id <window-id>` and read its 32-bit image directly (`/tmp/wcap.py`, kept with the
other review scripts). At 1000x780 after the same resize that striped every root capture,
the window's own pixels are a clean, correct Files page - right type, right spacing, every
row legible. Same binary, same resize, same moment; only the read path differs. 0.1.42
and 0.1.48 both behave this way, so nothing changed between releases either.

**Why the root capture breaks.** This client's window is a 32-bit ARGB visual. `xwd -root`
reads the root window, and the composite it returns for that visual after a resize is not
the window's content. Before the resize the window covers the whole root, which is why the
capture looked right then. The mechanism matters less than the rule it produces.

**The rule.** A capture path that cannot be wrong in a way you would notice is not
evidence. Root capture could not tell "the app drew stripes" from "my tool read stripes",
and both look identical in the file. The window capture by id is the instrument now, and
it takes one command.

**What is actually true about resizing.** The window resizes correctly and redraws
correctly at every size tried (1280x860 to 1000x780, to 760x820, and back up). The narrow
layouts render as designed.

## The window's size is the window's

Found 2026-12-28 against 0.1.48 and 0.1.50, fixed in 0.1.51 and measured on the published
binary.

Resizing the window used to leave every page laid out at the size the app started with, so
the window clipped it: at 1000 px the Files table's SIZE column was cut mid-word, and the
shares card ran off the right side at every width below its start. The cause was one line
in `AppWindow` - `width: root.win-w; height: root.win-h;` - which bound the root's size to
Slint properties that only the review tool ever set. `changed width => State.win-w =
root.width` could not help, because `root.width` was the pinned property, and
`Theme.compact-table` read the same pinned value, which is why the page half-adapted.

0.1.51 removes the binding and has the review tool set the window's size through the
windowing API. Measured on the published binary, the rightmost non-background pixel in the
content area is 33 px from the window edge at 920, 1000 and 1100 px - the page's 32 px
padding and a 1 px border - where before the fix it was the window width minus one.

The first diagnosis in this note blamed `State.win-w` being set once at startup. That was
wrong in a way worth keeping: the handlers that update it were there all along, and
reading them without asking what `root.width` actually was would have left the binding in
place.

## Closed: the share badge's width, and what a Slint name column actually does

0.1.53 fixed the badge: `max-width: 80px`, and the audit now reports `Badge 544,152 80x20`
where it used to report `273x20`. The rect dump (`KFILES_DUMP_RECTS=1`, added in the same
batch) is what settled it after three failed property changes, because it compared the same
component in two places: 273 px in a share row, 63 px on the devices page, at the same
window width.

## Open: the badge cannot sit beside the *word* while the name elides

Measured on a branch build, 760 px, with a probed name (`ProbedText` in `components.slint`):

- name with `horizontal-stretch: 0`: `100,490 524x16` - the whole line, stretch ignored;
- name with `max-width: page-width - 220px`: `100,490 484x16` - capped, still not the word;
- the badge follows at the end of that box, so it sits at the line's right edge either way.

A `Text` with `overflow: elide` claims the width it is given rather than its word's width,
so every layout containing one hands it the line and pushes its siblings to the end. Putting
the badge immediately after the name therefore needs the name's width to come from something
other than the layout - the client measuring the string in Rust and setting the width, or a
design that keeps the badge at the row's end (which is where it is now, and where the
devices page puts its revoked badge).

Nothing was merged for this: the branch was deleted and 0.1.54 does not exist.
