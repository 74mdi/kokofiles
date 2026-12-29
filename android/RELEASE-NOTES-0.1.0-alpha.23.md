# KFiles 0.1.0-alpha.23

A phone row gives its width to the name, Back goes up a folder, a paired device says what it
is, and the image viewer stopped guessing about your files.

## What changed

- **The image viewer says which failure it is.** alpha.22 printed
  `photo.jpg could not be drawn. It may not be an image.` over a file it had never examined:
  the app knew that drawing failed and nothing else. It now fetches the file itself and says
  only what it knows. `could not be fetched from the server (HTTP 404)` when the server did
  not send it, `is not an image this app can draw` when the bytes are not an image format
  (decided by the bytes, not the extension), `arrived, but this app could not decode it` when
  they are an image the decoder refused. Each one has a `Try again` button, and pressing it
  really fetches again.
- **A phone row gives the name the width.** The type glyph is gone from the row on a phone, so
  a long name gets the space the glyph held. The thumbnail stays, because a thumbnail is the
  file's content and not a decoration; a row with no picture starts at the name.
- **Back goes up a folder.** On a folder's list, Back used to leave the app. It now goes to
  the parent folder, and only leaves the app from the root.
- **A paired device is called what it is.** The Connect screen lists each paired device with
  `Android`, `iOS` or `Not recorded`. Before this the app's own pairing sent no platform at
  all, so its own row said nothing; the app now sends `android`, and the server keeps
  `unknown` for a device that never said, which the screen shows as `Not recorded` rather than
  inventing one.
- **A file row always shows something.** The thumbnail when the server can make one, the
  file's own icon when it cannot, and the server says when it has no ffmpeg to make one with.
- **A select shows a down chevron.** The design's select control drew the arrow for going into
  a folder, which means the opposite thing on the same screen.

## What the gate measured

- `TEXT SWEEP checked=66 skipped=0 failed=0 unreached=0 not-in-front=0`
- `CAPTURES verified=45`
- `FRAMES expected=69 missing=0`, `UNIT TESTS PASSED`.
- Run: https://github.com/74mdi/kokofiles/actions/runs/52455912429

Every screen this batch changes was looked at, not only counted: the Files list at 360 dp with
the full names and no type glyph on the rows, the Connect screen with `Android` and
`Not recorded` on two different rows, and the viewer in three states - the photo drawn, a file
that is not an image with its sentence and its button, and the same viewer after the server
refused the file (`HTTP 404`), which then drew the photo when the retry was pressed.

## Also fixed in the gate

- **The drawn check could not catch a viewer that drew nothing.** It asked for 40 distinct
  colours where the photo belongs. The failed frame of run 52441205867 measured 42 and the
  drawn frame 776, so a blank screen passed a check written for blank screens by one colour.
  It asks for 200 now, in fractions of the frame instead of pixels, and the frame-check
  selftest builds a flat picture and a gradient and proves the counter separates them.
- **The rectangle check could not fail at all.** The harness piped it into `tee`, so the
  pipeline's status was `tee`'s: run 52449788983 printed seven findings and reported
  `failed=0`. Its own status counts now. And its overlap rule compared every text node with
  every other one, so a panel drawn over the list made the panel's title "overlap" the row
  behind it, which was six of those seven. Two labels drawn on top of each other share the
  container that lays them out, so the rule compares siblings. No product defect was hiding
  behind either: all seven findings were the dump's shape, not the screen.
- **`scripts/android-rect-check-test.sh` proves each rule** against a dump built for it (an
  overlap in one row fails, the same rectangles in different containers pass, an edge, an
  ellipsis, a missing label and an empty dump all fail), and the harness runs it before its
  first capture.
- **A crash keeps its reason.** The per-screen log clear no longer wipes the crash buffer, and
  the two places that recover a lost foreground print it.

## What is not tested

- **The decode-failed sentence has not been seen on a screen.** The only undrawable fixture is
  random bytes under a `.jpg` name, which is the not-an-image case. A file that is a real
  image format and truncated would prove the third sentence; there is no such fixture yet, so
  that sentence is in the build and unproven.
- **Pinch zoom has still not been pinched on a phone.** The gesture is in the build and the
  capture shows the fitted image.
- **No PDF, video or audio preview.** Those files still open the facts sheet.
- **The dark theme was not captured in this run.**
