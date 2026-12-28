# KFiles 0.1.0-alpha.21

This build lets you look at a file instead of only reading about it, and it makes the
Android evidence gate fail on the screens it could not reach.

## What changed

- **A file opens.** Tapping a file row opens the file itself when the app can show it: an
  image fills the screen, drawn to fit and pinchable to 6x, and a text file is read from
  the server and shown in the mono face. Anything else keeps the facts sheet, which now
  carries an Open button for the two kinds that can be looked at.
- **The viewer covers the whole screen.** It first opened inside the app's own frame, so the
  tab bar stayed visible under the picture. It is drawn outside that frame now, over the
  status bar and the tab bar both, with the file name and a close button on top.
- **The new folder sheet works at 200% text.** The text field was sized to the space it
  was given, so inside a dialog it grew to the sheet's whole height and pushed Create and
  Cancel off the bottom edge. It is now as tall as its own line. The broken sheet is run
  49428591113; the fixed one is in the run of this build.
- **A sweep step that cannot reach its screen fails the run.** Eleven steps used to print
  "could not ..." and carry on, so a run that never opened a file's details ended green
  with `checked=47 failed=0`. Those misses are counted now and fail the run.
- **A picture of another app is not a picture of the screen.** When the app had been left,
  five tab screens were rectangle-checked against the launcher. The bar recovery starts
  the app when it is not in front, and a screen checked while the app is not in front
  fails the run.

## What the gate measured

- `TEXT SWEEP checked=51 skipped=0 failed=0 unreached=0 not-in-front=0`
- `CAPTURES verified=30`
- `TEST GATE PASSED`, 19 tests, 0 failed.
- Run: https://github.com/74mdi/kokofiles/actions/runs/52253008022

## What is not tested

- **Pinch zoom has not been pinched on a phone.** The gesture is in the build and the
  emulator capture shows the fitted image; nobody has done it with two fingers on a real
  screen.
- **No PDF, video or audio preview.** Those files still open the facts sheet.
- **The text viewer was checked with one small text file.** A 5 MB log has not been
  opened, so where it starts to be slow is unknown.
