# KFiles 0.1.0-alpha.24

The app's bar is the site's bar: six destinations, in the site's order, and Back follows it.

## What changed

- **Webhooks is in the bar.** The site's nav has had a Webhooks entry while the app reached
  it from Settings, and the comment that explained the gap asserted the site kept it behind
  Settings. It is in the bar now, in the site's order, with the glyph the app had ported from
  the site's icon set and never used.
- **Back follows the bar.** A primary tab returns to Files, which is where the app opens.
  Backups, the one destination the site does not have, still returns to Settings. Before this,
  Back from Webhooks went to Settings, because that is where Webhooks used to be reached from.
- **Settings stops offering Webhooks.** The row that opened it from Settings was the other
  half of the old arrangement. With Webhooks in the bar and Back from it going to Files, a row
  in Settings leads somewhere Back does not return from, and the site has no such row.
- **Six labels stay whole.** The cap that keeps a bar label on one line drops from 1.3x to
  1.15x when there are six destinations, because a sixth item gets a sixth of the width: at
  360dp that is 56dp a label, and "Webhooks" at 1.3x is about 60dp. The app grew "Conne…" and
  "Settin…" the last time a bar label was left to the text scale.

## What the gate measured

- `TEXT SWEEP checked=66 skipped=0 failed=0 unreached=0 not-in-front=0`
- `CAPTURES verified=45`
- `FRAMES expected=70 missing=0`, `UNIT TESTS PASSED`.
- Run: https://github.com/74mdi/kokofiles/actions/runs/52473633177

Four Back probes pass, one per rule: from Trash and from Settings to Files, from Webhooks to
Files (it asserted Settings before this build), and from Backups to Settings. The bar was
looked at at 1.0 and at 200% text: six whole labels, no ellipsis, at both.

## Also added to the gate

- **`scripts/nav-parity.py`, and its own workflow.** It reads the app's bar out of `App.kt` and
  the site's out of `web/src/main.ts`, prints both, and refuses when they differ in membership
  or in order. A deliberate difference has to be written in `scripts/nav-exceptions.json` with
  a reason; an entry without one is refused too, and a declared exception is printed on the
  green line so the difference stays visible. It was red on this tree before the fix
  (`web (6): ... webhooks ...` against `app (5)`), it catches a reordered bar, and its first CI
  run is green on the push that carries both the check and the fix.

## What is not tested

- **The wide layout's rail with six destinations was not captured in this run.** The rail only
  appears at 600dp and wider, and the evidence run drives a phone-sized window.
- **Pinch zoom has still not been pinched on a phone.**
- **No PDF, video or audio preview.** Those files still open the facts sheet.
- **The dark theme was not captured in this run.**
