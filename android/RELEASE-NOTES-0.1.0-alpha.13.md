# KFiles 0.1.0-alpha.13

Everything since alpha.12. The web client and the server changed most; the phone
changed in three places and one of them is visible on every row.

## Both clients

- **The phone row says the same thing as the site.** Files rows read "57 MB · 24m"
  on one line. The site used to wrap with "ago" alone underneath and the app clipped
  it; both now print the short age, with the absolute time in the tooltip on the web
  and in the file details on the phone.
- **A share link says whether it has a password.** The API knew and neither client
  showed it, so a protected link and an open one looked identical.

## Web

- **Settings shows what is set.** The chosen Theme, Neutral scale and Density are
  filled. The markup had carried `aria-pressed` since the page was written and no
  rule ever drew it. Accent is one operable control with its label, its value and a
  picker, instead of a bare black square.
- **The Settings icon is a gear**, not a sunburst, and the phone bar marks the tab
  you are on.
- **A design is data.** The client reads `/api/design.json` before it paints and
  wears those tokens: colours, three font stacks, radii, motion, row metrics.
  Structural rules belong to a sheet the design names for itself, so a design made
  only of tokens renders with no code change at all. Settings lists whatever designs
  the server sends, with each one's own name and description.
- Trove's cards use its own radius tokens (10px, against Ink's 6px) instead of a
  hardcoded square corner that contradicted its own description.

## Server

- FTP passive ports default to **30000-30100**, below the ephemeral ranges on Linux
  and Windows, and the window is a preference rather than a limit: if every port in
  it is busy the server moves to the next window of the same size and logs one line.
- `bun run bench` judges the idle memory budget on the median of five boots and
  prints every sample, because one boot cannot resolve a megabyte.

## Build

- The repository has a **Gradle wrapper**. `./gradlew assembleRelease` is the command
  the spec names and CI now builds through it, so it is the command that actually
  runs.

## Tests

- An instrumented test drives Files, Trash and Shares against a live server and
  compares what is on screen to figures computed in the test from the byte counts,
  never from the app's own formatter.
- The evidence run reads the JUnit results and fails on a count: fewer than 15 tests
  executed, or anything skipped or failed, is a red run. A run made of skips used to
  exit zero.

## Known

- The idle memory budget is 40 MB and the server sits at about 42-43 MB on a 1 vCPU
  box, with a measured runtime floor of 28.5 MB and a 3 MB spread between boots of
  the same command. The other four budgets pass with room.
- The Android app does not yet read `/api/design.json`; it still ships its two
  designs. That lands in alpha.14.
