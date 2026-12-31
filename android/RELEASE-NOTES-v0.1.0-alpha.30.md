# KFiles 0.1.0-alpha.30

A link that needs a password says so.

## What changed

- **The badge says what it means.** A protected share carried a badge reading "password", which
  does not say whether the link needs one or the row is offering one: the person reading the list
  had to open the sheet to find out. It reads "needs password" now.
- **The instrumented suite stops failing on a row it never scrolled to.** `filesShowTheServersSizes`
  waited for a row the Files screen's compose cap had left out - the screen says so itself,
  "Showing the first 2008 of 2220 items. Move some into folders to see the rest." - and failed
  twice while the app was right. It waits for the list and scrolls to the row, as the second
  assertion in the same test already did.

## What this release proves

- **The phrase is on the screen, and the run fails without it.** The Shares sweep now requires
  "needs password" on the Shares screen; the frame from the same run shows the badge beside the
  protected link. The check is proven red against the previous run's dump, which carries
  `text="password"` and nothing like it.
- **Nothing else moved.** The phone frames, the dark frames, the large-text frames, the rail at
  200% text with its label-fit check, the pair probe and the text sweep all run as they did in
  alpha.29, and the dump-attribution check runs before any capture.

## What the gate measured

- `TEXT SWEEP checked=75 skipped=0 failed=0 unreached=0`
- `CAPTURES verified=52 unverified=none`
- `FRAMES expected=79 missing=0`, `UNIT TESTS PASSED`, 23 instrumented tests started.
- Run: https://github.com/74mdi/kokofiles/actions/runs/52868346343

## What is not tested

- **Nothing was tapped on the badge.** It is a status, not a control, and the run proves it is
  drawn and named, not that opening that link asks for the password.
- **No PDF, video or audio preview.** Those files still open the facts sheet.
- **The list's remembered sort and list/grid choice is blocked, not proven.** It exists on a
  branch, but the app process disappears at the Files view-mode step on the emulator (process
  gone, empty crash buffer, 4 GB with about 940 MB free, and the kernel log is not readable on
  that image), so nothing about it is proven either way and it is not in this build.
- **The rail at text scales between 100% and 200% was not captured**, and neither was the rail on
  a real tablet panel.
- **The dark theme was captured on Files and Webhooks only**, not on every screen.
