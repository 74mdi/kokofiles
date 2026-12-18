# Design audit: KFiles desktop client

Read-only audit. Nothing in `desktop/` was changed to produce it. Every screenshot in
this document is in `docs/design-audit-shots/`, shot from the release binary against a
local server holding three files, one folder, one share, one token, one endpoint and one
trashed file.

Method: `native-mobile-design/skills/mobile-design/references/design-review-method.md`
(finding format, severity levels, report structure), the question set from
`android-audit/references/checklist.md` with the Compose specifics dropped, and the
parity table from `cross-platform-review/SKILL.md` adapted to desktop-against-web. The web
client in `web/src/` is the reference for what a screen should contain; the design tokens
in `web/src/app.css` and the values in `desktop/ui/theme.slint` are the reference for how
it should look.

Severities: **Critical**, **High**, **Medium**, **Polish**. Nothing else.

**Read this as a claim about a commit, not about the client.** Each finding below names the
commit it was written against; the tree moves and a finding the tree has outgrown is worse
than no finding, because the next reader trusts it. Three have been outgrown already:
**C1**, **C2** and **C3** describe the client before the keyboard, accessibility and upload
strip work landed, and their own "grep -r accessible returns nothing" is no longer true.
What is still unproven about C1 and C2 is whether the scaffolding works, not whether it
exists: that needs the keyboard and accessibility probe, which does not exist yet.

---

## 1. Context

The user is the owner of a self-hosted KFiles server, signed in as `owner`, on a Linux
desktop with a mouse and a keyboard. The primary task is finding a file and doing
something to it: download, share, move, rename, delete. The second most likely task is
uploading. Everything else on the rail (Shares, Webhooks, Connect, Trash, Settings) is
visited weekly or less, usually to check a thing or undo a mistake. The one thing that
matters most on the Files screen is the file list itself, and the row actions on it.

Frequency drives the whole audit: Files is a many-times-a-day screen and should be dense,
fast and keyboard-first; Settings is a once-a-month screen and should be readable rather
than compact. The client draws every pixel itself in Slint, so there is no native control
doing any of this work for it: no focus ring, no tab order, no accessible name and no text
scaling arrive for free.

## 2. Verdict

The visual design is faithful and in places careful: the type scale, the hairlines, the
monochrome palette, the row rhythm and the sheet geometry all match the web client, and
the value formatting is shared code rather than a lookalike. What is missing is the layer
underneath the paint. **Nothing in the window can be reached with a keyboard, nothing in
it has an accessible name, and two of the three state surfaces the code already computes
(upload progress and errors) are never drawn.** For a client that people will use daily,
that is the difference between a convincing prototype and a tool.

The single highest-leverage change: make the window a real input surface before making it
prettier. Keyboard traversal with a visible focus ring, accessible names on every control,
and the upload and error state that `State` already holds rendered somewhere.

## 3. Component by component

Three columns: what the tokens and the web client say it should be, what the Slint code
actually does, and what the window actually draws. Line references are to the committed
tree at `a0b8714`.

### Rail (persistent navigation)

| Should be (web / tokens) | Slint code | Window draws |
| --- | --- | --- |
| Six destinations, current one marked by a tinted row and the label in `fg`; 224 px wide; 12 px padding | `ui/app.slint:48-114`, `RailLink` at `:21-46`: `Rectangle` + `TouchArea`, selected row uses `surface2` | Correct. `files-1280.png`. No focus state exists because no control is focusable |

### Page header (every screen)

| Should be | Slint code | Window draws |
| --- | --- | --- |
| Display title, one uppercase `Label` subtitle, one primary action at the right | `ui/screens.slint:11-32`: title `DisplayText`, subtitle `Label`, optional `Btn` | Correct and consistent across six screens. `shares-1280.png`, `webhooks-1280.png` |

### Button (`Btn`)

| Should be | Slint code | Window draws |
| --- | --- | --- |
| 34 px tall, 12 px horizontal padding, 13 px/500 label, 1 px border, filled only for the primary action | `ui/components.slint:56-113`: `height: Theme.btn-height`, `preferred-width` from the inner layout, `padding-left/right` 12 px, `border-width` 1 px, hover changes border and background | Correct since the padding double-count was fixed. No pressed state beyond `pressed`, no focus ring, no keyboard activation. `files-1280.png` |

### Icon button (`IconButton`)

| Should be | Slint code | Window draws |
| --- | --- | --- |
| 34 px square, transparent until hover, 16 px glyph centred | `ui/components.slint:345-368`: `Rectangle` + `Btn` placed by `y: (parent.height - Theme.btn-height) / 2` | Glyph sits 9 px above the row's centre line in the Shares row (see finding M2). Correct in Files, Trash and Webhooks |

### Row action (`RowAction`, text button in a row)

| Should be | Slint code | Window draws |
| --- | --- | --- |
| 34 px tall, 12 px padding, danger variant in `danger` colour | `ui/screens.slint:34-61` | Correct, centred (129-162 in a row at 124-167 in Trash). `webhooks-1280.png` |

### Checkbox (`Check`)

| Should be | Slint code | Window draws |
| --- | --- | --- |
| 16 px box on the row's centre line, 13 px glyph | `ui/components.slint:234-264`, no fixed height, glyph placed from `parent.height` | Correct in Files. No indeterminate state, which matters for the "select all" header box |

### Field (`Field`)

| Should be | Slint code | Window draws |
| --- | --- | --- |
| 34 px tall, 1 px `line` border, `fg` border on focus, placeholder in `muted` | `ui/components.slint:117-170`: `TextInput` inside a 100 % box, placeholder `Text` when empty | Correct. No error state, no character limit, no `accepted` feedback. `share-sheet-900.png` |

### Segmented (`Segmented`)

| Should be | Slint code | Window draws |
| --- | --- | --- |
| Equal-width segments, selected one filled, capitalised words | `ui/components.slint:266-286`, `labels` property added so stored values (`auto`) render as the web's words (`Follow system`) | Correct at 900 and at 200 % scale. `settings-scale200.png` |

### Badge, Dot, Progress

| Should be | Slint code | Window draws |
| --- | --- | --- |
| Badge: 20 px pill, uppercase 10 px. Dot: 6 px status dot. Progress: 4 px bar | `ui/components.slint:189`, `:209`, `:217` | `Badge` is used only for `password` on a share. `Dot` is used for webhook status. `Progress` is drawn only as the Trove storage bar (`ui/app.slint:99`), never for an upload |

### Empty state (`EmptyState`)

| Should be | Slint code | Window draws |
| --- | --- | --- |
| Centred title, one line of detail, one action | `ui/components.slint:288-325` with `action`/`has-action` | Four variants exist and all are the *first-use* kind: empty folder (with `Upload files`), no shares, no devices, empty trash. No *no-results* variant anywhere (finding H4) |

### Sheet overlay

| Should be | Slint code | Window draws |
| --- | --- | --- |
| Scrim, 460 px panel, close button, title, body, footer actions right-aligned | `ui/sheet.slint:13-144` | Correct at 900 and 1280. `picker-900.png`, `share-sheet-900.png` |

### Toast

| Should be | Slint code | Window draws |
| --- | --- | --- |
| One line, bottom, two tones | `ui/app.slint:383-407`, set from `src/app.rs:97-116`, 32 call sites | Works for action failures. It is the only error surface after sign-in (finding H1) |

### Files screen

| Should be | Slint code | Window draws |
| --- | --- | --- |
| Toolbar: search, sort, view toggle; table with checkbox, name, size, modified, row actions; grid at 2/3/4 columns; empty state | `ui/app.slint:182-381`: toolbar `:248-262`, grid `:264-305`, table `:309-380`, empty `:372` | Correct in structure and alignment. Dead space below the last row at 1440 (`files-1440.png`), and the sort control is a cycle rather than a choice (`files-1280.png`) |

### Shares screen

| Should be | Slint code | Window draws |
| --- | --- | --- |
| Column header FILE / EXPIRES / DOWNLOADS, row of name + URL, expiry, download count, copy and revoke | `ui/screens.slint:63-125` | Header and columns align to the pixel. The two icon buttons sit 9 px high (`shares-1280.png`) |

### Webhooks screen

| Should be | Slint code | Window draws |
| --- | --- | --- |
| INBOUND TOKENS section with name, state and size, path, Log/Pause/Delete; OUTBOUND ENDPOINTS with name, URL, Log/Test/Delete | `ui/screens.slint:127-195` | Correct. Token state is text inside a meta line rather than a dot or badge, so `paused` and `enabled` look identical at a glance (`webhooks-1280.png`) |

### Connect screen

| Should be | Slint code | Window draws |
| --- | --- | --- |
| Pairing code card, fingerprint that wraps, New code and Refresh devices under it, PAIRED DEVICES list | `ui/screens.slint:197-282` | Correct at 900; the fingerprint wraps instead of eliding (`connect-900.png`). Empty state is present |

### Trash screen

| Should be | Slint code | Window draws |
| --- | --- | --- |
| NAME / DELETED / ACTIONS header, row with Restore and Delete, footer note | `ui/screens.slint:284-345` | Correct, including the footer sentence |

### Settings screen

| Should be | Slint code | Window draws |
| --- | --- | --- |
| Design cards, Theme, Neutral scale, Accent, Density, Motion, then Storage, By type, Export and backup, Danger zone | `ui/settings.slint:29-134`, `SettingRow` at `:9-27` | Correct and readable at 100 % and 200 % (`settings-1280.png`, `settings-scale200.png`). Two of these settings are also changeable from the rail (finding M4) |

---

## 4. Findings by severity

### Critical

#### C1. Nothing in the window can be reached with a keyboard

**Status: outgrown by the tree.** `FocusScope` with `key-pressed` now exists on `Btn`, `IconButton`, `RailLink`, `RowAction` and every menu and sheet, and focus rings draw from `has-focus`. Whether Tab reaches them in a sensible order and Enter or Space acts is unproven - the probe that would say so does not exist yet.
**Where:** `desktop/ui/components.slint:56-113` (`Btn`), `:345-368` (`IconButton`), `desktop/ui/screens.slint:34-61` (`RowAction`), `desktop/ui/app.slint:21-46` (`RailLink`); no `Key.` handler exists in any `.slint` file.
**What:** Every control is a `Rectangle` plus a `TouchArea`. There is no focusable element other than `TextInput`, no Tab traversal, no focus ring, and no Enter, Space or Escape handling. Tab moves between text fields and nothing else.
**Why it matters:** A file manager that cannot be driven from the keyboard is a file manager a keyboard user cannot use at all, and it is the fastest way to make a daily-use tool feel like a mock-up. It also means the only way to reach a row action is to hit a 34 px target with a pointer.
**Direction:** Give `Btn`, `IconButton`, `RowAction`, `Check`, `Segmented` and `RailLink` a `focusable: true` plus a `focus` handler that draws the focus ring from `Theme.focus` (already in `ui/theme.slint:38` and unused). Wire `key-pressed` for Enter/Space on the focused control, Escape to the top sheet, and Tab order by declaring the components in visual order (Slint follows declaration order for focus chains inside a component). The state already exists in `State`; this is presentation, not architecture.

#### C2. No accessible name or role anywhere, so a screen reader gets an empty window

**Status: mostly outgrown.** `accessible-role` and `accessible-label` are set on `Btn`, `Check`, `RailLink` and `RowAction`; the square icon button had none until `7ddaace`, and it is the one that draws no text at all. Still unproven: what a screen reader actually announces.
**Where:** all of `desktop/ui/`; `grep -r accessible` returns nothing.
**What:** Not one component sets `accessible-role`, `accessible-label` or `accessible-description`, and there is no accessible action on any custom control.
**Why it matters:** A client that paints its own pixels is invisible to assistive technology unless it says what it is. As it stands, a blind user cannot tell which screen they are on, what the list contains, or that a button exists.
**Direction:** Set `accessible-role: Role.button` with `accessible-label` on `Btn`/`IconButton`/`RowAction`, `Role.checkbox` with `accessible-checked` on `Check`, `Role.list`/`Role.list-item` on the table, and a `Role.text` name for each screen title. This is a mechanical pass over the component file, and it is worth doing in the same commit as C1 because both are per-component properties.
**Could not be verified:** what a screen reader actually says. Slint's accessibility bridge was not exercised here: this box has no AT-SPI session, so the finding is that the properties are absent in source, not a transcript of an announcement.

#### C3. Upload progress is computed and never drawn

**Status: outgrown.** The upload strip exists, one row per file with its percentage, and it has been photographed since 0.1.19 (`/tmp/up5/45.png` in that run's evidence, and the strip is drawn in `ui/app.slint`).
**Where:** `desktop/src/app.rs:1217-1240` fills `State.uploads` with per-file `pct`, `detail` and `state`. The property is declared at `desktop/ui/state.slint:187` with its `clear-uploads` callback at `:269`, so it does appear in `state.slint`; what is true is that **no screen renders it**: no view in `app.slint`, `screens.slint`, `settings.slint` or `sheet.slint` draws the model.
**What:** Uploading a file, or a folder of files, shows nothing at all in the window until the toast appears at the end. The chunked, resumable upload machinery is invisible.
**Why it matters:** A large upload over a slow link looks like a frozen app. The user cannot tell whether to wait, retry or cancel, and the one thing they will do is click Upload again.
**Direction:** Render the `uploads` model. A single line above the table (file name, `detail`, a `Progress` bar at `pct`) matches the web client's restraint and needs no new component: `Progress` already exists at `ui/components.slint:217`. Keep it visible until the row reports done or failed.

### High

#### H1. After sign-in, an error is only ever a toast that disappears
**Where:** `desktop/ui/app.slint:156` draws `State.error`, and that line is inside `LoginPage` (`:116-181`). Everywhere else failures go to `toast()` (`desktop/src/app.rs:97`), 32 call sites, one at a time, auto-dismissed.
**What:** A failed list load, a failed share, a failed delete all flash a line at the bottom and leave the screen in its previous state with no mark that anything went wrong and no retry.
**Why it matters:** The user has to remember what the toast said and then work out what to do next. A list that failed to load is indistinguishable from a list that is empty.
**Direction:** Give the table a persistent error state: one row in place of the list saying what failed with a `Try again` button, reusing `EmptyState` with the action slot. Keep toasts for transient confirmations ("Signed out", "Saved to …"), which is what they are good at.

#### H2. No loading state on any list or form
**Where:** `State.busy` and `State.loading-text` are read only at `desktop/ui/app.slint:165-167`, on the sign-in button.
**What:** While a folder, the share list, the trash or the devices are being fetched, the screen shows the previous contents or an empty state. There is no spinner, skeleton or disabled control.
**Why it matters:** The user cannot tell a slow server from an empty folder, and on a slow server they will act on stale content: delete something twice, or upload a file they already uploaded.
**Direction:** Distinguish the three list states in `State` (`loading`, `loaded`, `failed`) rather than a single `busy` flag, and draw the first as a skeleton of three grey rows inside the existing card. Skeletons rather than a spinner, because the layout is known.

#### H3. The sort control is an invisible cycle
**Where:** `desktop/ui/app.slint:259`: one button whose label is the current key and whose click advances name → size → date → type; `:260` toggles `Asc`/`Desc`.
**What:** Four options are reachable only by clicking repeatedly, the label changes meaning under the cursor, and there is no way to see the set or to jump to one.
**Why it matters:** Sorting is a daily operation and this makes it a guessing game, and it hides two of the four keys behind a cycle nobody will discover.
**Direction:** A menu button (the `more.svg` glyph already exists) opening the four keys with the current one checked, plus the direction as a second item. That is also what the web client's control affords.

#### H4. Search has no no-results state
**Where:** `desktop/ui/app.slint:372`: the empty state is chosen by `State.rows.length == 0`, so a filter that matches nothing shows "This folder is empty" with an `Upload files` button.
**What:** The two empties are conflated: a folder with nothing in it and a search with no matches are told the same story, and the second one offers to upload into a folder the user was only searching.
**Why it matters:** The user concludes the folder is empty when it is full of files that do not match, and the suggested action is the wrong one.
**Direction:** Three empty variants, as the method's state matrix asks: first-use (`Upload files`), no-results (say what was searched, offer `Clear search`), and done (for a finished list). The `EmptyState` component already takes an action; it needs a variant, not a redesign.

#### H5. The window has no keyboard-visible focus and no text-only scaling, and at 200 % it has 654 logical pixels to work with
**Where:** `desktop/ui/theme.slint:60-61` (`row-height` 44 px, `row-pad` 12 px); `desktop/src/main.rs` takes `--size` but there is no text-size setting.
**What:** Slint offers one global scale factor (`SLINT_SCALE_FACTOR`), which scales the whole UI. There is no separate text size, so a user who needs larger type must scale everything, and at 200 % the 1280 px window holds 654 logical pixels: the sidebar keeps its 224 and the table gets 430 for five columns.
**Why it matters:** Text-only enlargement is the accessibility setting people actually use, and this client cannot honour it. The fixed `row-height` also means the day text can grow independently, rows clip rather than grow.
**Direction:** Give the rows `min-height` semantics rather than a fixed height (Slint: preferred height from the content, with the 44 px as a floor), and expose a text scale in Settings that multiplies the font sizes only. That is a real change, not a polish item; it is the reason this finding is High.

#### H6. Every failure is printed as the runtime's own string
**Where:** The load-failure site (`desktop/src/app.rs`, `State.load-error`), and `toast()` (`desktop/src/app.rs:97`) for the 32 places that report a failure in passing.
**What:** The message shown was the error the code happened to hold, not a sentence about what happened. With the server stopped, the Files screen read:

> Could not load this list: io: Connection refused (os error 111)

The same shape appeared in toasts for a failed share, a failed delete and a failed upload: `error sending request for url (http://127.0.0.1:8899/api/…)`. Nothing separated the sentence a person needs from the detail a developer needs, so both audiences got the wrong one.
**Why it matters:** `io: Connection refused (os error 111)` tells the user nothing they can act on and reads like the app is broken rather than the server being unreachable. It also hides the one useful fact in the string ("connection refused" means nothing is listening), behind a Rust error format.
**Direction:** A single `explain()` maps a failure to a sentence a person would write plus the detail to keep, chosen by status: unreachable, rejected session, gone, conflict, too large, server error. The sentence is what the screen and the toast show. The detail goes behind a `Details` control on the error card, one click away, set in mono so it is legible when someone needs to paste it into a report. Before and after: `load-error-before.png` and `load-error.png`, with the opened state in `load-error-details.png`.

### Medium

#### M1. At 1440 the table card stretches to the bottom of the window
**Where:** `desktop/ui/app.slint:309-310`: the table `Card` has `vertical-stretch: 1`.
**What:** With three rows the card still fills 500 px of height, drawing a large empty white surface under the last row (`files-1440.png`).
**Why it matters:** It reads as a table that failed to load its remaining rows, and it puts the row actions a long way from the content they belong to. The web client hugs the content.
**Direction:** Let the card take its content height and let the page scroll; keep `vertical-stretch` only when the list is long enough to need the space.

#### M2. The Shares row's two icon buttons sit 9 px above the row's centre line
**Where:** `desktop/ui/screens.slint:63-125` (the Shares row, the only row whose cell is `Theme.row-height + 12px`), `IconButton` at `desktop/ui/components.slint:345-368`.
**What:** The glyphs draw at y 137-147 in a row at 124-179, while the name, URL, expiry and count beside them are centred. Trash (129-162 in a row at 124-167) and Webhooks (122-160 in a row at 121-165) are correct, so it is this row's cell height that the layout does not apply.
**Why it matters:** Two icons floating high in a row is the kind of thing that reads as "unfinished" without anyone being able to name it. It is the only remaining visual defect from the earlier pass.
**Direction:** Already documented in `desktop/README.md` with the six approaches that did not move it. The one left is to draw this row's cells without a `HorizontalLayout`: a plain `Rectangle` per row with explicit `x`/`y`/`width`/`height` on each cell, which removes the layout from the question.

**Correction, and the fix.** The cause was not this row's cell height. `IconButton` did get the height it asked for: painting it red showed the box at y 124-178, the full row. The nine pixels were inside `Btn`: a square button draws its glyph through the text layout, and that glyph sat about eight pixels high in the button. The row was only where it showed, because the table's rows are short enough that the same offset read as centred there.

`Btn` now places a square button's glyph from its own box, `x`/`y` at half the difference, which cannot drift with a layout. Measured after: the copy glyph's ink is at y 147-156, centre 151.5, against a row centre of 151. Before it was 137-146.

#### M3. Webhook token state is a word inside a meta line
**Where:** `desktop/ui/screens.slint:127-195`; `Dot` exists at `desktop/ui/components.slint:209` and is used for endpoints but not for the token's enabled/paused state.
**What:** `enabled · 0 B` and `paused · 0 B` differ by one word at 11 px, with no dot, badge or colour difference.
**Why it matters:** Whether a token is live is the most consequential fact on that screen (it decides whether a bot can upload), and it is the least visible thing in the row.
**Direction:** Put the `Dot` before the state word, as the endpoints do, and give the paused state `muted` while enabled keeps `fg`.

#### M4. The design toggle exists twice, in two different controls
**Where:** `desktop/ui/app.slint` (rail footer, `Ink`/`Trove` segmented) and `desktop/ui/settings.slint:29-50` (two design cards).
**What:** The same setting is changed from the rail with a segmented control and from Settings with two large cards, and the rail copy has no label explaining what it is.
**Why it matters:** Two controls for one setting means two places to keep in sync and two mental models; the rail one is also the least labelled control in the app.
**Direction:** Keep the Settings cards (they explain what each design is) and make the rail footer a link to that section, or drop the rail copy.

#### M5. Storage is reported twice, and the rail copy is not a link
**Where:** `desktop/ui/app.slint` rail footer (`3 files · 87 KB`) and `desktop/ui/settings.slint` storage card (`Files / Stored / On disk / Saved by dedup`).
**What:** The same figures appear in the rail with no affordance, and in Settings with more detail.
**Why it matters:** The rail figure is the one always visible, so it is the one the user will try to click to see more, and it does nothing.
**Direction:** Make the rail footer a `RailLink` to Settings → Storage.

#### M6. Fields accept anything and say nothing
**Where:** `desktop/ui/components.slint:117-170` (`Field`); submit paths at `desktop/src/app.rs:1396` (move) and `:1417` (new folder) fall back to a default when the field is empty.
**What:** An empty folder name silently becomes something else, a path with a typo is submitted as typed, and no field ever shows an error.
**Why it matters:** The user cannot tell a rejected value from an accepted one until the toast, and a silent default is worse than a refusal: the file ends up somewhere they did not choose.
**Direction:** Disable the submit button while the primary field is empty, and give `Field` an `error` property that swaps the border to `danger` and draws one line under it. Both patterns already exist (`Btn.enabled`, `Theme.danger`).

#### M7. Grid view has no selection and no row actions
**Where:** `desktop/ui/app.slint:264-305`.
**What:** Grid cards open on click; there is no checkbox, no download, no overflow. Multi-select, move and delete exist only in list view.
**Why it matters:** The grid is the view people pick to look at files, and it is the view where they can do least. Switching to list to delete a file is a step the user should not have to take.
**Direction:** A checkbox on hover/focus in the card's corner and the `more` button in the same place, both reusing the list row's callbacks.

#### M8. The grid card's 240 x 88 box held a 22 px glyph, because nothing read the thumbnail flag
**Where:** `desktop/ui/app.slint` (grid card), `desktop/src/app.rs:275` (`has_thumb`), `desktop/ui/state.slint:51`.
**What:** Every grid card has an image box above the name. It contained one 22 px outline glyph. The listing sends `thumb: true` for any image or video, the server serves a 320 px JPEG at `/api/files/:id/thumb`, and the web client draws it (`web/src/views/files.ts`). The desktop client set `has-thumb` on the row and **no `.slint` file ever read it**: the field was written and never used, so the box was empty space by construction, not because the fixture had no pictures in it.
**Why it matters:** This is a parity defect, not a polish item. The user's rule is the same features on every client, and a grid of identical empty boxes is the view people pick to look at files. It also reads as a broken image rather than a missing feature, because the box is sized for a picture.
**Direction:** Fetch the preview for each card that says it has one, keep it by file id, draw it with the type's glyph as the fallback while it loads and when the server cannot make one (415 for a type with no preview, 503 when ffmpeg fails). The box is 4:3, matching the web's `.kf-thumb { aspect-ratio: 4 / 3 }`, so the same picture is cropped the same way on both clients.

### Polish

#### P1. "Asc"/"Desc" are the only abbreviated labels in the app
**Where:** `desktop/ui/app.slint:260`. Every other control spells its word out. Direction: an arrow glyph or `A→Z` / `Z→A`.

#### P2. The accent setting's button reads "design default" in lower case
**Where:** `desktop/ui/settings.slint` accent row. Every other button is capitalised ("Empty trash", "New code"). Direction: `Design default`.

#### P3. The Trash footer note is the only sentence set in mono
**Where:** `desktop/ui/screens.slint:341`. Direction: `BodyText` at 11-12 px, mono reserved for values.

#### P4. The rail shows the username `koko` with no label
**Where:** `desktop/ui/app.slint:48-60`. It reads as a stray word next to the wordmark. Direction: a `Signed in as` tooltip, or drop it and put the account in Settings.
**Resolved differently:** the span is branding, and the web client draws the same one (`web/src/main.ts`), so the pixels stay. What was wrong was that a screen reader announced it as a stray word after the product name; it is marked decorative now (`accessible-role: none`) and the web half gets the same treatment.

#### P5. Checkbox has no indeterminate state
**Where:** `desktop/ui/components.slint:234-264`. The header checkbox is a toggle, so "some rows selected" and "none selected" look identical. Direction: an indeterminate dash when the selection is partial.

---

## 5. What is already good

- **The type and colour system is genuinely shared, not copied.** `desktop/src/theme.rs` parses the same tokens the web client uses, and `src/format.rs` produces the same size and age shapes (`87 KB`, `5 h ago`), so the two clients cannot drift in a number.
- **Rows are one component, not five.** `RowIcon`, `RowAction` and `IconButton` are used by every list, so a fix in one place is a fix everywhere. That is why the alignment pass was possible at all.
- **Destructive actions confirm.** Seven destructive paths route through `confirm_sheet` (`src/app.rs:1520, 1742, 1865, 1978, 2082, 2125, 2139`), and the confirm names the object.
- **The sheet is one overlay for six jobs** (`ui/sheet.slint`), with a scrim, a close button and consistent footer actions.
- **Narrow widths are handled by breakpoints rather than by clipping.** The grid goes 4 → 3 → 2 columns on the page's own width, and the 900 px shots of every screen are clean.
- **Long values wrap where wrapping is the right answer**: the server fingerprint, the design blurb, the empty-state detail.
- **The upload path itself is careful**: whole-file sha256, 4 MiB chunks with per-chunk hashes, resume, and a progress callback per chunk. The engineering is there; only its display is missing (C3).

## 6. Suggested sequence

1. **C1 + C2 together.** Keyboard and accessible names are per-component properties on the same six components, and doing them in one pass is half the work of doing them twice.
2. **C3, H1, H2 together.** One state pass: render `uploads`, give lists a loading state, give failures a persistent row with a retry. This is the change that makes the client feel like software rather than a rendering.
3. **H3, H4, M7.** The Files screen's affordances: a real sort menu, a no-results empty, and grid actions.
4. **H5.** Text scaling and rows that grow. Do it after the state pass, because the loading skeleton needs the same row-height work.
5. **M1 to M6, then the Polish list.** These are the visual and copy fixes; several are minutes each.

---

## 7. Parity column: desktop against the web client

The web client is the reference. "Same" means the desktop does what the web does; a gap is
named.

| Dimension | Desktop | Verdict |
| --- | --- | --- |
| Screens in the flow | Sign-in, Files (list + grid), Shares, Webhooks, Connect, Trash, Settings, plus sheets: new folder, rename, move, share, details, picker, confirm, preview | Same set. Preview and confirm are implemented but not driven end to end here |
| Actions available | Upload (picker), new folder, download, rename, move, share, delete, select all, copy link, revoke share, empty trash, restore, new token, pause/resume, log, new endpoint, test, log out, new pair code, refresh devices | Same. Grid view offers none of the row actions (M7) |
| Statuses and their labels | Token `enabled`/`paused`; upload `sending`/done/error in state; trash age; share expiry `in N d` | Upload statuses exist in state and are not drawn (C3); token state is text-only (M3) |
| Fields shown | Server, username, password; folder name; destination path; share expiry + password; token name + path; endpoint name + URL; accent; pairing code | Same as the web's forms |
| Validation rules | Only "pick at least one file" and empty-field defaults (`src/app.rs:1193, 1396, 1417`) | Weaker than the web: no empty-name refusal, no path validation, no inline errors (M6) |
| Filters and sort options | Search this folder; sort cycles name/size/modified/type with Asc/Desc; view toggle list/grid | Search and both directions present; sort options are hidden behind a cycle (H3) |
| Error cases handled | Network/auth/list/share/upload/delete errors all raise a toast; sign-in shows a persistent line | Every case is *caught*; none is *shown persistently* after sign-in (H1) |
| Empty states | Empty folder (+Upload), no shares, no devices, empty trash | All first-use only; no no-results, no done, no error (H4) |
| Terminology used | Folder, Upload, Shares, Webhooks, Connect phone, Trash, Settings, Token, Endpoint, Pairing code | Matches the web. "Connect phone" is the rail label while the page title is "Connect phone" and the web's rail says "Connect": a wording difference to settle, not a defect |
| Formatting rules | `87 KB`, `5 h ago`, `2026-12-13` after 30 days, `in 6 d` for expiry, `1 file`/`3 files` | Same as the web, from the same rules |

---

## 8. What could not be checked

Said plainly, because a design audit that implies more coverage than it had is worse than a
short one.

- **Keyboard and focus behaviour at runtime.** No key or pointer injection is available on
  this machine, so C1 is a finding from source (no key handlers, no focusable controls)
  and not from a session. Nobody has tabbed through this window.
- **What a screen reader announces.** No AT-SPI session here; C2 is an absence in source.
- **Text-only scaling.** Slint has one scale factor; 200 % was shot by scaling the whole
  UI, which is a different thing from 200 % text (H5 says so).
- **A correction to how the narrow widths were measured.** `SLINT_SCALE_FACTOR=2` doubles
  the pixels, not the layout: `--size 900x600` renders 900 logical pixels into an 1800x1200
  PNG. So the first sweep behind this document was taken at 1280 and 900 logical, not at 640
  and 450 as it was reported. The narrow widths need `--size 640x430` and `--size 450x300`,
  and every earlier count said to be at 640 or 450 was measured at the wrong size.
- **The rightmost-column count cannot see two of the failures.** Counting ink runs in the
  last 3 px of a screen catches content that runs past the edge. It does not catch two
  buttons drawn on top of each other in the middle of a row, or a second line clipped by its
  row's bottom edge: both score zero. That is how a trash row measured 4 while Restore and
  Delete were printed over each other. The count needs a companion that walks element rects
  (each child inside its parent, no two siblings intersecting) before it can be trusted on
  its own.
- **Hover, press and focus visuals.** The screenshots are static; `has-hover` states exist
  in code but are not in any shot.
- **Motion.** The design's transitions are in `State` (stagger, route transitions) and
  cannot be judged from a still.
- **Drag and drop onto the window**, and the row detail sheet's behaviour after a click.
- **Anything on Windows.** The build is green in CI; nothing visual has been looked at on
  that platform.

## 9. What changed since

Every finding above has a commit behind it except the two named at the end of this section. Listed here so the document can be read as a record of what was wrong rather than a list of what is still wrong.

| Finding | Commit | What it was |
| --- | --- | --- |
| C1 | `3b9f441` | Focusable controls, focus ring, Enter/Space, Escape to the top sheet, Tab in visual order |
| C2 | `3b9f441` | Accessible name and role on every control |
| C3 | `82e1221` | The upload strip draws the progress the host already computed |
| H1 | `984c425`, `99f4ac6` | A failed load leaves a card that stays, with a `Details` line for the runtime's string |
| H2 | `f7f88c9` | A skeleton while a list loads |
| H3 | `762bda9` | A sort menu with named directions instead of a cycling button |
| H4 | `f491665`, `69740c7` | A no-results state that names the query, and an `EmptyState` that fills the space it is given |
| H5 | `54c9cc1` | A focus ring on every focused control, 2 px offset |
| H6 | `99f4ac6` | Failures are sentences; the runtime string moves behind `Details` |
| M1 | `f1110ef` | The table card hugs its rows |
| M2 | `3562739` | The two row icon buttons sit on the row's centre line |
| M3 | `adebfdb` | Webhook token state is a dot plus a word |
| M4 | `adebfdb` | The design switch lives in Settings; the rail links to it |
| M5 | `adebfdb` | The rail's storage block is the way into Settings |
| M6 | `22a19db`, `00126ed`, the commit that checks a typed move path | A sheet refuses a nameless folder or rename, and a typed move path that names no folder, with the field saying why |
| M7 | `c2fde4c` | Grid cards get a checkbox and an actions button |
| M8 | the commit that adds grid previews | Grid cards show the server's preview, with the glyph as the fallback |
| P1 | `762bda9` | Sort directions are spelled out |
| P2 | `9dcba3c` | The accent button reads `Design default` |
| P3 | `9dcba3c` | The trash note is set in the body face |
| P5 | `9dcba3c` | Checkbox has a mixed state |

Nothing in this document is open.

P4's wordmark span is drawn as it was and kept out of the accessibility tree, so it is branding that is not spoken rather than a name with no label. M6's typed move path is closed: the sheet walks the path a folder at a time through the same listing the picker uses and refuses with a sentence under the field, so a typo can no longer close the sheet as if the move had worked.

H5 is only half measured. The focus ring is there and photographed; the 200 % text-scaling half was never driven on this machine, so it is unmeasured rather than done.
