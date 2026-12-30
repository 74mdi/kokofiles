# KFiles 0.1.0-alpha.29

Settings says what this phone is called, and lets you change it.

## What changed

- **This device, in Settings.** The name this phone claims when it pairs is the name the server
  lists it under, and nothing in the app showed it or could change it: two phones of the same
  model paired from here were indistinguishable in the server's paired devices list, and neither
  could be named. Settings now has a This device section with the current name and a Rename
  button that opens a dialog and writes the same value the pairing claim reads.

## What this release proves

- **The name is on the screen.** `ScreenSmokeTest.settingsShowsTheDeviceName` sets the name, then
  finds it on the Settings screen and asserts it is displayed; the old screen had no such row at
  all. The frame from the same run shows the This device heading, the Device name row with its
  hint, the Rename button, and `sdk_gphone64_x86_64` under them.
- **Nothing else moved.** The phone frames, the dark frames, the large-text frames, the rail at
  200% text with its label-fit check, the pair probe and the text sweep all run as they did in
  alpha.28, and the dump-attribution check runs before any capture.

## What the gate measured

- `TEXT SWEEP checked=75 skipped=0 failed=0 unreached=0`
- `CAPTURES verified=52 unverified=none`
- `FRAMES expected=79 missing=0`, `UNIT TESTS PASSED`, 23 instrumented tests started.
- Run: https://github.com/74mdi/kokofiles/actions/runs/52814872557

## What is not tested

- **The rename dialog itself was not driven.** The frame and the test prove the name is shown;
  nothing taps Rename, types a name and checks that the server sees the new one. The write path
  is the same pref the pairing claim already reads, and that is an argument, not a measurement.
- **No PDF, video or audio preview.** Those files still open the facts sheet.
- **The list's remembered sort and list/grid choice is parked and unproven.** It exists on a
  branch, but every run of that batch has failed in the harness before reaching the step, so
  nothing about it is proven either way and it is not in this build.
- **The rail at text scales between 100% and 200% was not captured**, and neither was the rail on
  a real tablet panel.
- **The dark theme was captured on Files and Webhooks only**, not on every screen.
