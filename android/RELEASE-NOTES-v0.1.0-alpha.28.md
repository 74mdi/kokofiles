# KFiles 0.1.0-alpha.28

The viewer says how big the file is and when it changed.

## What changed

- **The size and the date, under the name.** The viewer was holding the file's record and
  showing only its name, so a photo you were looking at could be 40 KB or 40 MB and nothing on
  the screen said which, and finding out meant leaving the viewer for the facts sheet. The size
  and the relative modified time now sit under the name, in the same form the file list uses.
- **Download stays where alpha.27 put it**, beside the name and the close, and the line that says
  where a saved file went still appears under them.

## What this release proves

- **The line is drawn.** `ScreenSmokeTest.fileViewerSaysHowBigTheFileIs` renders the viewer for a
  2 KB file and asserts "2.0 KB" is on the screen; it runs with the other instrumented tests, and
  the old viewer had no such text at all. The viewer frame from the same run shows
  `102 KB · 2m` under the name, above the picture.
- **Nothing else moved.** The phone frames, the dark frames, the large-text frames, the rail at
  200% text with its label-fit check, the pair probe and the text sweep all run as they did in
  alpha.27, and the dump-attribution check runs before any capture.

## What the gate measured

- `TEXT SWEEP checked=73 skipped=0 failed=0 unreached=0`
- `CAPTURES verified=52 unverified=none`
- `FRAMES expected=77 missing=0`, `UNIT TESTS PASSED`, 21 instrumented tests started.
- Run: https://github.com/74mdi/kokofiles/actions/runs/52755945436

## What is not tested

- **The number is drawn, not checked against the server.** The frame and the assertion prove the
  line is on the screen for the size the app was given; no check compares it with the server's
  own figure for that file.
- **A file whose modified time is unknown** was not photographed, so what the line says for a file
  with no date is not shown here.
- **No PDF, video or audio preview.** Those files still open the facts sheet.
- **The list's remembered sort and list/grid choice is parked and unproven.** It exists on a
  branch, but every run of that batch has failed in the harness before reaching the step, so
  nothing about it is proven either way and it is not in this build.
- **The rail at text scales between 100% and 200% was not captured**, and neither was the rail on
  a real tablet panel.
- **The dark theme was captured on Files and Webhooks only**, not on every screen.
