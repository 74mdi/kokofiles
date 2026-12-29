# KFiles 0.1.0-alpha.25

The rail a tablet sees and the dark theme are both photographed and measured now, which is the
whole of this release: nothing in the app changed.

## What this release proves

- **The rail at 720dp.** The app draws a left rail instead of a bottom bar at 600dp and wider,
  and every frame this harness had ever taken was a phone frame, so the first thing a tablet
  sees had never been looked at. The run sets the panel to 720dp, captures Files, Webhooks and
  Settings, and asserts on two of them that the six destinations are one narrow column at the
  left, in the site's order, top to bottom. A check for that had to exist first:
  `scripts/android-nav-shape.py` tells the two shapes apart by where the labels sit, because
  both carry the same six words, and its own test proves it both ways on three dumps.
- **The dark theme.** The app has carried it since the first build and no run had ever
  photographed it. The run switches the Theme row to Dark and measures mean luma where a light
  screen reads 248: `files-dark` reads 23 and `webhooks-dark` 19. Then it switches back to
  System and requires a light frame, so a theme left on is a red run rather than a surprise for
  whoever runs next.
- **The luma measurement itself.** `android-frame-check.py` gained it, and its selftest reads a
  dark picture and a light one back as 14 and 245 before any frame is measured with it.

## What the gate measured

- `TEXT SWEEP checked=72 skipped=0 failed=0 unreached=0 not-in-front=0`
- `CAPTURES verified=51`
- `FRAMES expected=76 missing=0`, `UNIT TESTS PASSED`.
- Run: https://github.com/74mdi/kokofiles/actions/runs/52492212186

## Also fixed in the gate

- **The rail check failed a real rail on its first run.** Run 52483929455 came back red on my
  own new check: it demanded that the six rail labels span a quarter of the window's height,
  and the app packs them at the top - y=188 to y=608 of a 2400px window, which is a rail and
  was called a failure. A check a good frame cannot pass is not a check. What makes a rail is
  one narrow column at the left in the site's order, top to bottom, and what makes a bar is one
  row at the bottom in the same order; both are asserted now, and the dumps that run kept are
  the proof: the three real rail dumps pass, the phone dump fails as a rail and passes as a bar.

## What is not tested

- **The rail at 200% text was not captured.** The rail was photographed at the normal text
  scale only.
- **Pinch zoom has still not been pinched on a phone.**
- **No PDF, video or audio preview.** Those files still open the facts sheet.
- **The dark theme was captured on Files and Webhooks only**, not on every screen.
