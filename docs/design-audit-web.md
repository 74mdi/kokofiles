# Design audit: KFiles web client

Read-only audit. Nothing in `web/` was changed to produce it. Every screenshot is in
`docs/design-audit-shots-web/`, shot from a local server holding six files (one with a
95-character name, two real JPEGs), three folders, three shares (one password-protected),
one webhook token, one endpoint and one trashed file, signed in as `owner`.

Method: the question set from `android-audit/references/checklist.md` with the Compose
specifics dropped (insets, focus, targets, states, type, contrast), and
`no-ai-design-slop` as the quality gate. Contrast is measured from the rendered pixels,
not from the CSS values: inside each glyph box the darkest pixel is the ink and the
lightest is the paper, so the number is what the screen actually paints. Line references
are to the committed tree at `46e31cc`.

To re-run any number in this document:
`bash scripts/contrast-sweep/run.sh contrast scripts/contrast-sweep/spec-contrast.json /tmp/measure`
prints the contrast table for the same eight page and width combinations, and
`... capture scripts/contrast-sweep/spec-nav.json` or `spec-zoom.json` records the layout
numbers. `scripts/contrast-sweep/README.md` says what each file does.

Severities: **Critical**, **High**, **Medium**, **Polish**. Nothing else.

All shots are the light theme. Dark was not audited (see section 6).

---

## 1. Context

The person is the owner of their own KFiles server, signed in as `owner`, on a phone at
390 px, a tablet at 768 and a desktop at 1440. The primary task is finding a file and
doing something to it: download, preview, share, move, rename, delete. The second is
uploading. Shares, Webhooks, Connect, Trash and Settings are visited weekly or less.

Frequency drives the density question: Files is a many-times-a-day screen and should be
dense, fast and keyboard-complete. Settings is a once-a-month screen and should be
readable rather than compact. The client is hand-rolled DOM with a token layer, so no
framework is doing focus management, hit targets or text scaling for it.

This client is also the reference the Android and desktop clients are supposed to match,
which is why the states and the type scale matter more here than the pixel count.

## 2. Verdict

The visual system holds. The monochrome palette, the hairline rules, the mono numerals,
the 44 px targets and the row rhythm are consistent across all seven screens at all three
widths, and the two designs really are one token layer. Nothing in the layout looks
generated: the table, the sheets and the empty states are specific to a file server.

What is missing is the layer a person relies on when something goes wrong or when they are
not using a mouse. **A keyboard user cannot see where they are on the two most important
controls in the product**, because the focus ring is painted in the colour of the thing it
surrounds and the list's ring is clipped by the card it lives in. **Every confirmation and
every failure in the client is a 2.6-second toast with no record**, so a person who looks
away has no way to know whether the thing happened. And the smallest type on the screen is
the type that carries navigation, at 3.49–4.11:1.

The single highest-leverage change: make focus visible and make failures persistent. Both
are small, both are in the same two files (`web/src/app.css`, `web/src/ui.ts`), and both
fix the class of problem the rest of the audit is a variation on.

## 3. Component by component

Three columns: what the tokens and the spec say it should be, what the code does, and what
the screen draws.

### Focus ring (`:focus-visible`)

| Should be | Code | Screen draws |
| --- | --- | --- |
| A ring that is never the colour of the thing it surrounds, visible on a filled button, a segmented control and a row | `app.css:252`: `outline: var(--kf-focus-width) solid var(--kf-focus, var(--kf-fg))`, offset 2 px; `--kf-focus` is set from the design's `focus` token, which is `#1C1917` in Ink light, the same value as `accent` | On a filled control the ring and the fill are the same pixels. On a row the ring is clipped to a hairline at the top and bottom edges. `files-focus-upload-1440.png`, `files-focus-row-1440.png`, `settings-focus-segment-1440.png` |

### Primary button

| Should be | Code | Screen draws |
| --- | --- | --- |
| Filled with accent, label in `accent_fg`, 34 px tall, 12 px padding | `app.css:303-311` | Correct. Filled `#1C1917` on `#FAFAF9`, 16.7:1. The 44 px height at 390 comes from the phone rule, not the base rule |

### Segmented control (`aria-pressed`)

| Should be | Code | Screen draws |
| --- | --- | --- |
| The set value filled, the others outlined, and focus visible on either | `app.css:313`: `.kf-btn[aria-pressed="true"]` fills with accent | The value is unmistakable when not focused. When focused, the ring is the same colour as the fill: 1.00:1 |

### File row

| Should be | Code | Screen draws |
| --- | --- | --- |
| 44–46 px tall, checkbox, glyph, name, size, modified, actions; keyboard openable | `views/files.ts:155-195`: `role="row"`, `tabindex="0"`, Enter and Space open details, ring from the global rule | Geometry correct at all three widths. Focus ring clipped by `.kf-card overflow-hidden` at `views/files.ts:247`, so only a 2 px line along the top and bottom edges is painted, which reads as a divider between rows |

### Page header and subtitle

| Should be | Code | Screen draws |
| --- | --- | --- |
| Display title 24 px, one short subtitle | `views/*.ts`: `h1` plus `.kf-label` subtitle | Title correct. The subtitle is a full sentence set in label typography (uppercase, 0.08 em tracking, 11 px mono), so on a phone it wraps to two or three lines and shouts the least important text on the screen. `webhooks-390.png`, `shares-390.png` |

### Selection bar

| Should be | Code | Screen draws |
| --- | --- | --- |
| Appears when something is selected, says what is selected, offers the actions that apply | `views/files.ts:135-153` | Appears correctly and counts correctly. At 390 it wraps: Share and Move to… on one line, Trash alone below, pushing the list down about 90 px. Share does nothing at all when only folders are selected (`views/files.ts:448-450`). `files-selected-390.png` |

### Drop zone

| Should be | Code | Screen draws |
| --- | --- | --- |
| A drop target where dragging exists | `views/files.ts:277-280`: always rendered, full width, dashed | ~100 px on every Files screen, including phones where nothing can be dropped, carrying implementation copy: "4 MiB chunks, sha256 per chunk, resumes after a reload" |

### Bottom navigation

| Should be | Code | Screen draws |
| --- | --- | --- |
| Six destinations, 44 px targets, labels legible, clear of the home indicator | `main.ts:mobileNav()`: `fixed bottom-0`, `py-2`, 10 px labels, no `env(safe-area-inset-bottom)` although `index.html` sets `viewport-fit=cover` | Targets pass (the repo's own a11y gate measures 0 under 44 px). Labels measure 3.49:1 on the current item and 3.99–4.11:1 on the others. The row sits flush against the bottom edge |

## 4. Findings by severity

Each finding is listed once. Where it repeats across screens the count is in the finding,
not in a second entry.

### Critical

**C1. A keyboard user cannot see focus on the two controls they need most.**
Two mechanisms, one outcome.
*Filled controls:* `app.css:252` draws the ring with `--kf-focus`, and in both designs
`focus` is the same colour as `accent`, which is what fills the primary button and the
`aria-pressed` segmented controls. Measured from the rendered pixels on
`files-focus-upload-1440.png`: ring `rgb(28,25,23)`, fill `rgb(28,25,23)`, **1.00:1**. The
same on `settings-focus-segment-1440.png`. The 2 px `outline-offset` leaves a hairline of
page colour between them, so the ring is not literally invisible, but it carries no colour
signal of its own: it reads as a doubled edge, not as focus, and it disappears the moment
anything behind it is also ink.
*Rows:* the file list lives inside `.kf-card overflow-hidden` (`views/files.ts:247`), so
the outline that extends outside the row's box is clipped. A pixel scan across
`files-focus-row-1440.png` at the row's left edge finds the card border and no ring; the
only ring pixels are a 2 px line along the top and bottom edges, which reads as a rule
between rows rather than as focus.
A person tabbing through Files therefore gets one faint hairline somewhere in a list of
eight rows, and no indication at all on Upload.

**Fixed** in `web: focus is two tones, so it cannot be the colour of what it surrounds`.
The ring is now drawn in two bands: a hair of `--kf-bg`, then a hair of `--kf-focus`. On a
filled control the paper band sits between the fill and the ring, so the ring never shares
an edge with the colour it would otherwise disappear into; on a row the same two bands are
drawn inset, because an inset ring cannot be clipped by `.kf-card overflow-hidden`. All
four surfaces, with the pixel run across each edge, are in
`design-audit-shots-web/focus-proof.png`: filled primary, pressed segmented control, list
row and navigation item all read `paper → ink → paper → fill`.

**C2. Every confirmation and every failure exists only as a 2.6-second toast.**
`ui.ts:133-146` shows one line for 2600 ms and keeps no record. These all live there and
nowhere else: "Folder created", "Moved to trash", "Folder moved to trash", "Link copied",
"Link created and copied", "Link revoked", "Trash emptied", "Device revoked",
"Moved 3 file(s)", "Backup download started", and the failure path of rename, folder
creation, move, share creation, endpoint creation and token creation. Settings save
instantly with no save button and no confirmation beyond the control redrawing, so a
person cannot tell a saved change from a failed one. The upload panel is the one surface
with a persistent row, and its "Clear done" button removes the only evidence that a
transfer failed. Reload, or look away, and the answer is gone.

**Fixed** in `web: a failure stays in the page until it is dismissed or retried`. There is
now a notices region at the top of the content column, drawn in the page and not over it,
fed by `notify()` / `failureNotice()` in `ui.ts`. A failure stays until it is dismissed or
retried and carries the server's own sentence plus its error code; a confirmation leaves
after six seconds. The upload panel's row is the shape it reuses: one row, the state line
in mono, the reason under it. Two things make it cover the whole client rather than the
handful of call sites I edited: every `catch` that used to `toast()` now calls
`failureNotice()`, and a single `unhandledrejection` listener turns any handler that
awaited a failed request into a notice, which is what the settings saves, the trash
restore, the share revoke and the device revoke were doing silently.
`design-audit-shots-web/notice-390.png`.

### High

**H1. Body text is below 4.5:1 on every screen, at both widths.**
Measured ink-against-paper inside the glyph box, 100 % zoom, 24 pages, 876 elements
sampled, 129 under 4.5:1. The worst of each distinct case:
3.49:1 the current bottom-nav label (10 px), 3.99–4.11:1 the other five;
3.68:1 the breadcrumb slash on Files (13 px); 4.40:1 the table headers and the `koko`
workspace label (11 px); 4.40:1 "folder" in the size column (12 px); 4.42:1 a webhook URL
(11 px); 4.59:1 the sign-in and share-page subtitles (11 px). Antialiasing means a 10 px
stroke never reaches the token's full ink, so these are the numbers a person actually
sees; the token pair (`muted` `#78716C` on `#FAFAF9`) is only 4.4:1 to begin with.

**Fixed** in `web: the muted grey is dark enough to read, and the phone tabs are named`.
Two changes. The `muted` token drops one step in every light theme, in `server/src/design.ts`
so all four themes and every client that reads the token move together: stone `#78716C` →
`#57534E`, zinc `#71717A` → `#52525B`, neutral `#737373` → `#525252`, slate `#64748B` →
`#475569`. The 600 step is the one the Trove theme already used, so this is the light
themes agreeing rather than a new palette, and no colour was added. Then the phone labels
go from 10 px to 11 px with the tracking pulled in (`-0.01em`), which is what stops the
antialiasing from eating the last of the contrast.

Measured with the same rendered-pixel method, same pages, before and after
(`scripts/contrast-sweep/`, which is how to re-run it):

| page | before | after |
| --- | --- | --- |
| files 390 | 6 of 26 under 4.5, worst 3.49 | 0 of 26, worst 5.37 |
| settings 390 | 5 of 34, worst 3.49 | 0 of 53, worst 7.30 |
| files 1440 | 8 of 47, worst 3.68 | 0 of 47, worst 5.37 |
| settings 1440 | 1 of 60, worst 4.40 | 0 of 74, worst 6.57 |
| shares 390 | 5 of 19, worst 3.49 | 0 of 19, worst 6.97 |
| webhooks 390 | 6 of 20, worst 3.49 | 0 of 20, worst 6.57 |
| trash 390 | 5 of 14, worst 3.49 | 0 of 14, worst 7.30 |
| files 195 (390 at 200 %) | 0 of 10 | 0 of 14, worst 7.30 |

Nothing on those pages is under 4.5:1 any more. The remaining 5.37 is the breadcrumb slash
on Files, which is P1 and goes away with it. `nav-195-before-after.png` is the phone bar
at a 195 CSS px layout before and after; `nav-390-before-after.png` is the same bar at
390 px, where the labels stay and get bigger.

**H2. The subtitle is a sentence in label typography.**
`.kf-label` is uppercase, 0.08 em tracking, 11 px mono. It is the right treatment for
"NAME", "SIZE", "MODIFIED". It is the wrong treatment for "Bots upload with a token. Every
event can notify a bot.", which at 390 px takes two lines directly under the heading and
is the loudest thing in the top third of the screen. Webhooks and Shares both do this;
Files and Trash keep it to one short line. `webhooks-390.png`, `shares-390.png`.

**Fixed** in `web: a sentence is set as a sentence`. `.kf-subtitle` is 13 px, sentence
case, no tracking, muted, capped at 62 characters so it does not run the width of a
desktop column. Every page subtitle uses it: Webhooks, Shares, Connect, Settings, Trash,
and the sign-in tagline, plus the storage note under the stat grid, which was a full
sentence in caps. `.kf-label` is now only used for labels: table headers, field labels,
"1 selected", "Storage", "Design". At 390 the Webhooks subtitle is one line instead of
two, and the heading is the largest thing on the screen again.
`design-audit-shots-web/webhooks-390-subtitle.png` against the old
`webhooks-390.png`.

**H3. Share does nothing when only folders are selected.**
`views/files.ts:448-450` builds the id list and returns early when it is empty, and the
filter before it drops every `folder:` id. So: select a folder, press Share, and there is
no sheet, no toast, no message — the button is a no-op.

Measured, not inferred: the harness selects the first row (a folder), presses Share and
counts what appeared — `sheets: 0, notices: 0, toasts: 0`, with the button reporting
`disabled: false`. Move to… on the same selection at least surfaced the server's 400, and
Trash was the same no-op in a different way: it called the batch endpoint with an empty
file list, so it answered 400 and deleted nothing while looking like it should work.

**Fixed** in `web: the selection bar's actions match what is selected, and Trash works on
folders`. With no files in the selection, Share and Move to… are disabled and both point
`aria-describedby` at one visible line: "A folder has no share link and cannot be moved
from here. Trash still works on it." Trash now acts on folders through `trashFolder` as
well as on files through the batch endpoint, so the button does what it says. Measured
after: the same script finds `disabled: true`, `aria-describedby: kf-selection-hint` and
the hint's text, and pressing Trash then confirming takes the folder count from 3 to 2
with one confirmation and no error.
`design-audit-shots-web/share-folder-disabled.png`.

**H4. Nothing limits the reading width at 1440.**
The file table spans 1094 px, so a row's name and its modified time are 700 px apart and
the eye crosses the whole screen to pair them. In Settings a setting's label and its
control are 850 px apart (label at x 236, control at x 1088), which turns a settings list
into a two-column scan with nothing in the middle. `files-1440.png`, `settings-1440.png`.

**Fixed** in `web: settings reads as a form instead of two columns`. The settings page is
capped at a 880 px measure (`.kf-page-measure`), so a label and the control it sets sit
about 660 px apart instead of 850, and the hint text no longer has an empty band between it
and its control. The file table is left at full width on purpose: a table of names, sizes
and times is scanned in columns, and the column headers carry the pairing. Measured at
1440, 768 and 390: nothing under 4.5:1, nothing clipped, no horizontal overflow.

**H5. The drop zone is a desktop affordance on every screen, with implementation copy.**
Always rendered, full width, dashed, about 100 px, on the phone too, where drag and drop
cannot happen. Its second line is a note about chunk size and hashing, which is the
server's business, not the person's. It is also the largest decorative element on the
screen. `files-390.png`, `files-320.png`.

**Fixed** in `web: the drop zone is only drawn where a file can be dropped`. Below 768 px
it is not rendered at all: the drop target is the whole content area, so a phone loses no
function, and the largest decorative element on the screen is gone. Its second line was
`4 MiB chunks, sha256 per chunk, resumes after a reload`, which describes the server's
work; it now says what the person gets, "A large upload carries on where it stopped if the
connection drops." Measured: at 390 the box is not drawn (was 102 px tall, full width); at
768 and 1440 it is 484 px and 1096 px wide with the new line, no overflow at any width.
`files-390.png`, `files-1440.png`.

### Medium

**M1. Two kinds of row in one list offer different affordances.** Folder rows carry
download and trash buttons; file rows carry play, download and an overflow menu. Same
list, same weight, different rules. `files-1440.png`.

**Fixed** in `web: a folder row ends the way a file row ends`. Both rows now finish with
the action you use most and then a menu: a file row keeps play and download and its ⋮, a
folder row keeps download-as-zip and gains a ⋮ in place of the bare trash button. The
menu holds Open, Download as zip and Move to trash, which is what the two loose icons were
doing between them, so nothing was lost and the last element in the list is now the same
kind of thing on every row.

**M2. The bottom navigation ignores the safe area.** `index.html` sets
`viewport-fit=cover` and `main.ts:mobileNav()` puts the bar at `bottom-0` with no
`env(safe-area-inset-bottom)`, so on a phone with a home indicator the six 10 px labels
sit inside the system gesture area.

**Fixed** in `web: the phone bar keeps clear of the home indicator`. The bar carries
`padding-bottom: env(safe-area-inset-bottom)` and the page's bottom padding grows by the
same amount, so on a phone with a home indicator the tabs sit above the gesture area
instead of inside it, and the last row is still reachable. The inset is 0 on a device
without one, so nothing moves there. Visual check only: the emulated phone in this harness
reports no inset, which is the one case that cannot be seen here.

**M3. At 200 % zoom the layout overflows instead of reflowing.** On a 390 px viewport at
200 % (a 195 CSS px layout) the toolbar runs past the right edge, the Upload button, the
file names and the six nav labels are clipped, and a horizontal scrollbar appears. At
320 px and 100 % the same screen reflows correctly, so this is specific to zoom: content
is lost when text is resized, which is what WCAG 1.4.4 asks about.
`files-390-zoom200.png` against `files-320.png`.

**Fixed** in `web: at 200 % zoom the page reflows instead of running off the edge`. The
harness now reports horizontal overflow (`scrollWidth - innerWidth`) and the widest
element on the page, so the number is repeatable rather than a scrollbar seen in a shot.
Before, at a 390 px viewport and 200 % zoom (a 195 CSS px layout): Files **79 px** over,
widest element the header action group ending at 274 px; Shares **18 px** over; Settings
0 px but its six nav labels each ran past their own item into the next one. After: Files,
Shares and Settings all **0 px**, and 1440 at 200 % (720 CSS px) and 390 at 100 % are
still 0. What changed: the page header wraps its title and its actions onto separate lines
instead of sharing one (`views/files.ts`, `shares.ts`, `trash.ts`, `webhooks.ts`), the
Folder/Upload group wraps its own buttons, the search field asks for 120 px instead of
180, and below 360 px the nav drops the words instead of cutting them: six icons, the current
one still marked, each link carrying the full name in `aria-label` and `title`. Measured at
320, 375, 390, 414 and 195 CSS px: 0 px of horizontal overflow, 0 truncated labels, six
labelled links at every width. `zoom200-files.png`, `zoom200-shares.png`,
`nav-195-before-after.png`.

The zoom measurement was then extended from three screens to all seven, which is where the
last of it was hiding. At a 195 CSS px layout, Shares, Webhooks, Trash and Settings were
already clean, and Connect was **99 px over**: a 280 px pairing-code box that could not
shrink, two button groups that would not wrap, and a fingerprint line that is one long
token with colons in it and so could not break. Fixed in `web: a phone layout at 200 %
zoom is 195 px, and four screens still assumed more`: the code box is `max-w-[280px]` with
the code drawn to fit, the fingerprint wraps, and the button groups wrap. All seven screens
now report **0 px** of horizontal overflow at that layout.

A 360 px sweep of the five screens the audit treats as occasional (Webhooks, Shares, Trash,
Connect, Settings) then found one more, and it was a regression from the zoom fix: Connect
kept its QR box and its instructions in a flex row, so once the text column was allowed to
shrink (`min-w-0`, needed at 195 px) it shrank to a 40 px gutter at 360 and the QR collapsed
to an empty box beside it. It is a column until 768 now, with the QR at full width and the
instructions under it. Measured at 360, 195 and 1440: nothing clipped, nothing under 4.5:1,
and the pairing code, its countdown and both buttons all present at every width. The other
four screens were already clean at both widths.

**M4. The selection bar reflows.** At 390 px it becomes two rows and moves the list down
~90 px. The actions now match the selection (H3), so what is left here is the reflow, not
a dead button. `files-selected-390.png`.

**Fixed** in `web: the selection bar floats instead of pushing the list down`. Below 768 px
the bar is fixed above the navigation, and the page grows its bottom padding while a
selection exists so the last row can still be scrolled clear of it. Selecting rows no
longer moves the list by 90 px under the thumb that is tapping them; at 768 and above
nothing changed, because there the bar has a column to sit in.

**M5. The accent control has no verb.** It reads `Custom ▮ design default` — a word, a
swatch and a state, with nothing saying that clicking opens a colour picker or that
"design default" is the reset. `settings-1440.png`.

**Fixed** in `web: the accent control says what it does`. The row is now the state, then a
button that reads "Choose colour" with the swatch inside it, then "Reset to design
default" when a custom colour is set. Every word that used to be a noun is a verb or a
state: what the button does, and what the reset returns to.

**M6. A build-time choice sits in the product's navigation.** The Ink/Trove switcher is
pinned to the bottom of the rail on every screen. It is a design-review affordance in the
chrome a person uses to navigate, and it is the only control in the rail that changes
nothing about the files. `files-1440.png`.

**Fixed** in `web: the design switcher is a setting, not a destination`. The Ink/Trove pair
is gone from the bottom of the rail. It was the only control in the navigation that
changed nothing about the files, and the same choice already has a proper home in Settings
under Design, with a card per design and its description. Nothing was lost: Settings is one
tab away at both widths, and the rail now ends with the storage summary.

### Polish

**Fixed** in `web: the top level is called here, not a slash`, with a correction to the
finding. The slash at the root was not the breadcrumb: the breadcrumb is already hidden
when there is only one crumb (`views/files.ts:42`, `breadcrumbs.length < 2 ? " hidden"`).
It was the drop line's path, `Drop files to upload to /`, which is the 13 px `kf-mono` span
the contrast probe found. At the top level it now reads "Drop files to upload here"; inside
a folder it still names the folder. On a phone the line is gone with the rest of the drop
area (H5).

**P1. Files root shows a breadcrumb of one slash.** At the root the breadcrumb renders a
single "/" at 13 px and 3.68:1. It is the least readable text on the first screen and it
says nothing. `files-390.png`.

**P2. The empty-folder copy offers a webhook as a way to fill the folder.** "Upload files
or create a webhook for your bots" — a webhook is a way for a bot to fill it, not
something this screen does, and it is offered as an equal alternative to the primary
action.

**Fixed** in `web: an empty folder offers what this screen does`. The line was "Upload
files or create a webhook for your bots", which offered a bot's job as an equal
alternative to the primary action on a screen that cannot create a webhook. It now reads
"Upload a file to fill it. Bots can fill it too, from Webhooks." and the Upload button
stays the only action.

One more thing came out of checking the destructive treatment for consistency: a file's
menu had Preview, Download, Copy link and Share link but no way to trash the file, while
the folder menu added in M1 does. A file could only be trashed by selecting it first. The
file menu now ends with **Move to trash** in the same tone, so the two menus that look the
same act the same.

## 5. What is already good

- **Hit targets.** At 390 px every interactive element is at least 44 px on the short
  side, including the 13 px checkbox, because the label around it is the target. That is
  measured by `scripts/a11y-audit.sh`, not assumed, and it passes.
- **Tabular numerals, right-aligned sizes, absolute time on hover.** The table does the
  three things that make a file list scannable, and the relative time has the exact time
  behind it.
- **The sheet.** Focus moves in, Tab cycles inside, Escape closes, focus returns to where
  it came from (`ui.ts:150-206`). Most hand-rolled dialogs do not do this.
- **Reduced motion is honoured everywhere**, including the route transition, and the
  preference is a setting as well as a media query.
- **One token layer, two designs, identical keys**, enforced by a check in
  `scripts/verify-local.sh` rather than by memory.
- **Truncation is deliberate**: names ellipsize in a column that has a width, and the
  phone row puts the size and the age on their own line instead of hiding them.
- **The two signed-out screens.** Sign-in and Connect each have one job, one primary
  action and a single line of subtitle, and they are the calmest screens in the product
  (`login-390.png`, `connect-390.png`).

## 6. What could not be checked

- **Dark theme.** Every screenshot here is light. The measurements were repeated in dark
  afterwards (section 8) and are clean, but the screenshots in this document are still the
  light ones.
- **A real screen reader.** No AT is installed in this environment, so "the label is
  announced" is inferred from the accessible names the repo's own audit collects, not
  heard.
- **Drag and drop** was not exercised; the drop zone finding is about its presence and its
  copy, not about whether a drop works.
- **200 % zoom** was measured on three screens (Files, Shares, Settings), not all seven.
- **A real phone.** 390 px is an emulated viewport; the safe-area finding follows from the
  CSS, not from a device with a home indicator.

## 7. Suggested sequence

1. **C1, the focus ring.** Done: two rules in `app.css`, one for the page and one for rows
   and tiles, which draws the same two bands inset so the card's `overflow-hidden` cannot
   clip them.
2. **H1 and H2, contrast and the subtitle.** Darken `muted` until it clears 4.5:1 on the
   surface it sits on, lift the nav label from 10 px to 11–12 px with the tracking pulled
   in, and stop setting sentences in `.kf-label`.
3. **C2, persistent state.** Done: a notices region in the content column. Failures stay
   until dismissed or retried and carry the reason and the code; confirmations leave after
   six seconds; an unhandled rejection becomes a notice, so no handler fails silently.
4. **H3, Share on a folder.** Done: Share and Move to… are disabled with one visible
   reason when the selection holds no files, and Trash acts on folders as well as files.
   H2 is done too: a sentence is set as a sentence (`.kf-subtitle`), and the tracked mono
   label is back to being a label.
5. **H4 and H5, width and the drop zone.** Done: settings is capped at an 880 px measure,
   and the drop zone is drawn only above 768 px with a sentence a person can use.
6. The rest: M1–M6, then P1–P2. Done, each with the finding marked fixed above.

## 8. Where it ended

Every finding in section 4 is fixed, and the fixes were measured the same way the findings
were. The closing sweep covers seven pages at 390 and 1440, Files at 320 and 768, and Files
at a 195 CSS px layout (390 at 200 % zoom): **455 pieces of text measured, 0 under 4.5:1,
worst 6.57:1**, no page with horizontal overflow, and six labelled navigation links at
every width. Re-run it with:

```bash
bash scripts/contrast-sweep/run.sh contrast scripts/contrast-sweep/spec-contrast.json /tmp/measure
```

The dark theme is now measured the same way, on the same six screens at both widths, with
the theme set through the app's own control rather than by writing an attribute, so what
was measured is what the client renders:
`bash scripts/contrast-sweep/run.sh contrast scripts/contrast-sweep/spec-dark.json /tmp/dark`
gives **367 pieces of text measured, 0 under 4.5:1, worst 6.79:1**. It found nothing to
fix, which is the answer worth having rather than a missing one.

A change that claims to be visually neutral is proved with the harness's own control rather
than by eye. `bash scripts/contrast-sweep/run.sh samediff <spec> /tmp/diff` captures the spec
three times on the same build, then reports only the differences that the two control runs do
not also show, because a pairing code, a share slug and a webhook token change on every load
and would otherwise read as a style change. That is the gate the daisyUI removal passed: 14 of
30 screens pixel-identical, the rest differing only inside the dynamic regions.

One caveat for anyone re-running these: the route transition fades the page in, so a
screenshot taken too early measures ghosted text. The first dark run reported eight
failures on Connect at 390 px, all at 1.36:1, which was the fade caught mid-animation; the
shipped specs wait three seconds on a page, and the same page then measures clean.

What is still open is what section 6 says: the safe-area inset cannot be seen in this
emulated phone, and nothing in this document was measured on a real device.

## 9. What the harness puts in the library

The seed behind every screenshot in this document used to write `/dev/urandom` into the
files it named `.pdf` and `.txt`. That made a PDF preview a test of nothing: Chromium was
handed 60 KB of noise, refused it, and the sheet showed the browser's own "Failed to load
PDF document." The headers were already right (`200`, `application/pdf`,
`content-disposition: inline`), so the failure was the fixture and not the server.

Every seeded file is now a real file of the type its name claims: three one-page PDFs
written with a correct xref table, two real text files, two real JPGs from Pillow. Sizes
are small, so the storage total in the footer is smaller than it was in the earlier shots.
A preview, a download and the zip are now worth testing.
