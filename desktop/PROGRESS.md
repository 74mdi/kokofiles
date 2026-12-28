# Desktop client: open findings

## Resizing the window corrupts what the window draws

Found 2026-12-28 against the published 0.1.48 binary (`kfiles-desktop`, sha256 checked
against SHA256SUMS) on Xvfb :98, 1280x860, no GPU, llvmpipe as the GL driver.

At its default size the window draws correctly. After any resize the layout re-flows to
the new width, and everything the window draws becomes diagonal stripes - text shapes are
still visible inside them, but no word is readable. Restarting the app clears it; nothing
else does.

The four questions, and what was measured:

**1. Is it the GL driver?** No. With `LIBGL_ALWAYS_SOFTWARE=1` the app was restarted and
resized 1280x860 -> 1000x780; the stripes appeared exactly as before. Both runs end up on
llvmpipe here, so this rules out "a hardware driver doing something odd" and does not rule
out llvmpipe itself. There is no GPU on this machine to compare against.

**2. Is the surface damaged, or is the redraw after a resize what breaks?** The surface is
damaged. With the window already striped: switching pages from the rail, and minimizing
then restoring the window, both leave it striped. A repaint that is not a resize does not
clear it.

**3. What shape does it take?** Any resize. 1280x860 -> 760x820 (shrink) and
1280x860 -> 1100x800 and 1280x860 -> 1000x780 all stripe; 760x820 -> 1100x800 stayed
striped, so a second resize does not recover it. It is not specific to shrinking.

**4. Does the app still work while striped?** Yes, and the input is not mis-mapped. Clicking
the rail at the coordinates the layout gives (Files at 95,84; Webhooks at 95,156) changes
the page: the pixels in the content area change on each click. So the fault is in what the
window presents, not in where it thinks its controls are.

### What this means

A person on a machine like this one who drags the window edge gets an unreadable window
until they restart the app. Whether a machine with a working GPU driver does the same is
not established, and this box cannot answer it. Until it is answered, treat this as a
defect that outranks layout polish, and do not claim the narrow layout is fine on the
strength of a frame: no narrow frame can be taken from a released binary here, because
`--screenshot` and `--size` are probe flags that release builds deliberately refuse.

Cheap next probes, in order: run the same binary on a machine with a real driver; try the
same resize under a different backend (`SLINT_BACKEND=winit-software` if this Slint build
carries it); and check whether a newer Slint than the pinned 1.19 has a fix for the
resize/present path.
