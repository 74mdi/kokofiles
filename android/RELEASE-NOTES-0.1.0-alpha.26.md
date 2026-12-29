# KFiles 0.1.0-alpha.26

The rail's column grows with the text scale, and the rail at 200% text is photographed and
checked now.

## What changed

- **The rail at 200% text.** At 200% text the rail was 88dp wide with 10sp labels, so three of
  the six destinations were drawn as "Webh…", "Conne…" and "Settin…". A rail whose labels cannot
  be read is a rail nobody can use. The column now measures its widest label in the style the
  labels are drawn in and sets its width from that, up to a third of the window. At the normal
  scale the measurement comes out under 88dp, so nothing moves there.

## What this release proves

- **The rail with large text.** The wide pass sets the text scale to 200% while the window is
  still 720dp, captures the rail, asserts that the six destinations are still one narrow column
  in the site's order, and then checks that every name fits the room its item gives it. A name
  drawn as wide as its room is a name drawn with an ellipsis, and that is the only thing that
  says so: the dump carries the whole word, in the right place, in the right order, and the
  text sweep passes it. Both rail frames are checked this way, and the check has its own test
  in the run - four dumps whose answer is known, including the widths the real clipped rail
  carried - so a run that cannot fail on a clipped name stops before it takes a picture.
- **The rest of the app, unchanged.** The phone frames, the dark frames, the large-text frames,
  the pair probe and the text sweep run exactly as they did in alpha.25.

## What the gate measured

- `TEXT SWEEP checked=73 skipped=0 failed=0 unreached=0 not-in-front=0`
- `CAPTURES verified=52`
- `FRAMES expected=77 missing=0`, `UNIT TESTS PASSED`.
- Run: https://github.com/74mdi/kokofiles/actions/runs/52554082851

## What is not tested

- **The rail at text scales between 100% and 200% was not captured**, and neither was the rail on
  a real tablet panel: the width is set by density on this emulator, not by a different device.
- **The label-fit check is tied to the rail's 4dp of item padding** at this pass's density: it
  passes that padding in pixels, so changing the padding without changing the check weakens it.
- **The instrumented smoke tests run their network calls inline**, so they do not exercise the
  dispatcher the app ships. A separate test now does, but it is new in a later batch and is not
  in this build.
- **No PDF, video or audio preview.** Those files still open the facts sheet. A PDF preview is
  written and compiles, but no run has exercised it, so it is not in this build and is not
  claimed.
- **Pinch zoom has still not been pinched on a phone.**
- **The dark theme was captured on Files and Webhooks only**, not on every screen.
