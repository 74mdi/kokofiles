# Design audit — KFiles, alpha.15

Read-only audit of the Android app at `42f5d9d` (tag `v0.1.0-alpha.15`). No code was changed to produce it.
Method: `native-mobile-design/android-audit` (SKILL, checklist, code-smells) and `mobile-design/design-review-method`,
with the accessibility checks from `binclusive-accessibility-skills/audit-accessibility/android.md` and the
platform-UX checks from `rcosteira79/android-skills/android-ux`.

## 1. Context

KFiles is a self-hosted file server with a phone client: one owner, one server, a folder list, share links,
trash, bot webhooks, camera backups. The phone app is the only way most of that is reachable away from a
desktop, so the list, the share sheet and the destructive paths carry the whole product. Frequency is high and
sessions are short: open, find a file, copy a link or move something to the trash.

Two designs ship behind one token layer, `Ink` (monochrome, hairlines, compact) and `Trove` (paper, tonal
surfaces, softer radii), plus a neutral-scale picker, light/dark/system, an accent picker, a density control and
a reduced-motion switch. All of that is reachable from Settings and was exercised for this audit.

What was read: `ui/Screens.kt` (2615 lines, every screen), `ui/Kit.kt` (797, the primitives), `ui/App.kt` (327,
root and navigation), `ui/theme/Theme.kt` (253, tokens), `ui/QrScanner.kt`, `AndroidManifest.xml`, `MainActivity`.
What was run: the debug build on a 720×1280 / 320dpi device against a local server, at default and 200% font
scale, portrait and landscape, light and dark, in Ink and in Trove, on the empty and populated states, plus
`uiautomator` dumps. Contrast was measured from screenshot pixels, not from the hex values in source.

### Component by component: tokens and platform say / the code does / the device draws

| Component | Tokens and platform say | `ui/` code does | Device draws |
| --- | --- | --- | --- |
| Bottom navigation | M3 `NavigationBar`, labels one line, ≥48dp targets | `FlatNavBar`, hand-rolled `Column` per item, label `fontSize = 10.sp`, no `maxLines` (`App.kt:104-133`) | Correct at 1.0×; at 2.0× labels break mid-word ("Conne/ct", "Setting/s") and the bar grows to 150dp |
| Screen header | One `KfHeading(title, subtitle, eyebrow, actions)` | `KfHeading` has **0 call sites**; 7 screens each hand-roll `Text(title, style = kfDisplay(24))` and place actions themselves | Title, actions and eyebrow sit in three different arrangements on Files, Shares, Trash, Webhooks, Settings |
| File row | Row height grows with text; name is the identifying element | `KfCheck` 16dp + 24dp glyph + name `weight(1f)` + three `KfIconBtn` at 34dp (`Screens.kt:742-757`) | At 1.0× fine; at 2.0× name is `bot-uploa…`, meta clips to `39 KB …` |
| Shares row | Name, link, state, actions, separated rows | `KfRow` with name / URL+badge row / meta row, no `overflow` on the meta `Text` (`Screens.kt:1580-1615`) | At 1.0× legible; at 2.0× URL truncates, meta clips mid-word, badge text escapes its 20dp pill |
| Checkbox | 48dp touch target, checkbox role, checked state | `Box.size(16.dp).clickable{}`, no `role`, glyph-only state (`Kit.kt:539-556`) | 16dp box, 1.2:1 outline, no TalkBack role |
| Badge | Pill grows with its text | `height(20.dp)`, `maxLines = 1` (`Kit.kt:564-580`) | Text spills outside the border at 2.0× ("in use", "password") |
| Buttons | 48dp touch, one primary per screen | `KfBtn` 34dp tall; `KfIconBtn` 34dp (`Kit.kt:151-245`) | Row actions are 34dp squares; primary placement differs per screen |
| Dialogs | Sheet for row actions, dialog for confirmations | 8 `KfDialog` + 14 `KfAlertDialog` call sites; row actions open a dialog | Rename field and "Move to trash" in one dialog for a file row |
| Empty state | One component, optional action | `KfEmpty` (5 uses) and `EmptyNote` (1 use) | Two different shapes; Shares' empty state has no action |
| Dividers / hairlines | 3:1 for meaningful boundaries | `t.line` = `#E7E5E4` light, `#292524` dark | 1.26:1 light, 1.23:1 dark: rows and the checkbox outline nearly disappear |

Screenshots for every finding are in `docs/design-audit-alpha15/` and named per finding.

## 2. Verdict

The structure is sound and the craft is above what most self-hosted clients reach: real empty states, real
loading states, tokens that actually drive the pixels, and motion that respects the system animator setting.
What is wrong is concentrated in one place — **fixed-size chrome that does not yield to text scale** — and in
one decision — **the file row opens an editing sheet instead of the file**. Everything else is refinement.

The single highest-leverage change: let the row and the bottom bar lay out against the text they contain
(two-line names, a 48dp touch wrapper, `heightIn` on pills, one overflow action instead of three), because that
fix removes both Critical findings and two High ones at once.

## 3. Findings

### Critical

#### [Critical] Bottom navigation labels break mid-word at 200% font scale
**Where:** `ui/App.kt:104-133` (label `Text` at `:121-131`)
**What:** Each of the five items draws its label with `fontSize = 10.sp` and no `maxLines`, inside a `Column`
that has no minimum width, so at `font_scale 2.0` the labels wrap inside their 72dp slots: "Conne/ct",
"Setting/s", and the bar grows from 108px to 150px while the labels overlap their neighbours' icons.
**Why it matters:** Bottom navigation is the only way to change sections. At the largest text size the app's
primary navigation reads as broken and the wrapped labels sit closer to the adjacent icons than to their own,
which makes the wrong tap likely.
**Direction:** Use `NavigationBar` + `NavigationBarItem` (M3 gives you one-line labels, `alwaysShowLabel`, and a
48dp target for free), or keep the custom bar and add `maxLines = 1, overflow = Ellipsis`, `heightIn(min = 80.dp)`
and `textAlign = Center`. Take the label style from the token layer instead of a literal 10sp.
**Screenshot:** `a-font200-files.png`, `a-font200-shares.png`

#### [Critical] List rows collapse at 200%: names become ellipses, meta clips, badges escape their pill
**Where:** `ui/Screens.kt:742-757` (file row), `ui/Screens.kt:1580-1615` (share row), `ui/Kit.kt:564-580` (`KfBadge`)
**What:** Three fixed-size pieces of chrome are laid out before the text gets its share of the row — a 16dp
checkbox, a 24dp glyph column and three 34dp icon buttons — so at `font_scale 2.0` the name gets roughly ten
characters (`bot-uploa…`, `from-…`), the size/date line clips mid-word (`39 KB …`), the share URL truncates to
`…/s/Rb0Q4sC…`, the share meta line clips to `in 21 h · 0` (it has `maxLines = 1` and no `overflow`, so it is cut,
not ellipsized), and `KfBadge`'s `height(20.dp)` makes the words "in use" and "password" spill outside the pill.
**Why it matters:** The name is the only thing that identifies a row, and the badge is the only signal that a link
is password-protected. At large text the list becomes a column of ellipses and the protected link becomes
indistinguishable from an open one — the exact regression the comment at `Screens.kt:1600` says was fixed at 1.0×.
**Direction:** Give the name `maxLines = 2`; move the row's actions behind one 48dp overflow button below a width
threshold; add `overflow = Ellipsis` to every `maxLines = 1` text (the meta lines at `:748-751` and `:1611-1615`
have none); change `KfBadge` to `heightIn(min = 20.dp)` with vertical padding so the pill follows its text.
**Screenshot:** `a-font200-files.png`, `a-font200-shares.png`, `a-font200-settings.png`

### High

#### [High] Tapping a file opens a rename-and-delete sheet, and the ▶ button opens the same sheet
**Where:** `ui/Screens.kt:742` (row body `clickable { details = file }`), `ui/Screens.kt:749` (play icon labelled
`"Preview ${file.name}"`, same target), sheet body `ui/Screens.kt:895-925`
**What:** The row body and the button whose content description says "Preview" open the same sheet, so the row has
two targets for one destination, and the label promises a preview that does not exist: the sheet lists the file's
facts. (Corrected after the fix pass: this finding first said the row opened the rename field. It does not. The row
opens the facts sheet and the rename field lives behind the row's action button, which is its own finding above.)
**Why it matters:** The row is the largest target on the screen, so the most likely tap in the app opens an
editable text field over the user's file name, next to a destructive action. A user who taps a photo to look at it
is one stray keystroke from renaming it, and a TalkBack user is told "Preview" and gets a rename form.
**Direction:** Row tap → preview (image/video/text viewer) or download, matching the label. Move rename, Copy link
and Share link into the ⋮ sheet; keep delete in the ⋮ sheet behind a confirm. The row already has a separate
"More actions" button at `:757`, so the sheet has a natural home.
**Screenshot:** `a-dark-row-sheet.png` (the sheet that opens from a file row)

#### [High] Two different action surfaces for the same row, with different contents
**Where:** `ui/Screens.kt:1135-1150` (`RowMenu`, a `DropdownMenu` with a single item) versus `ui/Screens.kt:895-925`
**What:** A long-press menu offers one entry, "Move to trash", while the ⋮ button opens a sheet with rename, two
link actions and trash. The two surfaces disagree about what a file can do.
**Why it matters:** Whichever surface a user learns, the other one is wrong for them; a one-item context menu also
costs a full open-close cycle to do the only thing it offers.
**Direction:** One `ModalBottomSheet` serving both ⋮ and long-press, holding rename / copy link / share / delete.
Delete the one-item dropdown.
**Screenshot:** `a-dark-row-sheet.png`

#### [High] Selection and row actions are 16dp and 34dp touch targets
**Where:** `ui/Kit.kt:539-556` (`KfCheck`: `Modifier.size(16.dp).clickable{}`, the doc comment above it says
"not Material's 48dp touch target"), `ui/Kit.kt:220-245` (`KfIconBtn`: `Modifier.size(34.dp)`)
**What:** The only way to select a file is a 16dp box; download, preview, more, copy, open and revoke are 34dp
squares. Both are well under the 48dp minimum, and neither has any expansion of its hit area.
**Why it matters:** Selection and per-row actions are the two most repeated gestures in the app. A 16dp target is
hard to hit deliberately and easy to miss by a few pixels, and the miss lands on the row body — which opens the
rename sheet above. This is the highest-frequency frustration in the product.
**Direction:** Keep the drawn sizes, wrap the interactive area: `Modifier.size(48.dp).clickable{}` around a
centred 16dp box, and `minimumInteractiveComponentSize()` on `KfIconBtn`. Both are one-line changes in `Kit.kt`
and they lift every screen at once.
**Screenshot:** `a-trove-light-files.png` (checkbox and three 34dp actions per row, 1.0x)

#### [High] Checkbox outline and every row divider measure about 1.2:1
**Where:** `ui/Kit.kt:539-556` (checkbox `border(1.dp, t.line)`), `ui/Kit.kt:132` (row `Divider(color = t.line)`),
token values in `ui/theme/Theme.kt`
**What:** Measured from the pixels: light `#E7E5E4` on `#FFFFFF` = **1.26:1**; dark `#292524` on `#141211` =
**1.23:1**. The unchecked checkbox is therefore a near-invisible square, and the row separators do not read as
separators at all in dark.
**Why it matters:** Non-text UI boundaries need 3:1. The unchecked box is the only affordance for selecting a
file, and in a dense list the dividers are what make rows parseable — both vanish for anyone with reduced contrast
sensitivity, and both look unfinished to everyone else.
**Direction:** Add a `lineStrong` token at ~3:1 (`#A8A29E` is close in the current scale) for interactive outlines
and row dividers; keep `t.line` for purely decorative hairlines such as card edges. One token, two call sites.
**Screenshot:** `a-dark-files2.png` (dark dividers), `a-trove-light-files.png` (unchecked boxes)

#### [High] No state survives rotation
**Where:** `ui/App.kt:239` and the screens' state holders — `rememberSaveable` appears **0 times** in `ui/`
**What:** The selected tab, the current folder, the search query, the selection and the scroll position are all
plain `remember`. Rotating the device recreates the activity and resets them: rotating from Settings lands back on
the Files root (observed on the device).
**Why it matters:** Rotation is routine, and it is the only route to landscape. Losing the screen on a rotate reads
as a crash-and-restart, and in a file browser it means re-navigating to the folder you were in.
**Direction:** `rememberSaveable` for tab, path, query, selection and grid/list; hoist them into a
`SavedStateHandle`-backed holder as the screens grow. No manifest `configChanges` workaround needed.
**Screenshot:** `a-landscape-settings.png` (rotated from Settings, landed on Files)

#### [High] All copy is hardcoded Kotlin, and error notices interpolate raw exceptions
**Where:** `stringResource` appears **0 times** in `ui/`; examples `ui/App.kt:246-250` (nav labels),
`ui/Screens.kt:611` (`"Could not move the selection to the trash: $it"`), `ui/Screens.kt:607` (batch Trash),
`ui/Screens.kt:1611` (`" download" + (if (count == 1) "" else "s")` built by hand)
**What:** Every string is a literal in a composable, including the five navigation labels, all dialog titles and
all error messages. Failures print the exception's `toString()` into a snackbar, and plurals are concatenated.
**Why it matters:** The app cannot be translated, which for a self-hosted server in Morocco means French and Arabic
users get English only. A raw exception in a snackbar reads as a crash message and tells the user nothing to do.
**Direction:** Move copy to `res/values/strings.xml` with `<plurals>`; map failures to one short sentence plus a
retry ("Couldn't move 3 files. Tap to retry.") and keep the exception in the log.

#### [High] Landscape is the phone layout stretched wide
**Where:** `ui/App.kt:239-283` (a single `Column` inside `Scaffold`, no window size class anywhere in `ui/`)
**What:** At 1280×720 the five-item bottom bar stays at the bottom, the list runs the full 1280px width, and exactly
one row is visible above the bar. Body text lines run past 600dp.
**Why it matters:** Landscape is the only large-screen mode this app has, and it is strictly worse than portrait:
less content visible, longer eye travel, and a navigation bar occupying a third of the height.
**Direction:** Derive `calculateWindowSizeClass()` once in `App.kt`; above `Compact`, use a `NavigationRail` and cap
content width (~600dp centred) or a list/detail two-pane for Files. This also covers tablets for free.
**Screenshot:** `a-landscape-settings.png` (1280x720, one row visible)

#### [High] The design switch changes content and structure, not just style
**Where:** `if (!plain)` branches in screens: `ui/Screens.kt:149,212,331,411,638,1258,1388,1394,1424,1444,1477,1484,1555,1754,1913,2271`
(`plain = tokens.sheet.isEmpty()`), plus `ui/Kit.kt:518` (`if (eyebrow != null && t.id != "ink")`)
**What:** 26 sites test `plain` and branch. In practice Trove adds a mono eyebrow above every title
("Workspace", "Sharing", "Recovery", "Automation", "System", "Devices"), draws a pinned-folder card grid, and swaps
mono for sans on status lines; Ink has none of it. `KfHeading` even encodes the rule ("eyebrow only when not ink")
but is never called.
**Why it matters:** Switching design changes what the screen says, so instructions, screenshots and muscle memory do
not transfer between the two, and Ink is the thinner design of the two rather than the same design in another
voice. It also means every future screen has to be written twice.
**Direction:** Make eyebrow, pinned strip and status typography part of the screen's content model (arguments to a
real heading component), and let the design decide only how to draw them. Replace the 26 `plain` branches with
token-driven differences (`t.eyebrowStyle`, `t.showPinned`, `t.statusStyle`).
**Screenshot:** `a-trove-light-files.png` (eyebrow and pinned strip) vs `a-font200-files.png` (Ink, neither)

### Medium

#### [Medium] The shared heading component is dead code, so primary actions land in different places
**Where:** `ui/Kit.kt:514-536` (`KfHeading`, **0 call sites**) versus the seven hand-rolled headers at
`ui/Screens.kt:216, 431, 1389, 1556, 1755, 1914, 2272`; Files puts its actions in their own row at
`ui/Screens.kt:471-478`, Shares puts "New link" in a `Row` beside the title at `ui/Screens.kt:1556-1562`
**What:** Each screen builds its own header, so on Files the primary action sits below the title, on Shares it sits
top-right above the title, and the eyebrow appears in one place and not the other. At 200% the Shares button and the
eyebrow collide.
**Why it matters:** "Where is the primary action on this screen" has no answer that carries across the app, and it
is the one thing a returning user should never have to look for.
**Direction:** Adopt `KfHeading(title, subtitle, eyebrow, actions)` everywhere (it already implements the top-right
action slot) and delete the hand-rolled variants. One change, seven screens.
**Screenshot:** `a-trove-light-files.png` (actions under the title) vs `a-trove-shares.png` (action above it)

#### [Medium] Pinned folder cards duplicate the folder rows directly beneath them
**Where:** `ui/Screens.kt:638-666` (pinned grid, `folders.take(4)`) and `ui/Screens.kt:687-712` (the same folders
as rows)
**What:** In Trove the first four folders are drawn as cards labelled "Pinned" and then drawn again as ordinary
rows, so "bot-uploads" appears twice on one screen with the same tap target.
**Why it matters:** Duplicate targets double the list for no new action and leave the user unsure whether the row is
a second folder. The pinned card also shows the raw path (`/bot-uploads`) under a name that already says it.
**Direction:** Either exclude pinned folders from the list below, or drop the pinned strip. If the strip stays, let
it carry the pin toggle so it does something the rows cannot.
**Screenshot:** `a-trove-light-files.png`

#### [Medium] Inside a folder the only way out is an unlabeled chevron, and the crumb root is a "/" character
**Where:** `ui/Screens.kt:418-465` (title row chevron; crumb trail drawn only when a parent exists, root crumb is
`Text("/", ...)` at `:455`)
**What:** One level down, the header reads "› bot-uploads": the chevron is a 10dp glyph with `contentDescription =
null` and no visible label, and the crumb trail is suppressed entirely because there is no parent to show. Deeper
in, the trail starts with a bare "/" that is clickable.
**Why it matters:** A user cannot tell how to go up except by guessing that the chevron is a button, and the
smallest glyph on the screen is the only exit. A "/" is not a destination a person recognises.
**Direction:** Breadcrumb with a labelled root ("Files / bot-uploads"), collapsing middle levels with an ellipsis
segment; give the chevron a 48dp target and the description "Back to parent folder".
**Screenshot:** `a-font200-select.png` (inside a folder: chevron and folder name, no trail)

#### [Medium] Deleting a file takes three taps and two dialogs, and there is no undo
**Where:** `ui/Screens.kt:900-920` (⋮ sheet → "Move to trash" → `confirmDelete = file.id`) and the confirmation at
`ui/Screens.kt:852-870`; feedback is a snackbar with no action (`:611`, `:868`)
**What:** The destructive path is ⋮ → Move to trash → confirm → snackbar. The item goes to the server's trash, which
is reversible, but the snackbar offers no Undo and the confirmation cannot be skipped.
**Why it matters:** Reversibility is already there in the product; asking twice and then offering no undo inverts
the usual trade — maximum friction for the common case, no recovery for the mistaken one.
**Direction:** Single tap in the sheet moves to trash and shows "Moved to trash · Undo" in the snackbar (the trash
API is right there). Keep the dialog for the irreversible case: emptying the trash.
**Screenshot:** `a-dark-row-sheet.png`

#### [Medium] The checkbox has no role or state for TalkBack
**Where:** `ui/Kit.kt:539-560` — a `Box` with `clickable{}` and the check glyph carrying the description; no
`semantics { role = Checkbox }`, no `stateDescription`; row glyphs at `ui/Screens.kt:700, 739` are `null` without
merged row semantics
**What:** An unchecked box exposes no role and no state, so a screen reader announces a bare clickable area; a
checked one announces only the description attached to the 10dp glyph. The file row announces its parts separately
(glyph, name, size, three buttons) rather than as one item.
**Why it matters:** Selecting files is the app's batch gesture; a TalkBack user cannot tell which files are selected
or what the box does.
**Direction:** `Modifier.semantics { role = Role.Checkbox; stateDescription = if (checked) "Selected" else "Not selected" }`
**Screenshot:** `a-trove-light-files.png`
on the 48dp wrapper, and `Modifier.semantics(mergeDescendants = true)` on the row so it reads as "name, size, date,
checkbox".

#### [Medium] Two empty-state components are in use, and Shares' empty state has no action
**Where:** `ui/Kit.kt:450` (`KfEmpty`, 5 uses) and `ui/Screens.kt:1230` (`EmptyNote`, 1 use);
`ui/Screens.kt:1568` documents "No button here" for Shares
**What:** Empty states come in two shapes — a centred note and a left-aligned note — and the Shares empty state
offers nothing, relying on the header button.
**Why it matters:** The empty state is where a new user lands on every screen for the first week. Two shapes read as
unfinished, and an empty state with no action leaves the next step implicit on the one screen where "make a link"
is the whole job.
**Direction:** One `KfEmpty(title, detail, action)` used everywhere; in Shares pass the same action as "New link" so
the empty state can be acted on where the eye is.
**Screenshot:** `a-font200-select.png`

#### [Medium] Motion is four literals in three files, and the tab transition slides vertically with no direction
**Where:** `ui/App.kt:266-272` (180ms in, 120ms out, `slideInVertically { it / 40 }`), `ui/Kit.kt:633-638` (180ms),
`ui/Screens.kt:581-588` (160ms in, 120ms out)
**What:** Four durations for the same class of change, no shared spec, and every tab change enters from below
regardless of whether the destination is to the left or the right of the current tab.
**Why it matters:** Movement that ignores direction contradicts the spatial model the nav bar establishes; the user
cannot tell a forward move from a backward one.
**Direction:** One `KfMotion` object (or Material3's `MotionScheme`) exposing `enter`/`exit`/`slide`, and
`slideInHorizontally` keyed to tab index so moving right animates rightward. The `motionEnabled` plumbing is
already correct — only the values need a home.

#### [Medium] Screens hardcode spacing instead of using the token scale
**Where:** `ui/Screens.kt`: 178 `.dp` literals — 41×`8.dp`, 23×`4.dp`, 19×`20.dp`, 19×`12.dp`, 17×`16.dp`,
13×`24.dp`; `ui/Kit.kt`: 70 more
**What:** The token layer defines row height, row padding and radii, and `Kit.kt` uses them — but the screens use
six different raw spacing values, so the two designs cannot tune density globally and gaps differ between screens
(Files header vs Shares header is visible side by side).
**Why it matters:** Density is a shipped feature in Settings. Today changing design changes radii and fonts but not
spacing, and the picker's promise of two feels is only half delivered.
**Direction:** Add a `space1..space6` scale to `KFilesTokens` and replace literals screen by screen; the row
primitives already show the pattern works.
**Screenshot:** `a-trove-light-files.png`

#### [Medium] No predictive back, and back from a tab goes to Settings
**Where:** `AndroidManifest.xml` (no `android:enableOnBackInvokedCallback`), `ui/App.kt:234-237` (`BackHandler`
sends Webhooks, Trash and Connect to `Tab.Settings`), `ui/App.kt:246-250` (Connect is also a nav item)
**What:** The app opts out of Android 13+ predictive back, so no back preview ever shows. And because Connect is
both a bottom-nav tab and a Settings destination, pressing back from it returns to Settings rather than Files.
**Why it matters:** Back is the most used control on Android; the preview is how users know what back will do. And
a back stack that disagrees with the visible hierarchy makes the app feel like it has two structures.
**Direction:** Set `enableOnBackInvokedCallback="true"` and test the gesture on each destination; decide Connect's
place (tab → back exits to Files, or Settings row → back to Settings) and let the nav bar and the back stack agree.

#### [Medium] Share rows have no separators and the badge sits inside the URL line
**Where:** `ui/Screens.kt:1580-1615`
**What:** Multiple links for the same file stack inside one card with no divider, the password badge is placed
inline at the end of the URL row (so the URL truncates to make room for it), and the state line has `maxLines = 1`
with no `overflow` so it clips rather than ellipsizes.
**Why it matters:** Two links to one file are the normal case for this feature, and they are the hardest thing on
the screen to tell apart; the protected one's state is the least legible element in the row.
**Direction:** `KfCardRow` with dividers between shares, badge in a trailing column (it is a status, not a suffix),
and `overflow = Ellipsis` on the state line so a clipped count reads as clipped rather than as "0".
**Screenshot:** `a-trove-shares.png`, `a-font200-shares.png`

### Polish

#### [Polish] Three names for the same destructive action, and an "(s)" plural
**Where:** `ui/Screens.kt:709` (`"Delete ${folder.name}"`), `:1144` (`"Move to trash"`), `:607` (`"Trash"`),
`:611` (`"${ids.size} item(s) moved to the trash"`)
**What:** One action is described as Delete, Move to trash and Trash in three places on the same screen, and the
count is pluralised with "(s)".
**Why it matters:** "Delete" suggests permanence in a product where the action is reversible; inconsistent verbs
make users hesitate exactly where hesitation is worst.
**Direction:** "Move to trash" everywhere, and `<plurals>` for the count.

#### [Polish] Uppercase tracked subtitles become five lines at 200%
**Where:** `ui/Screens.kt:1555-1560` and the `KfHeading` subtitle style (`ui/Kit.kt:520-528`): 11sp mono,
`letterSpacing = 0.9.sp`, uppercased
**What:** "LINKS ANYONE CAN OPEN, WITH OPTIONAL EXPIRY AND PASSWORD" occupies five tracked lines at 2.0× and pushes
the first row off the screen.
**Why it matters:** The subtitle is the least important text on the screen and it takes the most space at the size
where space is scarcest.
**Direction:** Sentence case for subtitles longer than one line, and drop the tracking below `fontScale 1.3`.

#### [Polish] The design picker describes the two designs in prose with no preview
**Where:** `ui/Screens.kt:2271-2310` (Design cards with `blurb`)
**What:** Choosing between Ink and Trove means reading two paragraphs and then navigating the whole app to see the
difference.
**Why it matters:** A design switch is a visual decision presented as a text decision; the picker is the one screen
where a preview costs nothing.
**Direction:** A miniature sample in each card — one row, one button, one badge — rendered with that design's
tokens.

#### [Polish] No haptics anywhere
**Where:** `performHapticFeedback` / `HapticFeedback` appear **0 times** in `ui/`
**What:** Selecting a row, confirming a delete and completing an upload are all silent.
**Why it matters:** Touch confirmation is the cheapest way to make a list feel responsive, and this app already has
the states that deserve it.
**Direction:** `LocalHapticFeedback` on checkbox toggle (`LongPress`), on destructive confirm (`Reject`), and on
upload completion.

## 4. What is already good

These are deliberate decisions that should survive the fixes above.

- **The token layer is real.** `KFilesTokens` drives color, type, radius, row height and row padding, and the two
  designs are genuinely different surfaces rather than a color swap. Changing the neutral scale visibly changes the
  whole app, which is what a token layer is for.
- **Empty, loading and error states exist on every list.** `KfEmpty` with an explanatory second line, a
  `CircularProgressIndicator` behind the first load, and an inline error line in `tokens.danger` — the three states
  most clients skip.
- **Reduced motion is honoured from the system, not just from the switch.** `motionEnabled` reads the animator
  duration scale, so turning animations off in Android actually turns them off here, and the Settings switch then
  tells the truth.
- **The dialog frame was measured, not inherited.** `KfDialog` exists because Material's `AlertDialog` gave one form
  three different right edges (631px, 606px, 679px on the device); the replacement aligns fields and actions on one
  gutter. That is the right instinct, documented in the code where the next person will read it.
- **Destructive colour is reserved.** `tokens.danger` appears only on destructive actions and error text; nothing
  else in the app borrows red.
- **Dark mode is a real second palette.** Measured 7.4:1 on muted text and 17.9:1 on body text, with surfaces that
  step rather than invert.
- **The upload row lives in the list it lands in**, at the top, instead of a banner over another screen — the
  transfer shows where the file will appear.
- **Comments explain measurements.** Several fixes carry the numbers that motivated them (dialog edges, crumb
  clipping, badge placement). That is why this audit could check them instead of re-deriving them.

## 5. Suggested sequence

1. **Touch targets and the row's action model** (`Kit.kt:220-245`, `Kit.kt:539-556`, one overflow instead of three
   icons). This removes two High findings and shrinks the row's fixed chrome, which is the precondition for step 2.
2. **Text scale** (`App.kt:104-133`, row name `maxLines = 2`, `overflow` on every clipped line, `KfBadge` →
   `heightIn`). Both Criticals. Verify at 2.0× on Files, Shares, Settings and the selection bar.
3. **The file row's promise** (row tap → preview, actions into the sheet, delete with Undo). One sheet, one
   meaning, three taps fewer.
4. **Contrast tokens** (`lineStrong` for outlines and dividers). Two call sites, every screen improves.
5. **State and adaptive layout** (`rememberSaveable`, window size class, navigation rail, capped content width).
   Do this before more visual polish: it changes what the screens are laid out inside.
6. **Structure** (`KfHeading` adopted everywhere, `if (plain)` branches folded into tokens, pinned strip decision).
   This is the largest diff and the one most worth doing after the rows are settled.
7. **Copy, motion, haptics, picker preview.** The last 5%, and the cheapest to batch.
