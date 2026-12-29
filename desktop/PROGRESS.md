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

## Typing goes nowhere until the window has focus

Found 2026-12-29 while trying to rename a folder to a name that already existed, and it
cost a wrong conclusion first: a rename that "succeeded" with the old name in the field.

**What happened.** `xdotool type "Photos 2025"` into the rename sheet's field left the
field reading `Invoices-2026`. A click in the field and `ctrl+a` did select the text, so
the sheet looked focused. It was not: with no window manager running, nothing had set X
input focus, `xdotool getwindowfocus` answered `1` (none), and the keystrokes were dropped.
`xdotool windowfocus <window-id>` first, and the same type command lands.

**Why it is worth a note.** The failure is invisible in the frame. A capture of a sheet
with an untouched field looks exactly like a capture of a sheet that ignored the input, and
the next press submits the old value - here a rename to the folder's own name, which the
server accepted and the client toasted as "Renamed". The rule: set focus on the window
before typing anything, and if a field reads what it read before, suspect the harness
before the client.

**The check.** After `xdotool windowfocus`, typing into the same field produced
`Photos 2025` and the sheet refused it with "A folder called Photos 2025 already exists
there." - the behaviour that was being tested in the first place.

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

## Capturing the desktop: two traps that make a frame lie

Both were hit on 2026-12-29 while checking the folder zip.

**A 24-bit capture decodes to nothing if the reader assumes 32.** The capture helper
unpacked the X pixmap as four bytes per pixel. On this Xvfb screen the depth is 24, so
every pixel came back with the channels shifted and the frame was a black rectangle whose
sidecar looked perfectly correct. The helper now reads the pixmap's own bits-per-pixel and
uses the same mask arithmetic for 24 and 32, and it proves itself before every capture by
building a strip of four known swatches and decoding them back. A capture path that cannot
fail visibly is worse than no capture.

**An obscured window is captured as whatever is on top of it.** There is no backing store
on this X server, so an occluding window - a Chrome window titled "KFiles" was enough -
was saved under the desktop's own name, with the desktop's sidecar beside it. The helper
now picks the window whose process is `kfiles-desktop` and refuses when there is none, and
the rule is to kill or `xdotool windowraise` the occluder first. If a frame looks stale,
change the page to force a repaint rather than trusting a second capture of the same view.

**A scripted edit can delete what it did not mean to.** While changing two `enabled:` lines in
`app.slint` a python `split`/join on the line `enabled: !State.file-busy;` was rebuilt from
the first three pieces only, so everything after the third match - 900 lines of the file -
was dropped. The edit looked successful: the two intended lines were correct, `git diff
--stat` was read past, and the loss only surfaced when CI failed the Slint compile. The
guard belongs in the script, not in the reviewer: count the file's lines before and after,
and refuse to write when the delta is not the one the edit intends (`-1 +3`, say), plus
assert the tail you expect is still there. After any scripted edit of a file this size,
`git diff --stat` must show the same order of magnitude as the change you meant to make; a
diff that is bigger than the edit is the tell.

**A fix that changes no pixels did nothing.** Centring the compact rail's caption took three
builds. The first two produced frames byte-identical to the uncentred one - same sha256 - and
that was the answer, not a coincidence: `alignment: center` inside a conditional had nothing
to centre in, because a conditional is generated as an element of its own and `parent.width`
there was the wrapper's width, which is only as wide as its content. Once the layout spanned
the item, `RowIcon` - which sets `width` but not `height` - took all 48 px of the item as a
positioned child and the caption landed on top of it. The version that works places both
children explicitly at `(root.width - self.width) / 2` with a stated icon height, so the
centres can be measured: icons at 31.5, captions 31.0 to 32.0, in a 0..62 rail.

The habit: after a layout fix, compare the new frame's sha256 with the old one. Identical
bytes mean the change is a no-op, whatever the code says. Then measure the boxes - icon
centre, caption centre, highlight edges - and only merge when the numbers say one axis.

## Pushing to a URL does not move `origin/main`

`git push https://x-access-token:...@github.com/... main` writes the commit to the server
and prints the ref update, but it does not move `refs/remotes/origin/main`: that ref is
moved by a push to the named remote or by a fetch. On 2026-12-29 a `git reset --hard
origin/main` a few minutes after such a push reset main to the previous release and left
two local commits off it, because `origin/main` still pointed there. Nothing was lost - the
tag and the reflog held them - but the order to trust is: push, then `git fetch origin
main`, then read `origin/main`. After that, `git reset --hard origin/main` means what it
says.
