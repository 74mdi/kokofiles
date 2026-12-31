# KFiles 0.1.0-alpha.31

A PDF opens, and shows its pages.

## What changed

- **A PDF opens in the viewer instead of the facts sheet.** The platform's own renderer draws each
  page into a bitmap at the window's width, so a page is sharp on a wide window and not wasteful on
  a phone. The document is copied to the cache for as long as it is open, and the copy and the
  renderer are closed when the viewer goes away.
- **Pages turn.** A page counter ("Page 1 of 2") with previous and next, shown only when there is
  more than one page. A pager for a single page is noise.
- **The wait says what it is doing.** "Opening <file>..." while the file arrives, "Drawing page 1 of
  300..." once the renderer has the document and knows how many pages it has, "Page 1 of 2 is taking
  too long to draw. It may still arrive." if the page has not landed in ten seconds, and "page 1 of
  2 could not be drawn." if drawing fails. Each offers Try again. No spinner without words.
- **A file that is not a PDF says so** rather than showing an empty screen. An image that decodes
  into nothing visible says that in its own words ("there is nothing visible in it") instead of
  drawing a blank page with its name above it, and "could not decode it" is kept for a decoder that
  actually refused. A file cut short that still decodes into a picture is drawn as far as it goes.
  The nothing-visible test reads sixty-four pixels on a grid, so a small opaque detail on a large
  transparent image can be missed and the screen will say there is nothing visible: a fair trade
  against a blank page, and the limit is stated here so it is not later read as a decoder bug.
- **A selection's actions cannot scroll away.** Checking a file and scrolling used to take Share,
  Move to and Delete off the top of the screen: the bar was pinned as a list item, and it turned
  out not to survive a scroll (a dump with the row checked and no bar in the tree at all). The bar
  now sits above the list instead of inside it, so it stays where the actions are needed.
- **Lint now looks at format strings**, and the instrumented workflow runs it before booting an
  emulator: StringFormatInvalid, StringFormatCount and StringFormatMatches are errors.

## What this release proves

- **A two-page PDF draws, and the pager works.** Frames `file-pdf-preview` and `file-pdf-page-2`
  from the run named below, each checked for ink in the page area rather than for the existence of
  a picture, and each read by eye before the tag.
- **A 300-page, 6.8 MB document opens and draws page one**, and says it is opening while it works.
  A 27 MB document gives the wait long enough to be read: the run finds "Opening big-doc.pdf..." in
  a dump and keeps the frame taken at that moment, which by then shows the sentence that follows it,
  "Drawing page 1 of 30...". A screencap lags a dump by a few hundred milliseconds, so the pair is
  the evidence, not the frame alone.
- **A file that is not a PDF is refused in a sentence**, grepped from the dump.
- **What the viewer costs is measured, not claimed.** Twenty page turns on the 300-page document,
  then three times in and out of the viewer, each with the app's total PSS before and after. The
  numbers are printed in the run log as PDF MEMORY lines. They are numbers, not a verdict: this
  release draws no conclusion from their size.
- **Nothing else moved.** The phone frames, dark frames, large-text frames, the rail at 200% text,
  the pair probe and the text sweep run as they did in alpha.30. The one screen whose layout changed
  on purpose is the Files list with a row checked: the bar moved from under the header to the top
  of the screen, and its two frames are captured in both designs at 100% and 200% text.

## What the gate measured

The instrumented run on this commit printed the lines below, and the release page carries them
exactly as the gate printed them: the frame count and what was missing, the text sweep, the capture
verdict, the unit tests, and the two PDF MEMORY readings.

## What is not tested

- **No physical phone.** Every run behind this was on an emulator.
- **A PDF with an unusual content stream.** The renderer is the platform's; a document it cannot
  draw is handled with a sentence, not with a fallback renderer.
- **The memory numbers are not judged.** The run prints them and this release does not draw a
  conclusion from them.
- **The list's remembered sort and list/grid choice is still blocked, not proven**: the app process
  disappears at the Files view-mode step on the emulator, so it is not in this build.
- **The rail at text scales between 100% and 200% was not captured**, and neither was the rail on a
  real tablet panel.
- **The dark theme was captured on Files and Webhooks only**, not on every screen.
