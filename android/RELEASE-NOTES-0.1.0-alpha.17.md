# KFiles 0.1.0-alpha.17

This build is alpha.16 plus one line. Tag it and the notes are the same notes, because
nothing else changed; what changed is written first.

## Since alpha.16

- **The share row says "no expiry" again, in lower case.** The strings move turned that
  row's state line into a plural resource and gave it the expiry picker's wording,
  "No expiry", with a capital N. The instrumented run on the alpha.16 tag failed
  `NumbersMatchServerTest.sharesShowExpiryDownloadsAndPassword` on exactly that, which is
  the alpha.16 page's known issue. The row and the picker are two strings again, each
  with the words it had before the move.

The rest of this file is what alpha.16 shipped, unchanged.

# KFiles 0.1.0-alpha.16

Everything since alpha.15. The phone work is a design pass over the audit at
`docs/design-audit-alpha15.md`; the server and web work is the list the code-quality
pass kept as it went. What was measured on a device and what was only compiled is
stated at the end, because this release changed more than the last one did.

## Fixed on the phone

- **Every control is at least 48dp.** The checkbox was a 16dp box drawn inside a 16dp
  row, and the icon buttons were 34dp. Both now sit inside a 48dp touch target: the
  checkbox through `toggleable` with `Role.Checkbox` and its own semantics, the icon
  button through a `touch` parameter that leaves the drawn size at 34dp where the
  toolbar asks for it. The 48dp target cost the file name width, which is why the
  name is two lines now.
- **Nothing breaks at 200% text.** The bottom bar's labels broke mid-word because a
  bare 10sp `Text` had no line limit; they ellipsize on one line and the bar itself is
  at least 48dp tall. The badge no longer clips: `KfBadge` carries `heightIn` instead
  of a fixed 20dp, so "password" stays inside its pill.
- **A file row has one action and its name.** The row used to carry three 34dp buttons
  and a checkbox before the name's weight, so at 200% the name had nothing left. One
  action stays on the row and the rest moved into the file's sheet.
- **The file sheet is the file's facts, and one place to act.** Opening a file shows
  size, type, path, created, modified and sha256, then Download, Copy link, Share link,
  Rename and Move to trash. The sheet that used to hold Rename and Delete is gone;
  Rename has its own dialog. Before this, the row and its "Preview" button opened the
  same sheet, which is the duplicate the audit found.
- **Dividers and outlines are visible.** They were drawn with a token that measured
  1.26:1 light and 1.23:1 dark. `lineStrong` measures 3.1:1 on dark, and the row
  dividers and control outlines use it.
- **Rotation keeps the screen.** Tab, path, query, sort, grid-or-list and the selection
  are `rememberSaveable`. Rotating on Settings lands back on Settings; before this it
  landed on Files with the selection empty.
- **Landscape has a rail.** Above 600dp of width the bottom bar becomes an 88dp column
  on the left and the content column is capped at 600dp and centred. At 1280x720 the
  phone layout showed exactly one row of files.
- **The design decides with tokens, not branches.** Twenty-six `if (!plain)` branches
  in the screens became four tokens on `KFilesTokens` — `eyebrow`, `pinned`,
  `statusMono`, `rowRules`. A third design sets four booleans and inherits the rest.
- **Every screen's header is `KfHeading`.** Connect, Backups, Shares, Trash, Webhooks
  and Settings now get the eyebrow, title, subtitle and their action in the same place.
  Files keeps its own title row because it carries the chevron and the crumb trail.
- **Moving a file to the trash is one tap with an Undo.** The sheet used to confirm the
  delete and then leave no way back, in a product whose trash keeps files for the
  retention period. The sheet's Move to trash calls the server and the snackbar offers
  Undo, which restores it. The multi-select Trash button does the same for the whole
  selection. Folders keep their confirm dialog, because deleting a folder takes
  everything inside it.
- **A failed request says a sentence, not an exception.** One helper picks the words: a
  server-authored refusal passes through unchanged ("That folder already exists"), a
  network failure becomes "no connection to the server", anything else "something went
  wrong", and the throwable goes to the log where a bug report can find it. This covers
  every place that used to interpolate `e.message` into a snackbar or a notice line.

## Changed on the phone: the words live in strings.xml

Every user-visible sentence and label in the app now comes from
`android/app/src/main/res/values/strings.xml`, and counted nouns go through Android
plurals: the selection count, the trash undo label, the trash summary, the on-disk
trash total, "checked just now: N paired devices", the download count on a share row,
the item count in the empty-trash confirm, the moved-files count, and the upload row's
status line. Before this the app could say "1 files" and had a literal "item(s)". No
sentence's wording changed while it moved.

The nav label is now read from the destination enum itself, so the bar and any other
place that names a destination cannot drift apart. An unused `dayLabel` function, which
held the only remaining hardcoded "Today"/"Yesterday", was deleted rather than given a
context it did not need.

## Fixed on the server and the web client

- **A save that could not be read no longer looks saved.** A setting saved with a body
  the server could not parse answered 200 and changed nothing. It answers 400 and says
  the body was not valid JSON.
- **One corrupt row no longer takes a screen.** The activity list, the webhook endpoint
  list and the delivery log answered 500 for every row when one row would not parse. The
  bad row is named in the log and skipped, and the rest of the list renders.
- **A thumbnail the server could not make is the server's fault, and now says so.** It
  answered "no thumbnail for this file"; it answers 503 `thumb_failed`. A type that has
  no thumbnail still answers 415.
- **"Link copied" no longer lies.** It could appear when the browser had blocked the
  copy and the clipboard was empty. It now says the copy did not go through and asks you
  to select the link.
- **A preview that fails says so instead of "Loading..." forever.**
- **An upload whose saved progress cannot be read says so.** It used to restart from the
  first chunk without a word; the transfer row now says the progress could not be read
  and that it is sending from the start.
- **An FTP client gets the reason.** A folder that already exists and a name the server
  cannot store used to share one "550 Could not create directory"; each now gets its own
  answer.
- **A webhook that could not be queued names the event in the log.**
- **The line that explains a 500 is always logged.** The reason for a server error was
  only logged behind a debug flag, while the failure itself was always logged.
- **A host that never resolves no longer holds delivery open.** Resolution gives up after
  five seconds and the delivery is retried.
- **The pairing code's countdown stops when you leave the screen.**
- **Every request has an end.** Thirty seconds for a call, five minutes for an upload
  chunk and for the step that assembles a finished upload, and the screen says the server
  did not answer in time.
- **`400 bad_json` for an empty or unreadable body** on the endpoints that need one,
  where it used to be `400 bad_request`.

## What was measured, and what was not

Measured on the emulator (720x1280 at 320dpi, and 1280x720 for landscape), by looking at
the screen and at the pixels:

- The two criticals, at 1.0x and 2.0x text: the file row keeps its name on two lines and
  one action, and the bottom bar's labels ellipsize instead of breaking mid-word.
- The file sheet with the facts and its five actions; the share row with Copy and its
  overflow; the landscape rail; the tokens (Ink draws no eyebrow and no pinned strip,
  Trove draws both); and the `KfHeading` headers on Settings and Shares.
- The row divider colour, measured at 3.1:1 on dark rather than judged by eye.
- Rotation from Settings back to Settings.

The instrumented run on the alpha.16 tag exercised the app with the strings move in
place: sixteen tests ran, fifteen passed, and the one failure was the share row's
wording, fixed here. That run covers the app running and its numbers matching the
server. It does not touch the trash undo: no test taps Move to trash and then Undo, so
that item is still verified only by the compiler and by reading the code, and this file
says so rather than implying the capture covers it.
