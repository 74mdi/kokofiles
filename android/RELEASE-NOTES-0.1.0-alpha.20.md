# KFiles 0.1.0-alpha.20

alpha.19 answered the acceptance list. This one rebuilds the gate that publishes the
Android evidence, because the gate was the weakest thing we had: it opened 14 screens at
one text scale, so a screen it had never opened could clip its own words and no run would
say so. It now checks 47 screens at two text scales in both designs, and it fails on what
it finds instead of waiting for a person to notice.

This build is the commit that carries this note. The two green captures behind it are run
49423267703 (the two harness faults fixed) and run 49428591113 (the third batch of
screens). Both are on main.

## What the gate covers now

- **47 screens at 200% text, in both designs**, plus every screenshot it takes at the
  ordinary scale. The last run of this tree: `TEXT SWEEP checked=47 skipped=0 failed=0`,
  `CAPTURES verified=29 unverified=none`, `TEST GATE PASSED`.
- **Three checks on each screen.** Rectangles from the accessibility dump catch a node
  that leaves the screen, two labels drawn on top of each other, and a label that is the
  start of one the screen is known to carry. Every shared text component also reports its
  own layout overflow, because the dump reports the string Compose was given and not the
  string it drew: a bar reading "Conne…" is still "Connect" in the dump. And a capture
  fails if the screen it meant to photograph is not the screen on screen.
- **The screens this pass added.** The new folder sheet, the sort sheet, the share sheet
  and the selection bar, then the storage row inside Settings, a file's details, and an
  empty folder made during the run. The empty folder is the one that mattered: our own
  layout defects have been in empty states, and the only empty screen the gate had was
  photographed before the server was seeded, so it was the one state no run had ever
  checked at a large scale.
- **Every screenshot is rectangle-checked**, not only the 200% sweep. A clipped word at
  the ordinary text scale used to be photographed and never checked.
- **A wrong pairing code is typed and photographed**, and the run fails unless the screen
  says what went wrong.

## A check that cannot fail is not a check

This pass added the rules that let the gate go red on its own evidence: an unverified
screenshot fails the run, a proof that never ran fails the run, the perf numbers are
refused unless the list really held 1,000 rows, a failed share upload fails the run, an
empty accessibility dump is a failure and not a clean screen, a screen that scrolls
sideways fails the run that measured it, and the capture now runs on every push to main
that touches the app, so a broken screen cannot sit on main until the next release.

Eight times in this pass the gate went red and the fault was in the gate, not the app.
Each is its own commit, because a check nobody can trust is worse than no check:

1. a per-screen requirement that was not quoted, so the shell split it into single words;
2. a rule that required labels the screen never carries;
3. a wrapped heading read as a clipped label;
4. an icon-only button whose accessibility label was taken for a drawn label;
5. "Share" read as the start of "Shares";
6. the pairing field's hint text taken for the wrong-code message;
7. the cap notice's row count taken from a page that stops at 2,000 rows, so it read 798
   of a real 2,206;
8. a screen that failed once, was retried and captured, and was still reported missing.

The last two are fixed in this build, and the run after them is green.

**A ninth fault, and a defect it was hiding.** Two of the three screens the last batch
added did not open in the run that carried them: the sweep printed `could not open a
file's details` and `could not create the empty folder`, and the run still passed, because
a sweep step that cannot open its screen prints a line and does not fail the build.

The first is the harness. At 200% text a file row draws its name elided, so the node says
`budget-2….csv` and the sweep's search for the whole name found nothing. The whole name is
still on the row, in its accessibility descriptions, which is where the next pass looks.

The second is the app, and it is the more useful of the two. At 200% text the new folder
sheet's name field takes the whole dialog, so its Create and Cancel buttons are below the
bottom of the screen: at that text scale the sheet cannot be used at all. The picture from
that run shows the title, the field label, the field, and nothing to press. The rectangle
check passed it because no text left the screen; the buttons were never drawn. It is not
fixed in this build, and this note does not claim the empty folder is checked at 200%.
Fixing the sheet is the next pass's work, and so is the rule that makes a sweep step that
cannot reach its screen fail the run instead of printing a line.

## Found by the wider gate, fixed here

- **Every fixed height that holds text is a minimum.** A control could hold its own words
  at 100% and clip them at 200%; the sweep found the ones that did, and they take
  `heightIn` now instead of a fixed height.
- **The design picker's specimen grows with its content** instead of clipping to a 1.0
  height, which drew the Upload button over the sample's metadata at 200% text.

The desktop client also changed in this range: its sheets keep 16 px of window on every
side, the Files table and toolbar fit a 320 px window, a row is as tall as its lines, a
sheet's body scrolls so its buttons stay on screen, and the pairing code is set at a size
the narrow card holds. Those are the desktop stream's own commits and its own layout
tests; this note does not restate their numbers.

## What was measured, and what was not

Measured by running the thing and reading the result:

- The two green captures this build rests on, and the lines above, come from the run logs
  rather than from a person looking at a screenshot.
- The perf list held the 1,000 rows it claims: `perf seeding pass 1: the list holds 1000
  of 1000`, and the app could list 1,000 of them. The cap step then added 1,200 more and
  the server reported 2,206 files in the folder, which is what the cap notice needs.
- The 1,000-item scroll, as the app recorded it: 52 frames rendered, 46 of them janky
  (88.46%), 50th percentile 105 ms, 90th and 95th 150 ms, 99th 200 ms. That is the
  emulator's software renderer, which cannot judge a phone's frame rate. The gate's claim
  at that step is narrower: that the numbers describe a real 1,000-row list and not four
  files. What would settle the scroll budget is a measurement on the owner's own phone,
  which is his to run. Nothing here simulates it.
- The capture runs on a GitHub-hosted runner on every push to main that touches the app,
  with KVM available; the first push-triggered run was green.

Not measured, and not claimed here:

- **A real camera scan.** The payload path is tested with a QR encoded to a frame; a phone
  in hand is the only thing that can prove the camera, and that acceptance row stays open
  until he runs it.
- **A file's details and an empty folder at 200% text.** See the fault above: the first
  is a search that looked for a name the app draws elided, the second is a sheet with no
  reachable buttons at that scale.
- **The haptics and the tab transition.** Neither can be photographed.
- **A frame rate on a phone.** See the scroll numbers above.
