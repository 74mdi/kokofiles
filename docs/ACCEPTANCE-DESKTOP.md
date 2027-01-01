# Desktop parity: every web route and state, and what proves the desktop's

`docs/ACCEPTANCE.md` does this for the server and the two mobile/web clients. This is the
same table for the desktop client: one row per thing the web client can do, what the
desktop does instead, and what actually proves it. **A row with `nothing` in the evidence
column is the work.** Rows are taken from the web's own routes (`web/src/main.ts:168-179`)
and from each view's controls, not from memory of the screens.

Evidence kinds, in descending order of worth:

- `probe:NAME` - a flag on the binary that drives the flow and prints or photographs it.
- `pic:FILE` - a frame that was looked at, in `/downloads/` when it was sent.
- `test:NAME` - a unit test in `desktop/src`.
- `audit` - the six-size layout run (`--screenshot`, 320x400, 400x400, 450x300, 640x430,
  900x600, 1280x860, all 0 unexplained and 0 known).
- `nothing` - unproven. This is the list.

## Every screen, and what backs it

The list, for anyone who wants to know where the desktop stands without reading the tables
below. Evidence is the same vocabulary the rest of this file uses.

| Screen | Web | Desktop | Backed by | Open |
| --- | --- | --- | --- | --- |
| Sign in | `/login` | `login` view | `probe:--login-probe`, frames at 900x600 and 320x400, `audit`, `probe:--login-refused-probe` (a password the server refuses: the page carries the server's own sentence, "That password did not work.", the window stays on the sign-in page, and no session file is written), `pic:login-refused.png`; sign-out and sign-in again are `probe:--account-probe` ("ok sign out: the window is on the login page", "ok sign out reached the server: it says signed in is Some(false)", "ok sign back in") | - |
| Files, list | `/files`, `/files/*` | `files` view | `probe:--nav-probe`, `--search-probe`, `--sort-probe`, `--select-probe`, `--upload-probe`, `--zip-probe`, `--move-probe`, `--copy-probe`, `--save-probe`, `--resume-probe`, `--refuse-probe`, `--dialog-probe`, `--gone-probe` (a 410), `--error-probe` (the load error and its retry), `--name-probe` (a name with an emoji, a zero-width joiner and a combining acute: the server stores it, the list shows it, and the row's Download lands it in Downloads under the same name with the bytes intact), `--pagination-probe` (a folder of 2001 files: 2000 rows and the notice, "Showing the first 2000 of 2001 items. Move some into folders to see the rest."), `audit`, `pic:pagination.png` | - |
| Files, grid | `/files` in grid mode | `files-grid` view | `probe:--grid`, `audit`, coverage floor 26, `probe:--card-clip-probe` on the tiles | - |
| File sheets | the web's dialogs | six sheets | `probe:--screenshot` with `--audit-fixture`, the clip check on the panel | - |
| Previews | preview modal: text, PDF, video | preview sheet, server thumbnails; a PDF or a video opens in the desktop's own application | `probe:--preview-probe`, `probe:--open-probe`, `pic:open-sheet.png`, `probe:--preview-gone-probe` (a file deleted while its sheet is open: the sheet's Download says the server's "No such file.", the sheet closes, nothing lands in Downloads) | - |
| Shares | `/shares` | `shares` view | `probe:--copy-probe`, `--options-probe`, `--revoke-probe`, `--expired-probe` (a link already past its expiry reads "expired" in its own row), frames | - (the server cannot refuse a revoke: `DELETE /api/shares/:id` is an UPDATE and answers `{ok:true}` whether or not the row was there, so the only refusal is a session or server failure, which the client surfaces as the toast `submit_sheet` raises for every action) |
| Trash | `/trash` | `trash` view | `probe:--confirm-probe`, `--fixture-probe`, `--trash-notice-probe` | - |
| Webhooks | `/webhooks` | `webhooks` view | `probe:--webhooks-probe` (presses the sheet's Copy and reads the clipboard back), `--fixture-probe`, `--confirm-probe` | - |
| Connect phone | `/connect` | `connect` view | `probe:--account-probe`, `--fixture-probe` | - |
| Settings | `/settings` | `settings` view | `probe:--settings-probe`, `--account-probe`, `--empty-probe`, `--design-probe` (the accent the window draws against the accent the server sent) | `probe:--motion-probe` (presses the switch's own callback, reads `Theme.reduce-motion` while it is set - "ok Theme.reduce-motion follows the switch, which is what fast() and normal() read: true" - and turns it back: "ok turning it back to auto clears the property again"), `pic:motion-reduce.png` | - |
| Window and keyboard | the browser's own | focus ring, names, and activation | `probe:--tab-probe`, `--nav-probe`, `--refuse-probe`, `scripts/keys-real.sh` (real X input: Tab walks to the grid toggle, a real Return changes the view, the app logs `key "\n"` and `grid changed to: true`), `pic:keys-grid-0123.png` | a synthetic dispatch cannot deliver a key to the focused control; activation is proven by real input only |
| A visitor's share page | `/s/:slug` | none, by design | - | not a gap: a page for someone with a link and no app, and the desktop opens one in the browser from the share sheet |
| Dropping a file on the list | works | takes a dropped file and uploads it; a dropped folder is not uploaded | `probe:--drop-probe` | the OS gesture: the winit backend forwards no drop, so a real drag is unproven (`docs/DESKTOP-DRAG-AND-DROP.md`, option D) |
| Windows | - | the same source | CI builds and tests it | nobody has opened the window on Windows |

One row below still reads `nothing`: Windows, which nobody has opened. The rest of the gaps
are named in each row's Open column - unproven states and missing probes, and one that is his
call rather than work, a native PDF and video renderer (those files open in the default app
instead, which is built and probed).

## Shell

| Web behaviour | Desktop | Evidence |
| --- | --- | --- |
| Rail with six destinations | Rail above 700, header menu below it | probe:--nav-probe, pic:rail-701.png, pic:rail-699.png, pic:nav-menu-699-card.png |
| Rail highlight follows the page | Same | probe:--nav-probe |
| Toast for every action | Same, clamped to the window, page reserves its height | pic:toast-long-320.png, pic:toast-short-320.png |
| Sign-in page, centred card, error line | Same, scrolls when the window is short | probe:--login-probe, pic:login-320-scrolled.png |
| Session remembered between launches | Same (`~/.config/kfiles/session.json`) | probe:--account-probe (it signs out and back in, and every other probe run loads the saved session instead of signing in, which is the same file) |
| Sign out | Same | probe:--account-probe |
| Escape closes the open sheet | Same | probe:--dialog-probe (sheet focus scope) |
| Tab reaches every control in order | Focus chain walked | probe:--tab-probe |
| Keyboard shortcuts (web has none beyond Escape) | None | n/a |

## Files (`/files`, `/files/*`)

| Web behaviour | Desktop | Evidence |
| --- | --- | --- |
| List and grid, remembered per session | Same | audit (files, files-grid) |
| Sort menu: four keys and a direction | Same | probe:--menu-probe |
| Search this folder | Same | probe:--search-probe |
| Breadcrumbs, clickable | Same | pic:files-320.png |
| Upload one or many, 4 MiB chunks, resume | Same | probe:--upload-probe, probe:--resume-probe |
| **Drag and drop files onto the page** | **The window takes a dropped file and uploads it; a dropped folder is accepted and not uploaded** (the web uploads the folder's files) | probe:--drop-probe ("ok a dropped file is accepted: true", "ok the drop started an upload: rows 0 -> 1", "ok a dropped folder is not uploaded: it was accepted true and the strip is 1 rows"). Open: the OS gesture itself - the winit backend forwards no drop, so a real drag from a file manager is unproven, and that is option D in `docs/DESKTOP-DRAG-AND-DROP.md` |
| Open a folder | Same | audit |
| Folder menu: Open, Download as zip, Move to trash | Same, plus rename and move | probe:--zip-probe, probe:--move-probe |
| Toolbar Zip for the folder on screen | Same, with the byte count while it downloads | probe:--zip-shot, pic:zip-card-320-mid.png |
| File menu: preview, download, rename, move, trash | Same | probe:--preview-probe, audit (sheets) |
| Preview: images | Same | pic:preview-sheet-jpg.png |
| Preview: text files | Same: a mono block of the first 200,000 characters on the second surface, "Loading…" until it arrives, and the server's reason when it cannot be read | probe:--preview-probe (kind "text", 110 characters, first line "Shopping list", frame preview.png; with the text branch made unreachable the same run prints FAIL with kind "none") |
| Preview: PDF and video | **No native renderer, by decision: Preview saves the file under the client's own temp directory and hands it to the desktop** (xdg-open, open, start). The sheet keeps Copy link and Download: it is the file's sheet, and having just opened the file elsewhere does not take the file's own actions away - the sentence adds what happened, it does not replace them | probe:--open-probe uploads a PDF of its own, presses Preview through the row's own callback, and reads back what the opener was handed - the bytes are the bytes it uploaded - and the sheet's sentence; frame open-sheet.png. `KF_OPEN_RECORD` is how a headless run sees the handover without a desktop |
| Download one file | Same | probe:--save-probe (uploads 64 KiB of its own, presses that row, checks the bytes in Downloads, presses again and finds "name (2).ext" with the first file intact), test:a_name_from_the_server_cannot_climb_out_of_the_downloads_folder, test:a_second_file_with_the_same_name_does_not_replace_the_first |
| Selection bar: count, share, move, trash | Same | probe:--select-probe, pic:select-1280.png |
| Details sheet | Same | audit (sheet-details) |
| Empty folder state | Same | probe:--empty-probe (makes an empty folder through the API, opens it, and the line is in the frame) |
| Load error state with a retry | Same component. A server that goes away reads "Couldn't reach the server. It may be down, or this machine can't see it." with "The connection failed." under it, and Try again brings the listing back when the server returns (checked by hand on the released 0.1.25 binary: kill the server, press Files in the rail, restart, press Try again). No count in the footer while the folder could not be read ("Storage unavailable"), and no dedup figure either, and the toolbar and the header's Folder/Upload are not drawn over a folder that is not there. The web replaces the whole view; here the retry stays even on a 404, because a folder can come back and the button costs nothing - a divergence on purpose. Files in the rail is the way out: it goes to the files root and loads it, as the web's own link does, so a folder that is really gone cannot trap the screen (the probe presses it from the error state and checks the error clears and the path is `/`) | probe:--error-probe, run on 8df4861 and again after c027c42: points the view at a folder that cannot exist, reads the page's own sentence ("That folder is not there"), presses Retry and checks the loader ran again while the page stayed in the error state, then creates the missing folder so the next Retry brings the page back (0 rows, an empty folder); frames load-error.png and recovered.png |
| Pagination past one page of files | Same | Same sentence, "Showing the first N of M items. Move some into folders to see the rest." Both clients ask the server for 2000 rows (`web/src/api.ts`, `desktop/src/api.rs`), so the cap is the same number in both | probe:--pagination-probe, run on 6deaf06: seeds a folder of 2001 files through the app's own upload, opens it, reads 2000 rows and the notice word for word, then trashes the folder by the id the server returned; frame pagination.png |
| A file whose bytes are gone (410) | Same sentence | probe:--gone-probe uploads its own file, removes that file's blob, presses the row's Download from inside the process and checks the toast carries the server's own sentence, "The stored bytes for this file are missing."; frame: gone.png |

## Shares (`/shares`)

| Web behaviour | Desktop | Evidence |
| --- | --- | --- |
| List of share links with state | Same | audit (shares) |
| New link: expiry and password | Same, one select-shaped row | probe:--options-probe, pic:share-select-360.png, pic:options-open-360.png |
| Copy a link | Same | `--copy-probe`: copies the first share's link through the same callback the row button uses, reads the clipboard back and fails unless it is the server's address plus the share's path. The preview sheet's Copy link had been copying `/api/files/<id>` with no host. |
| Revoke a link | Same | probe:--revoke-probe, pic:revoke-confirm-half.png. Presses the row's Revoke, checks a Confirm sheet titled "Revoke link" is open and the share is still not revoked, then confirms and checks it is. The failure path (a revoke the server refuses) is not covered. |
| A link past its expiry reads as expired | Same | probe:--expired-probe makes a share that is already expired, opens Shares and checks the row's own `expires` text is "expired"; frame: expired.png, the expired row beside a "no expiry" one in the same column |

## Webhooks (`/webhooks`)

| Web behaviour | Desktop | Evidence |
| --- | --- | --- |
| List of tokens with scope and expiry | Same | audit (webhooks) |
| New token, shown once | Same: the sheet says the token is shown once and stored as a hash, and prints the curl with the secret in it | probe:--webhooks-probe (creating one opens that sheet and the curl carries the prefix the server stored; with the secret dropped between the response and the sheet the same line fails by name), pic:token-created.png |
| Copy a token | The sheet's Copy button calls the same clipboard call the rest of the client uses | probe:--webhooks-probe presses it with the curl the sheet shows and reads the clipboard back: it establishes that the client wrote that exact string, not that a person's desktop pastes it into their own application |
| Revoke | Same, behind a confirm that names the token | probe:--confirm-probe (deletes its own token through the confirm and reads the server's list back) |
| Delivery log / last status | Same | probe:--webhooks-probe (the sheet draws the server's own row) |

## Connect (`/connect`)

| Web behaviour | Desktop | Evidence |
| --- | --- | --- |
| Devices with last seen | Same | audit (connect) |
| Pair by code and QR | Same, drawn by the client | probe:--account-probe (a new code replaces the old one, and the clipboard holds it); probe:--fixture-probe pairs a device by claiming a code, which is the same call the app makes |
| Endpoints for FTP/WebDAV | Same | audit |
| Remove a device | Same | probe:--fixture-probe (pairs a device of its own, revokes it through the confirm, reads the revoked mark back) |

## Trash (`/trash`)

| Web behaviour | Desktop | Evidence |
| --- | --- | --- |
| Trashed files and folders with age | Same | audit (trash) |
| Restore | Same | probe:--confirm-probe (restores its own folder and checks the server's trash and the root listing) |
| Delete for good, with a confirm | Same | probe:--fixture-probe |
| Retention notice | Same, carrying the server's own number | probe:--confirm-probe (the page says "30 days" and the server's own /api/trash says 30; with the number hard-coded to 14 the line fails by name), pic:trash-1280x860.png |

## Settings (`/settings`)

| Web behaviour | Desktop | Evidence |
| --- | --- | --- |
| Two designs, switched live | Same | audit (settings) |
| Motion, accent colour | Same | Same tokens | probe:--design-probe switches to the other design through the design card's own callback, reads the accent the window draws and holds it against the accent the server sent for that design (trove draws #18181B, the server says #18181B), then switches back; frame: design.png |
| Storage figures and dedupe saved | Same | pic (settings) |
| Export all, Backup all | Same, streamed to disk | probe:--downloads-probe |
| Danger zone | Same: Empty trash behind a confirm, and Sign out | pic:settings-1280x1400.png (the section sits below the fold at 860; this frame is outside the audited size set and the design cards stretch at that height, which the nine-size run does not cover), probe:--confirm-probe (empty trash asks first, then the trash reads 0), probe:--account-probe (sign out, then signing back in) |

## Routes that are not the desktop's

| Web route | Why not |
| --- | --- |
| `/s/:slug` | A page for someone who has only a link and no app. The desktop can open one in the browser from the share sheet. |
| `/login` as a page | The desktop has the same form as its first screen. |

## Cross-cutting

| Thing | State | Evidence |
| --- | --- | --- |
| Six-size layout audit, 0 unexplained | Green | audit |
| Text off the bottom, the sides, or out of its card | Reported | test:text_past_the_right_edge_is_reported, test:a_number_crowded_out_of_its_card_is_reported, test:a_text_in_the_next_card_is_not_overflowing_the_first |
| Controls past the window edges, overlapping, hidden | Reported | test (existing layout tests), audit |
| Scroll areas that cannot scroll | Reported | audit |
| Coverage floors per screen | Reported, measured at the widths they apply to | audit |
| Windows: builds and tests in CI | Green on windows-latest | CI |
| **Windows: the window has ever been run** | **Never** | nothing |
| **Packaging: AppImage/.deb, .msi/exe** | AppImage, .deb, .rpm, flatpak and a Windows zip, published on the release page | pic:the desktop-v0.1.8 release page, seven assets with SHA256SUMS; all six download and every sum verifies, the published AppImage prints `kfiles-desktop 0.1.8` and refuses `--screenshot`, `--fixture-probe`, `--trash-notice-probe` and `--audit-fixture` with "unknown argument" |

## Known issues, with numbers

- **The clip check is proven on the three containers the client draws, on some of their
  instances.** `Card`, the grid's file cell and the sheet panel each report themselves, and
  `--card-clip-probe` draws a control past each one: the card bar, the tile stripe and the
  sheet block are all reported by name (7 cards, 10 cells, 10 sheets on the fixture) and the
  same build without the flag reports 0 on all twelve screens at 900x600 and 1280x860. The
  cell was the gap that mattered - file tiles are what a person looks at most on that screen -
  and it is closed: `files-grid` reports 63 controls where it reported 53 before the cell
  published. What is left is coverage of instances, not of kinds: the probe draws on the files
  table card, the grid and every sheet, so a shares or settings card could still cut a control
  with nothing to prove the rule catches it. Those cards cannot hold a free-positioned probe at
  all, because `Card` puts its children in a `VerticalLayout` and Slint refuses to set a child's
  `y` there; that is also why the card probe sits inside the table's header rectangle. The
  release refusal was read back from the published binary on 0.1.9: the AppImage downloaded
  from the release page prints `kfiles-desktop 0.1.9` and answers `--card-clip-probe` with
  `unknown argument: --card-clip-probe`, as it does for `--screenshot`, so the probe is not in
  a release build.

## A server that answers slowly

The client's own timing on a slow link is a screen a person can be stuck on, so it is checked
with a server that accepts the connection and answers three seconds late
(`scripts/slow-server.py`, a proxy in front of a disposable dev server; the run is written up
in `docs/RUNBOOK.md`).

- **A saved session opens the app, not a sign-in form.** Before `2cbd285` the window drew the
  sign-in page for as long as the first request took, and again whenever that request failed
  for a network reason: a signed-in person was asked for a password that was never the problem.
  The search probe run through the proxy at 1.8 s into a 3 s request showed the sign-in card;
  after the change the same probe shows the files page with its skeleton rows and the typed
  query in the box.
- **A first request that cannot be answered is an error on the app, not a sign-out.** The same
  build keeps the files page open, names the failure and offers the reload every failed load
  has.
- **The storage line says it is waiting, not that it is broken.** With no figure yet the rail
  used to print "Storage unavailable" during the seconds before anything had failed; it now says
  it is waiting and keeps "unavailable" for an answer that came back wrong.
- **The pairing card says which it is.** An empty box under "PAIRING CODE" with a live copy
  button read as "there is no code"; it now says "Waiting for the server" or "No code yet", and
  the copy button only exists when there is a code.
- **A second press on the token sheet makes nothing.** The sheet stays open while its request is
  out, and its button stayed live: on a slow link a second press made a second token whose secret
  was never shown. Proven by count, same probe both ways: 2 tokens before `bd0bf1f`, 1 after.
- **The Files screen's buttons refuse a second press, by count.** A closed sheet is not a guard:
  counted through the three-second proxy with `--press-double-probe`, pressing Download twice
  sent `GET /api/files/<id>` twice, Zip twice sent the same folder zip twice, and the trash
  confirm twice sent `DELETE`, two `GET /api/files` and a `GET /api/auth/me`. After `4514953`:
  one request, one request, and `DELETE` plus one `GET`. The Zip button reads "Zipping..." and
  is disabled while it works, and the row's download button is disabled with it.
- **A dead worker does not leave the button disabled.** The in-flight state used to be cleared on
  the worker's last line, which does not run when the thread unwinds. A guard owns it now and
  clears it when dropped, and a panic inside the worker becomes "The archive failed: the download
  stopped before it finished." Proven by stopping the worker on purpose: disabled while it is
  alive, enabled again after it dies, with that sentence in the strip.
- **The other destructive actions send one request per press, counted.** Rename, move, revoke a
  share and delete a webhook endpoint, each pressed twice half a second apart through the
  three-second proxy: `PATCH` + reload, `POST /api/files/batch` + reload, `DELETE /api/shares/<id>`
  + reload, `DELETE /api/webhooks/endpoints/<id>` + reload. Move sent two batch requests before
  `e8ae3b6`. The probe seeds its own share and endpoint, waits for each list to fill, and exits
  non-zero with a FAIL line rather than reporting a count when the sheet it is about to press
  never opened - which is how two of these first read as zero against a server that had neither.
- **The rest of the actions that send something are counted too.** Upload (`POST /api/upload/init`),
  restore from trash (`POST /api/trash/<id>/restore`), empty trash (`POST /api/trash/empty`) and
  pairing a device (`POST /api/pair/qr`): one action request per press pair. Upload, restore and
  pairing each sent two before `253d74d`, `c75daba` and `19d5a83`.
- **The probe's coverage is a list, not a guarantee.** It presses eight actions today - rename,
  move, revoke a share, delete a webhook, upload, restore, empty trash, pair a device - and an
  action added to the desktop later is unaudited until the probe grows a step for it. The release
  notes say "every action the probe presses" for that reason, not "every destructive action".
- **The upload row has three states and reaches all three, walked.** Against a server that accepts
  the connection and never answers, the row reads "waiting / 0%" from the first frame to 28.8
  seconds and then **"The server did not answer in time."**, and stays there - an end state, not a
  wait that never ends. Through the three-second proxy a 40 MB file reads "waiting" for the first
  6 seconds while the init and the first chunk go, then 10%, 21%, 31%, 42%, 52%, 63%, 73% with
  the bar filling. A 22-byte file shows nothing between waiting and done because it fits in one
  chunk: the probe's subject was too small, not the strip. Frames: `up7/77.png` (the sentence,
  with the toast below it), `up5/45.png` (42%).
- **Every failure toast says a sentence, not a setting name.** The same walk found a toast under
  the strip reading `timeout: global` - the HTTP library's own name - while the strip above it was
  saying the right thing. All thirteen toast sites and the move failure now go through the same
  sentence as the load error; the server's own words are untouched when it answered at all
  (`b97d706`, `a7acddd`). Before and after frames: `up6/80.png` and `up7/77.png`.
- **A download says what it is doing, and the bar moves.** Pressing Download used to grey
  out every button and say nothing until the file was done; the bytes also went through
  memory as one body. The row now streams to disk and carries a line: "waiting / 0%" while
  the request is out, then the percentage and the size, then "done", and a failed row keeps
  its sentence. Walked through a proxy that delays a second and trickles the body -
  `--download-probe DIR`, which uploads a 6 MB file of its own and presses Download on it:
  13%, 25%, 38%, 50%, 63%, 75%, 88% "of 6.0 MB", then done. Frames: `dl4/68.png` at 63%.
- **The Zip button says "Zipping..." only while it is zipping.** Its label was driven by the
  shared busy flag every file action sets, so a download, an upload or a move made the
  button claim an archive nobody asked for. It reads its own flag now; the disabling still
  comes from the shared one. Before and after, same probe: `dl3/68.png` (a download at 50%,
  the button reading "Zipping...") and `dl4/68.png` (63%, the button reading "Zip").
- **A search says it is still out.** Typing starts a listing request a quarter-second after
  the last key, and until it answers the list still shows the rows for the older query.
  The toolbar reads "Searching…" beside the field while one is in flight and drops it when
  the answer lands (`372267d`). Frame: `sp1/search-no-results.png`, the probe through the
  three-second proxy. Two gaps, both real: below 400 px the toolbar splits and there is no
  room for the label (fixed in `b178433`: the field and the line share the row, and at
  320x700 the frame shows both), and a search that fails leaves the older rows in place.
- **The rows say which question they answer.** A line under the toolbar names the query the
  rows were fetched for whenever the box holds a different one: "Showing results for “photo”",
  or "Showing every file in this folder" when the list is unfiltered (`993e726`). It only
  works because `applied-query` now means what it says: it was being set when the request
  went out, so it named the search in flight rather than the rows on screen - the line never
  appeared, and the empty state could have claimed "no matches" for a query that had not
  answered (`f49652a`). Frame: `sp4/search-no-results.png`, the probe with the search held
  by the proxy and the folder already loaded.
- **A server that is not there at all, walked page by page.** With a saved session and a
  dead port the window opens as a signed-in person would see it. Shares, Trash and Settings
  showed the connection card from the start; **Files** said "This folder could not be
  loaded", which blames the folder for a dead server while the toast underneath said
  "Couldn't reach the server" (`fa8aa46`). Frames: `dead1/files.png` before,
  `dead3/files.png` after.
- **A label is a promise that a value follows.** Trash's subtitle read "Deleted files stay ,
  then the server clears them" whenever the retention number had not arrived (`60b2a8b`),
  Connect said "server fingerprint" over nothing, and Webhooks left "OUTBOUND ENDPOINTS" and
  its button over empty space (`2d22696`). Frames: `dead2/trash.png` against
  `dead3/trash.png`, `dead3/connect.png` against `dead4/connect.png`, `dead3/webhooks.png`
  against `dead4/webhooks.png`.
- **One page, one answer about whether the server is there.** With the load failed, Webhooks
  hid "New endpoint" while keeping "New token", and Shares kept "New link": the same page
  disagreeing with itself (`d0877c4`). Frames: `dead4/webhooks.png` against
  `dead5/webhooks.png`.

  The rule, so the next page gets it the same way:

  > Controls belonging to a part that loaded stay. Controls belonging to the part that failed
  > go. A retry is not a control - it is the offer.

  Two consequences worth naming. A page-level action whose only possible outcome is the
  sentence already on screen is a second way of saying the same thing, so it goes with the
  part that failed rather than staying to fail on press. And a composite page - Connect, with
  its pairing card above and its device list below - is judged part by part: the card loaded,
  so its "New code" stays; the list did not, so what belongs to it goes, and "Refresh devices"
  stays because it is the retry under another name.
- **While a request is out, the Files page is already honest**: skeleton rows, "Waiting for
  the server" in the rail, and no empty state claiming the folder is empty. Frame:
  `slow1/files.png` through the three-second proxy. No change made.
- **The Settings buttons exist below 768 px.** They were drawn only above that width, so a
  narrow window offered none of Export all, Backup all files, Empty trash or Sign out - no
  way to sign out at all. Below the split they are a column of full-width buttons, which
  cannot overflow (`57071fa`). The three that need the server go with the part that failed;
  Sign out stays whatever the server is doing, because it ends the session on this machine.
  Frames at 450 px with the server answering and with it dead, and at 1280 dead:
  `tall2/settings.png`, `tall/settings.png`, `s1/settings.png`.

## What a release needs

In this order, and each one is a check rather than a memory:

1. The tagged commit's **own** Linux and Windows jobs green before the tag goes up.
2. `sha256sum -c` against the shipped `SHA256SUMS` on the published AppImage.
3. `--version` prints the version being released.
4. A probe flag is refused as an unknown argument, so the published binary has no review
   tools in it.
5. The release page patched only after 2-4 pass, then read back from the public URL.
6. **Every before-and-after pair has its hashes checked before the caption is written.**
   Two identical hashes is the one failure a pair cannot survive, and it happened once.
7. **The narrow frame is looked at with eyes, not only measured.** The rect check reports
   overlap and overflow and nothing else: at 450 px it said "0 problems" on a Settings page
   whose labels were a finger wide and whose sentences ran to six lines. A frame at 450 px,
   read before sending, is what catches that.
- **The narrow widths walked with eyes, 320 and 450.** Settings: the rows stack and the
  actions are a column (`9eb59e4`, `57071fa`); the wide layout is byte-identical before and
  after (`a7193aef2e1a203ace1fb422485ff671` both). Files: the search placeholder read
  "Search this fold" at 450 - cut mid-word - and says "Search" below 640 px (`7753703`;
  the first attempt at it edited the narrow row's field, and the frame showed the toolbar's
  field was the one being drawn). Shares, Trash, Webhooks and the share sheet look right at
  450; the rect check's single "problem" on those views there is a coverage complaint from
  the lists still being skeletons, not a layout fault.
- **A server that refuses is not a missing folder.** With a stub answering 403 to everything
  (`KF_STUB_STATUS`), the Files page read "This folder could not be loaded" with "HTTP 403 -
  Request failed (403)" under it and the toast read "Request failed (403)". Only 404 keeps
  the folder sentence now; every other failure uses its own, and toasts take that sentence
  rather than the HTTP library's phrasing, while a connection failure keeps the short one
  (`7b9f8a7`). Frames: `r403/files.png` against `r403b/files.png`.
- **A probe does not fail a step it never tried.** `--account-probe` signs back in with
  `KFILES_PROBE_PASSWORD`; run without it, it reported FAIL for a step it could not attempt.
  It says it skipped the step (`b997175`). Sign out itself is now marked **seen** in
  `docs/DESKTOP-AUDIT.md` on the strength of the two lines that probe prints (`8469c70`).

## Working rules that cost something to learn

- **Never commit in the same command as an edit that can fail.** An edit script that asserts
  before writing is good, but the commit beside it runs whatever the assertion decided: one
  commit went in describing a change its edit had not made. Commit in its own command, after
  the edit's own output says it applied.
- **A headline in English with library output under it is half a fix.** "HTTP 403 - Request
  failed (403)" under "The server didn't accept this session" says 403 twice and tells nobody
  anything; the detail line either names what the server said or is not there.
- **The settings page takes the window's width, capped at the web's measure.** It was as
  wide as its widest row - about 365 px - at every window size: ink stopped at x=616 of
  1280, 452 of 900, 163 of 450, with two thirds of the window empty. Now the page takes the
  page's width and stops at 880 px, the web's own `.kf-page-measure`: ink reaches 1157, 867
  and 417 at those widths (`e4d7eda`, `0a08f3d`). His rule is his own words: "i dont want
  emepty spaces in pages".
- **One action, one button.** The wide actions row was in `settings.slint` twice, so every
  button it draws appeared twice and the Sign out row's label sat between the two copies -
  two Sign out buttons on one page (`3aacf6a`). The 450 width draws the narrow column, which
  was never doubled: its frame has the same hash on both builds.
- **A frame is a screenshot of his app, so the listing in it has to look like a library.**
  A probe that photographs the window also photographs whatever the probe run before it left
  behind: one frame of the PDF sheet showed four `download-probe-*.bin`, a `drop-probe` folder
  and `probe-up3.txt` behind it. Capture against a fresh data directory with a folder or two
  that belong there, and crop to what the frame is about when the background is beside the
  point.
- **main only takes commits whose jobs are green, and a branch is where that gets found out.**
  A commit made here now compiles here as well: the generated module is a crate of its own, so
  the whole client builds on this box in 83 seconds once and 5 seconds per change after that
  (the numbers and the fontconfig symlink it needs are in `docs/ACCEPTANCE.md`). A branch is
  still where CI reads a commit before main, and only a commit whose Linux and Windows jobs are
  green is merged; `desktop.yml` builds on every branch for that reason. Three tools pointed at main in one day and each was fixed on its own - a push helper
  that pushed `HEAD:main` whatever branch was checked out, a Linux job that built debug only
  while Windows built release (so a release-only compile error sat on main for hours), and a
  check that read the Linux job and called the commit green. The push helper now refuses main
  without `KF_PUSH_MAIN_OK=1`, and "green" means every job on the commit or it says which job
  it read.
- **A check is only valid if it is read after the thing it judges, and it would fail when that
  thing is wrong.** Three checks in one day broke this and each one passed something it could
  not see: one counted empty lines where it meant empty names, so the unnamed grid toggle went
  through; one read the newest focus event and missed the control behind the blur that follows
  every focus; and one read the key log *before* dispatching the key, then reported that the
  key never arrived. The fix each time is the same: sample after the event, and ask what the
  check would say if the thing it is judging were broken.
