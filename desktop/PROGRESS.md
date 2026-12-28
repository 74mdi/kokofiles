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

## The window can be resized, but the page is still laid out at the width it started with

Found 2026-12-28 against 0.1.48, by reading the window's own pixels at several widths.

Resize the window and the layout does not follow. At 920, 960, 1000, 1100 and 1200 px the
row rules, the search field and the shares card all run to the window's last pixel column
(rightmost non-background x equals the window width minus one in all five captures), and
the Files table's SIZE column is cut mid-word at 1000 - the 1280 px row clipped by the
window edge, not a column that failed to fit.

`State.win-w` is set in one place, `app.rs:855-861`, and only when the binary is started
with `--size`, which is a probe flag that release builds refuse. Nothing updates it on a
live resize. Every responsive rule in the templates reads it: `page-width: State.win-w -
rail` (app.slint:272), the search placeholder at 640, the square-button rules at 400. The
one rule that does track the window is `Theme.compact-table`, which reads `root.width`,
which is why a resized page half-adapts: the narrow layout turns on and the body stays
1216 px wide.

The fix is to make the window the authority for its own size - mirror the window's width
and height into the state on resize - and it needs a frame at three widths before and
after, because it changes the width rule on every page.
