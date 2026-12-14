# What a person reads when something fails

A sweep of every place an error string can reach someone on the web client and the server:
one row per site, with the line it lives on, what it used to show, and what it shows now.
The rule is the same everywhere:

- **The server's own sentence** is shown, because the API writes its errors for a person
  (`{ error: "bad_json", message: "The request body was not valid JSON." }`).
- **A sentence this client threw on purpose** is shown, because it was written to be read.
- **Anything else** — a `TypeError`, a `ReferenceError`, a worker's `"Script error."`, a
  thrown non-Error — is a bug in this code. It goes to the console, where it helps
  whoever fixes it, and the screen gets the caller's sentence, because a stack trace only
  alarms someone who cannot act on it.

The web half of that rule is one function, `personMessage(err, fallback)` in
`web/src/ui.ts`, and it is covered by `web/test/messages.test.ts`.

## Web client: changed

| Site | Used to show | Shows now |
| --- | --- | --- |
| `web/src/ui.ts:210` `failureNotice` | `err.message` for any error, so a `TypeError` printed its own text | `personMessage`, with the error code beside it |
| `web/src/router.ts:53` screen load failure | the raw message in a mono line | the server's sentence, or "Something on this screen failed…" and the detail in the console |
| `web/src/upload.ts:138` progress lookup failed | the raw message inside the notice | the same notice with a readable reason |
| `web/src/upload.ts:177` transfer failed | the raw message as the row's error | `personMessage` with "The upload failed. Try again." |
| `web/src/upload.ts:54` hash worker crashed | the browser's `"Script error."` | "This browser could not read the file to hash it.", detail logged |
| `web/src/worker/hash.ts:16` worker caught an error | the raw message posted to the page | a sentence, detail logged in the worker's console |
| `web/src/views/files.ts:21` folder did not load | the raw message, or a bare fallback | `personMessage` |
| `web/src/views/files.ts:418` preview could not be read | the raw message after a colon | a sentence, then the readable reason |
| `web/src/views/files.ts:547` share could not be created | the raw message | `personMessage` |
| `web/src/views/login.ts:22` sign-in failed | the raw message | `personMessage` |
| `web/src/views/webhooks.ts:194` token could not be created | the raw message in a toast | `personMessage` |
| `web/src/views/webhooks.ts:235` endpoint could not be added | the raw message in a toast | `personMessage` |

## Web client: already clean, and why

| Site | Why it was already right |
| --- | --- |
| `web/src/api.ts:63` `request` | Turns an HTTP failure into an `ApiError` carrying the server's sentence, and an offline or timed-out fetch into its own sentence. This is the reason most call sites were only ever passing a sentence along |
| `web/src/views/connect.ts` countdown | "expired, make a new code" is authored, and the timer stops when its line leaves the page |
| `web/src/views/shares.ts`, `webhooks.ts` rows | status text comes from the server (`delivered`, `dead`, `HTTP 404`), which is the fact, not an exception |
| `failureNotice`'s detail line | prints `error <code>`, a code a person can quote, not an exception |

## Server: already clean, and why

| Site | Why it was already right |
| --- | --- |
| `server/src/app.ts:55` | An `HttpError` carries a sentence written for a person and passes through unchanged |
| `server/src/app.ts:57-70` | A raw exception is *classified* (ENOSPC, EACCES, EROFS) and answered with a fixed sentence — "The disk is full. Nothing was saved for this request." — while the original goes to the log |
| `server/src/http/webhooks.ts:91` | The message comes from `assertSafeTarget`, whose errors are authored: "not a valid URL", "private host blocked", "the host did not resolve in 5 s" |
| `server/src/ftp/server.ts:318` | The `550` reasons in that path are authored: "already exists", or the reason the name cannot be stored |
| `server/src/thumbs.ts:29` | The raw ffmpeg error is logged, and the response is an authored 503 sentence |

## The one deliberate exception, now rendered properly

`server/src/webhooks/dispatch.ts:95` and `server/src/http/webhooks.ts:161` store the raw
network error in a delivery's `last_error` ("connect ECONNREFUSED", "HTTP 502"). That text
is the diagnostic the owner of the bot needs, so it is kept — and it was the one field the
delivery log selected and never showed, so a delivery that died said "dead" and left you to
guess.

`web/src/views/webhooks.ts` now renders both halves, the way the desktop client's error card
does: a written sentence first — "The target answered HTTP 502.", "The target refused the
connection.", "The target did not answer in time.", "The target's host name could not be
found." — and the exact text behind a `details` disclosure whose summary says **Raw error**.
A person reads a sentence; a bot owner who needs the string can open it.
`docs/design-audit-shots-web/delivery-log.png` is a real dead delivery from a real endpoint
(the seeded Backup bot answering 405): "The target answered HTTP 405." with "Raw error"
underneath it.

## Promises the code does not keep

The same sweep, for controls whose state says something the handler does not. Every
disabled state in the web client, and whether a person can see why:

| Site | Verdict |
| --- | --- |
| `web/src/views/files.ts:154,160` Share and Move with only folders selected | Already right: both are disabled **and** carry `aria-describedby` pointing at the visible line "A folder has no share link and cannot be moved from here. Trash still works on it." |
| `web/src/views/login.ts:16` sign-in submit | Already right: the label becomes "Signing in…" while it runs and returns to "Sign in" after |
| `web/src/ui.ts:299` a sheet's action button | **Fixed.** It greyed out while its work ran and kept its label, so on a slow server Save looked like a dead click. It now reads "Save name…", carries `aria-busy="true"` for a screen reader, ignores a second click while busy, and restores both on the way out. `docs/design-audit-shots-web/sheet-busy.png` is the state with the request held open by a delayed fetch |
| `web/src/ui.ts:271` the focus trap's selector | Not a control: it excludes disabled elements from the Tab cycle, which is what keeps a keyboard user out of a button that cannot be pressed |

Three controls whose whole value is a visible state change were measured rather than read,
by clicking them in the real client and reading the thing that should have changed
(`scripts/contrast-sweep/capture.mjs` now takes a `probe` selector for exactly this):

| Control | Before | After the click |
| --- | --- | --- |
| Webhooks, disable a token | badge reads `on` | badge reads `off` |
| Trash, Restore a file | the row is there | the row is gone, one toast |
| Connect phone, New code | code `B9539F2976` | code `B60C4C2034` |

The other shape, a label that promises an action the handler does not perform, was checked
on every control that could be mistaken for one: the toolbar's Zip button downloads the
folder, Refresh devices re-reads the device list, Test delivers a real ping and reports
its status, Copy link reports whether the clipboard took it, and Export all and Backup all
files each ask before they start. No further mismatches were found.

## One failure, one notice

The same failure can reach the notice region twice: once from the handler that saw it and
once from the `unhandledrejection` listener in `web/src/main.ts`. Two identical banners for
one problem is a second thing to dismiss, not a second piece of information, so `notify()`
in `web/src/ui.ts` now returns the existing notice when the newest one has the same title
and tone. A different sentence is still its own notice. Both cases are pinned in
`web/test/messages.test.ts`.

Two more things were wrong in the same offline state, both found by driving the real client
with the network cut:

- The drop area said "A large upload carries on where it stopped if the connection
  drops." That is false in the way that matters: an interrupted transfer needs the same
  file dropped again before it continues from the last chunk the server kept. It now says
  exactly that.
- The transfers panel counted a failure as something still on its way: one failed upload
  read "0/1 uploaded". It now reads "0 of 1 uploaded, 1 failed", and "2 uploaded" when
  they are all done.

`docs/design-audit-shots-web/offline-390-before-after.png` and `offline-1440-before-after.png`
are that state before and after, with the chunk requests rejected in the page so the failure
is real rather than staged.

## The upload that finished into a stale list

Chasing the offline shots turned up a promise the client did not keep at all. A dropped file
uploaded, the transfer row said it was done, and the file list did not change: the new file
was on the server and invisible until the next page load.

Measured in the real client, one synthesised drop of a 300 KB file at 1440, then a reload of
the same folder:

| | File rows after the drop | File rows after a reload |
| --- | --- | --- |
| Before | 5 | 6 |
| After | 6 | 6 |

The cause was `web/src/views/files.ts`: the uploads subscription refreshed the storage
figures and nothing else. It now re-reads the listing once per finished transfer, keyed by
the transfer's own key so the re-render's fresh subscription does not ask for another one.
`docs/design-audit-shots-web/upload-refresh.png` is the list after the drop with no reload.

Two notes on the search, because both cost time and one was a wrong turn of mine. The first
attempts concluded that a synthesised `DataTransfer` drop could not be driven from the
harness, since the row count never moved. That was wrong: the drop worked every time and the
stale list hid it. A reload after the drop is what separated the two explanations. And the
drop area is width-independent, so the row count differing between 1440 and 390 in the
harness was the *previous* item's upload landing, not a layout bug.

The settings storage panel needed no fix and was already clean at both widths. At 360 the
figures reflow to 2x2; at 1440 the four figures and the trash note sit on one row and the
by-type list keeps its order. Nothing clips at either. `docs/design-audit-shots-web/settings-360-storage.png`
and `settings-1440-storage.png` are those states.

## Every action that changes the list has to re-read it

The upload fix above was one member of a family, so each member was checked the same way: do
the thing, count the file rows, reload, count again. A disagreement between those two counts
is the same bug in a different room.

| Action | Rows after the action | Rows after a reload |
| --- | --- | --- |
| Drop a file (before the fix) | 5 | 6 |
| Drop a file (after the fix) | 6 | 6 |
| Move a file to trash from its row menu | 4 | 4 |

Every user-initiated mutation ends in `await refresh()`, which re-reads the folder and the
storage figure: trash from the selection bar and from a file or folder menu
(`web/src/views/files.ts` 186, 486, 508), rename (496), new folder (407), move (582), and in
`web/src/views/trash.ts` empty trash (19), restore (43, 56) and delete forever (59). Shares
re-read the share list after revoke and after create (`web/src/views/shares.ts` 57, 97).

The member that was genuinely open is a file that arrives from somewhere else: a bot upload,
or the same person on another device. The page had no way to know, so the list could be
minutes old while it sat in a background tab. It now re-reads the current folder once when
the tab becomes visible again and once when the window regains focus
(`web/src/views/files.ts`), and nothing on a timer: measured by dispatching `focus` on a
loaded folder and counting the requests the page made to `/api/files`, which went from 3 to
4, one re-read and no more.

A live list would need a channel the server does not have. There is no SSE and no WebSocket
anywhere in `server/src` or `web/src`; the only outbound eventing is the webhook delivery
path, which signs each payload with the token secret for bots (`server/src/webhooks/sign.ts`).
The path to a push, when it is worth building, is that signed stream pointed at the browser
rather than at a bot URL, and it is recorded in `docs/ACCEPTANCE.md` rather than built here.

The last raw-text site was the Test button on a webhook endpoint
(`web/src/views/webhooks.ts:81`), which put the server's `res.error` straight into the toast:
"Ping failed: <whatever the endpoint or the socket said>". It now says "Ping failed (500). The
endpoint did not accept it." and a ping that throws goes through `personMessage` like every
other failure, so a TypeError's text cannot reach the toast. What the endpoint itself said is
still the bot owner's diagnostic, and it is where it belongs, in the delivery log behind its
Details disclosure. Pinned in `web/test/messages.test.ts`.

## The other four screens, at both widths

Webhooks, Shares, Trash and Connect at 360 and 1440, with the same two questions as above:
does any panel disagree with the rest of the screen, and does raw text reach a person.

Already clean at both widths: Shares (a row keeps the file, the URL, the password pill, the
expiry and the download count at 360; the name takes an ellipsis, which is the one thing a
narrow column has to do) and the Trash table and its empty state.

Four defects, all fixed and photographed.

- **Webhooks at 360.** The token row truncated to "Tele…" and "whk_…", so the folder the
  token writes into, its size cap and its expiry were not on the screen at all. The row
  wraps now and the scope line breaks instead of being cut.
  `docs/design-audit-shots-web/webhooks-360-scope.png`
- **Webhooks, the expiry wording.** The row read "expires just now" for a token good for 30
  days: `relativeTime()` describes the past, so a future timestamp is a negative age and
  comes back as "just now". The future case now uses `timeUntil()`, the helper the share rows
  already used, and reads "expires in 29 d". Measured against the seeded token, `expires_at`
  1799852031 with the clock at 1797260036.
- **Webhooks, the expired state.** A token past its expiry kept the badge "on" while the
  server answers it with 403 "This webhook token has expired." The badge reads "expired" and
  the line reads "expired <when>" once the moment has passed.
- **Connect, the code and the device list.** When the pairing request failed, the page kept a
  blank card and an empty "Paired devices" heading with no message at all; the 1440
  photograph of the sweep is that state. The box says "Making a code…" before the answer
  arrives, and a failure now says "The server could not be reached. Check the connection and
  try again." inside the box, with the same treatment for the device list. Shot with the
  pairing request rejected in the page: `docs/design-audit-shots-web/connect-fail-360.png`;
  `connect-1440.png` is the same page once the code loads.
- **Trash at 360.** The Deleted column is hidden below `md`, so a row lost the one fact the
  header promises ("stay 30 days"). The meta line carries it now: "900 B · deleted just
  now". `docs/design-audit-shots-web/trash-360-deleted.png`

## A page that ends at its own sentence

`/login` while already signed in was one line in `web/src/main.ts`, "You are signed in.", on an
otherwise empty page: the nav was the only way out of it, and nothing said where to go. It
now carries an "Open files" button. `docs/design-audit-shots-web/login-signed-in-360.png`

## Files and Settings at both widths

**Files at 360.** The search box was squeezed to 120 px while the sort select kept a fixed
132 px, so the field cut its own placeholder to "Search this fol", and Zip wrapped alone onto
a third line. On a phone, finding the file is what that row is for, so search takes a
full-width row below `md` and the sort, view and Zip controls share the next one. At 1440 the
row is unchanged. `docs/design-audit-shots-web/files-360-toolbar-before.png` and
`files-360-toolbar-after.png`.

**Settings at both widths.** Already clean and no fix needed: every section stacks at 360
with its description intact (Design, Theme, Neutral scale, Accent, Density, Motion, Storage,
Export and backup, Danger zone), the storage figures reflow to 2x2, and at 1440 the same
sections sit in one column with their controls on the right. `settings-360-storage.png` is the
360 state.

**Counts written like form fields.** The screens said "1 file(s)", "1 item(s)", "0 folders",
and a trash footer that read "1 file and 0 folders". One helper now writes counts as
sentences, `countOf(n, one, many?)` in `web/src/ui.ts`, and the seven sites that built them by
hand use it: the settings trash note and backup confirmation, the selection bar, the upload
toast, the move toast and its failure sentence, and the trash footer, which drops the empty
half instead of saying zero. Pinned in `web/test/messages.test.ts`.

## The three states, page by page

**Empty** was already there on every list: Files ("This folder is empty" / "No matches here"
with an Upload button), Shares ("No share links" with Create a link), Webhooks ("No tokens
yet", "No endpoints", each with its own button), Trash ("Trash is empty" with Open files),
Connect ("No devices paired" with the two steps), Settings (no empty state to have). The
buttons in those states all do the thing they name.

**Error** is the router's job, and it does it once for every screen: a failed view renders
"This screen could not load", the sentence the failure carried, and a Try again button
(`web/src/router.ts`). What it could not cover was a screen that fails *after* it has drawn,
which is how Connect ended up blank, and that is fixed at the source: the code box and the
device list now say what went wrong where they stand.

**Loading** did not exist. Every screen reads its data before it draws and the router clears
the outlet first, so between the click and the answer the page was blank, and on a slow link
a blank page reads as a dead one. The router now puts a "Loading…" line in the outlet before
it awaits the view and takes it away when the view has drawn or failed. Measured by delaying
`/api/shares` by six seconds and reading the page 1.6 s in: the line is present, visible, and
`role="status"` so a screen reader hears it. `docs/design-audit-shots-web/loading-360.png`

A request that runs past the client's own timeout already says so in a notice above the page:
"The server did not answer in time. Check the connection and try again." with the error code
underneath, and it is dismissible. `docs/design-audit-shots-web/timeout-notice-360.png`

## The copy that was generated rather than written

`countOf()` covered the counts. The rest of the sweep, one pass over every string a person
can read in `web/src` and every message the server sends:

- **The server's own sentences.** `server/test/messages.test.ts` now reads every
  `errorResponse(...)` and `new HttpError(...)` in `server/src` straight out of the source and
  fails if one does not end in a full stop, carries an errno or a SCREAMING_CONSTANT, leaks
  `undefined`, or is a bare code like `not_found`. 40 messages, all of them sentences, which
  is the property the client relies on when it shows an `HttpError` message as it is. It also
  pins the five a person meets most often, so a reword that loses them is caught.
- **A device's platform.** The paired-device row printed the word the app sent, so a phone
  read "android · paired just now". It reads "Android", and "iOS" where it used to read "ios".
- **The last hand-built count.** The move-to-trash confirmation said "1 folder(s) and
  everything in them"; it uses `countOf()` like the rest now.

Nothing else in the sweep was generated: toasts interpolate counts (through `countOf()`), a
status or a name, never a raw enum, and the remaining interpolations in the client are file
names, paths, bytes and relative times.

The same shape one screen over: a wrong address rendered "That page does not exist." and
nothing else, with no way back into the app. It offers "Open files" now.
`docs/design-audit-shots-web/not-found-360.png`


The public share page, which a stranger reads, printed the file's MIME type as it came from
the server: "2.9 KB · application/pdf · expires 12/21/2026". It reads "2.9 KB · PDF" now, with
Image, Video, Audio, Text and Zip for the common families and "File" for anything else. Its
three failure states were already written for a person and needed nothing: the password form
("This link is protected", "Enter the password the sender gave you."), the expired link and
the missing one, each with the server's sentence underneath.
`docs/design-audit-shots-web/share-page-360.png`
