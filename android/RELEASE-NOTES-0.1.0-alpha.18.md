# KFiles 0.1.0-alpha.18

Everything since alpha.17: the rest of the design audit on the phone, the server, web
and desktop work that landed alongside it, and three harness fixes that decide whether
the numbers below mean anything. What was looked at on a device and what was only
compiled is stated at the end, in the same place alpha.16 put it.

## Fixed on the phone

- **Back follows the bar.** Pressing system back on a primary tab returns to Files, and
  on Webhooks or Backups it returns to Settings, which is where those two are reached
  from. Before this, back from Trash went to Settings, a screen the bar does not say you
  came from. The app also opts into Android 13's predictive back
  (`enableOnBackInvokedCallback`), so the gesture can show the destination under the
  finger instead of guessing.
- **The app answers in the hand.** A button that moves something to the trash, a
  settings switch and a finished upload each give a haptic. The destructive one uses the
  long-press pattern: this Compose version has no reject constant, and the compiler said
  so rather than the release notes claiming otherwise.
- **One name for the destructive action.** The selection bar said "Trash" while the row
  action said "Move to trash" for the same thing. Both say "Move to trash" now. The
  count was already a plural, so no "(s)" remains.
- **The design picker shows the designs.** Each card in Settings draws a specimen under
  its blurb: a sample row, a filled button and a badge, drawn with that design's own
  tokens, so the Ink card is Ink's type and radii even while the app wears Trove.
  Nothing in the specimen is pressable.
- **The muted grey is darker in the light palettes.** The generated `Neutrals.kt` was
  regenerated from `server/src/design.ts` after the muted token moved. Muted text on the
  light backgrounds went from 4.54-4.63:1 to 7.24-7.49:1 against a 4.5:1 floor for small
  text; the dark palettes and every other colour are unchanged.
- **Spacing is a scale, not a set of literals.** `space1` to `space6` live on
  `KFilesTokens` and the screens and the kit read them. On the Files list this changed
  no pixel, which is the point: the same spacing, from one place.
- **Motion has one home, and a tab change moves.** The durations live in `KfMotion`, and
  switching tabs slides the content in the direction the bar runs instead of cutting.
- **A header subtitle stops shouting when the text is large.** At 1.3x and above the
  tracked capitals come off, so "LINKS ANYONE CAN OPEN, WITH OPTIONAL EXPIRY AND
  PASSWORD" stops taking five lines and pushing the first row off the screen.
- **A pinned folder is drawn once.** It appeared as a card and again as a row under it.
- **The crumb trail names its root and shows one level down.** A deep path keeps its
  ends instead of trailing off.
- **The password badge has its own column on a share row,** so the URL stops truncating
  to make room for it.
- **The drop zone at the root says where a file goes** instead of ending in a slash.
- **The empty Shares screen offers New link where the eye is,** and the unused empty
  note is gone.
- **Pairing restarts the app once** when the emulator has lost it, instead of failing the
  whole run.

## Server, web and desktop, from the same period

- The muted grey in both web designs is dark enough to read, and the phone's tab labels
  come from the same names.
- At 200% zoom the web client reflows instead of running off the edge.
- A sentence is set as a sentence, and the mono label is a label again.
- The web selection bar's actions match what is selected, and Trash works on folders.
- The desktop client shows work in progress against a slow server, and a failed list load
  is a state rather than a flash of empty folder.
- The sort keys are shown instead of cycled.
- An empty search is told apart from an empty folder, and an empty state uses the height
  it is given.
- Errors say what failed in words a person reads.

## What was measured, and what was not

Measured on the emulator, by looking at the screen and at the pixels:

- **Back, three ways.** The capture opens Trash, Settings and Webhooks, presses system
  back and reads the screen that comes back: back from Trash and from Settings show the
  Files screen, back from Webhooks shows Settings with its Design heading. Three PASS
  lines and three screenshots, on a run whose smoke suite was 16 tests, 0 failures.
- **The design specimens,** in both cards, at normal text size.
- **Spacing:** the Files list is pixel-identical between two captures taken either side
  of the spacing sweep apart from the status-bar clock, and the Trove Files layout is
  unchanged.
- **The muted grey's contrast,** computed on the token pairs rather than judged by eye.

Not measured, and not claimed:

- **The haptics.** An emulator cannot feel them; they are compiled and nothing more until
  the build is on a phone.
- **The predictive-back preview.** The flag is in and the compile is green; the gesture
  preview itself has not been photographed.
- **The tab transition.** A still frame cannot show a transition; motion stays
  compile-only until it is on a phone.
- **"Move to trash" in the selection bar at 200% text.** The label changed and it
  compiles; no capture has photographed that bar since, and it is the one place where a
  longer label sits next to "Move to".
