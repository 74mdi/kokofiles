# Acceptance, and how each item is proven

The spec's "Done means" paragraph, one row per clause, with the test or command that
proves it and when that was last seen. Nothing here is a claim about intent: each row
names something a person can run, or a CI run they can open.

| Clause | Proven by | Last observed |
| --- | --- | --- |
| All screens exist on both clients | Android: `ScreenSmokeTest` renders Connect, Files, Transfers, Shares, Webhooks, Trash and Settings (7 tests). Web: `scripts/verify-local.sh` renders Files, Shares, Trash, Connect, Webhooks and Settings in Ink and Files and Settings in Trove, and fails on a missing accessible name or a contrast failure | `bash scripts/verify-local.sh` on 2026-12-14, whose a11y checks fail on a missing accessible name or a contrast failure (this branch, after the compression change), including the a11y pass over Files, Shares, Trash, Connect, Webhooks and Settings in Ink and Files and Settings in Trove. The screens are also photographed in both designs at 390 and 1440: 28 files under `docs/design-audit-shots-web/screens/`, shot from one running server with the design switched through the app's own control
| Both designs switch live | `design switch persists` in `server/test/api.test.ts`; both designs rendered from one running server in the a11y checks; `scripts/keyboard-sweep.mjs` walks every control in the active design | `verify-local.sh` on 2026-12-14: `both designs carry the same token keys` and the a11y pass in both, both of which exit non-zero on a failure, and the 28 screenshots in `docs/design-audit-shots-web/screens/` were taken after switching design in Settings, so each is the design the client actually rendered
| A bot uploads with one curl command | `one curl uploads a file inside the token's folder`; and the curl block from `docs/WEBHOOKS.md`, which `server/test/webhooks-doc.test.ts` now extracts from the file and runs against a real server with only the host and the token substituted | 2026-12-14 12:12Z, a scratch server on a fresh data directory: the documented request returned `{"ok":true}` with `report.pdf`, 2000 bytes and sha256 `3cc1ea28…`, stored at `/bot-uploads/report.pdf`; the documented `-F` multipart variant returned the same file id and hash; `?path=/etc` returned `403`. `bun test server/test`: 49 tests, 0 fail, same hour
| ...and receives webhook events with verifiable signatures | `a file upload delivers a signed event that verifies` (HMAC checked in the test), `a 500 is retried, then delivered`, `a 400 is not retried`; the three verification snippets in `docs/WEBHOOKS.md`, which `server/test/webhooks-doc.test.ts` extracts and runs, so a doc that drifts from the signing format fails a test instead of teaching a stranger a broken integration; and `python3 scripts/proof-webhook.py`, which catches a real delivery and recomputes the HMAC in Python | 2026-12-14: one multipart curl to `/api/files/raw` produced a `file.uploaded` delivery naming the same file id; the independent HMAC over `{id}.{timestamp}.{body}` matched, and the same computation over a tampered body did not |
| A phone pairs by QR | `a QR code pairs a device and the device token works`; Android side in `CameraBackupTest`; and the whole exchange run by hand | 2026-12-13 01:40Z against a scratch server: a pairing code was claimed, the device token listed files (`200`), deleting the device made the same token `401`, and reusing the claimed code returned `409`. Plus instrumented run 48976275874 |
| ...and camera backup works | `CameraBackupTest`, `CameraBackupScaleTest` (a folder past the page size backs up only what is new), `CameraBackupRaceTest`, `CameraBackupUpgradeTest` | instrumented run 48976275874, 16 executed, 0 skipped, and the gate named the scale test as run |
| An interrupted upload resumes | `an upload interrupted after two chunks resumes from those two and keeps the bytes intact`, `an upload interrupted by a server restart resumes and finishes`, `python3 scripts/proof-resume.py` (which closes the socket with half of a chunk written and resumes from what the server reports), and an emulator proof that cuts the network mid-upload and reloads the app | HTTP half: 2026-12-14, `proof-resume.py` killed the connection after 131072 of 262144 bytes of chunk 1, the server reported `received [0]`, and the 700,000 bytes read back were byte-identical. **Phone half: proven, with the rungs named.** Two earlier attempts passed without testing anything and the screenshots caught both: one finished the upload before the cut, the other turned off wifi while the emulator's mobile data stayed up. The proof now cuts both radios, pings the host and fails with "RESUME PROOF INVALID" if the device can still reach the server. With that check in place: run 49285655918 (2026-12-14) cut the network, the upload did not finish on its own in 60 s, and choosing the same file again finished it with the server's bytes identical to the phone's; run 49290705764 force-stopped and restarted the app with the network up and it finished 36 s after the reload; run 49292914433 (2026-12-14, build with the Paused row) cut the network, the row read "Paused at 16 MB of 256 MB. It continues when the network is back.", and the upload finished by itself 24 s after the network returned, 268,435,456 bytes byte-identical. Continue and the reload were not needed in that last run, so neither is claimed as exercised on this build. **Desktop half:** `--resume-probe` (2026-12-14 13:18Z, local server) uploaded 20 MiB in 4 MiB chunks, stopped after 2 of 5, and the second run asked for the same name, size and hash: the server reported `resumed true` with `received [0, 1]`, the client sent 3 chunks and skipped 2, and the stored bytes hashed to the local sha256 `99254018...`. **Caveat:** the drop is simulated by stopping the loop, not by cutting a socket, so the server's timeout and cleanup path after a real cut is untested, and so is the case where a cut leaves a session open for the next init to find |
| Export All and Backup All download correctly | `export-all is a zip with the index`, `backup-all estimates and streams`, `200 files: listing, zip, trash, restore and backup all keep working`, and `python3 scripts/proof-export.py`, which opens both archives and compares the bytes inside and is one of `scripts/verify-local.sh`'s checks | 2026-12-14: export-all 2234 bytes, 7 entries, its index listing all 3 uploaded files; backup-all 300415 bytes with all 3 files byte-identical to what went up. An empty table used to export as a zero-byte CSV; it now carries its column header. **Desktop half:** both commands were broken until `4a4cf9d`; they asked for `/api/files/%2Fapi%2Fsettings%2Fexport-all` and got `404 No such file`. `--downloads-probe` (2026-12-14 13:21Z) now returns export-all 7855 bytes and backup-all 50440951 bytes, both starting with the zip header, and the 50 MB archive is also the proof that a download larger than 10 MiB saves |
| FTP round-trips a file | `MKD, STOR, SIZE, RETR, LIST and DELE round-trip a real file`, `a transfer still works when every port in the configured passive window is taken`, and `python3 scripts/proof-ftp.py`, which stores over FTP, reads back over FTP, then asks the HTTP API for the same file, and is one of `scripts/verify-local.sh`'s checks | 2026-12-14: 300,000 bytes stored and read back byte-identical, and the API listed the same file with the same sha256. Before this run the API recorded `e3b0c442...`, the hash of nothing, for every FTP upload because the STOR handler never fed its hasher; fixed in `aa5e0d7` |
| Every performance budget passes in `bun run bench` | **Not met, deliberately.** 4 of 5 budgets pass. Idle RSS is 41.0 MB median of five boots (samples 40.6, 41, 41, 41.9, 42.2), runtime floor 28.4 MB against a 40 MB budget on a 1 vCPU machine, where the runtime floor alone is that same 28.4 MB. The budget is below what this stack costs and was left there on the owner's instruction of 2026-12-13 ("he does not mind... a budget quietly raised is worse than a budget missed"), so the row stays unmet and the measurement keeps running: a real regression still shows up as a bigger number. The other four budgets pass: RSS growth during a 1 GB upload 17.7 MB, dedup saved 8 MB on the second copy, resume resent 1 of 4 chunks, download returned 1024 MB. **What the budget is measuring, measured on 2026-12-14 15:33Z** with `bun run bench/rss-floor.ts`, three boots at each height, median resident size: the Bun runtime with no server at all **23.9 MB**, + `Bun.serve` answering one route **25.2 MB**, + the SQLite index **28.1 MB**, the KFiles server idle **42.1 MB**. So **57% of the reading the budget measures is the runtime before it opens a socket**, and the server's own share above the runtime and index is 14.0 MB | `bun run bench` on the 15:10Z tip, 2026-12-14 15:10Z. Where the number goes is measured in "What the idle RSS number is made of" in `RUNBOOK.md`
| The web client ships under 120 KB gzipped | **Met at 118.2 KiB**, and that figure is a cold first visit of the app **plus the data it fetches to render** - the file list, the session, the design tokens and the first thumbnails. It is deliberately not the app alone: a first visit that pulls 40 KB of JSON is a slow first visit, so the number is what a person waits for. Splitting it into two budgets would hide exactly that. It got there in three steps: compression on the way out, the typefaces subset to the glyphs the client can draw, and daisyUI dropped from the stylesheet, which was 12.4 KB gzipped of components for classes this app never writes. Before that: **not met, but no longer for the reason it looked like.** The server sent its own client uncompressed: a cold first visit to `/files` at 1440 downloaded **333,196 bytes (325.4 KiB)**. It now compresses text on the way out (gzip above 1 KB, nothing for woff2/png/zip, `Vary: accept-encoding`), and the same visit is now **120,994 bytes (118.2 KiB)**, under the 120 KB line, after the daisyUI removal described below (it was 133,702 bytes (130.6 KiB): JS 51,511 (was 144,114), document with inlined CSS plus the API JSON 29,370 (was 128,431), fonts 52,168 (was 60,124, subset), favicon 527. So the client is **10.6 KiB over the 120 KB line, and 52,168 of what it downloads is fonts**. daisyUI was dropped from `web/src/app.css` after a pixel diff of all 30 screens at both widths, with two runs of the same build as the control: every remaining difference is a fresh pairing code, a share slug or a live token value, and the stylesheet went from 19.6 KB gzipped to 7.3 KB. The fonts are subset to the glyphs the client can render (`scripts/subset-fonts.py`, 208 characters taken from every string in `web/src` and `server/src` plus ASCII, Latin-1 and the marks the copy uses): every character those fonts carried is still there, and a capture of the same page before and after differs by 48 pixels of antialiasing in 1,296,000: Space Grotesk 400 and 500 and IBM Plex Mono 400, woff2, already compressed. The build's own budget only ever counted `app.js`, which is 49,253 gzipped and passes | `bash scripts/contrast-sweep/run.sh bundle`, before and after, again on the 15:10Z tip 2026-12-14 (138.2 KiB, up 1.1 KiB from the loading line, countOf() and the platform name), and again on the 15:31Z tip 2026-12-14 after the font subset (130.6 KiB, 7,830 bytes less). Header checks by hand: JS 50,263 with `Content-Encoding: gzip` and `Vary: accept-encoding`, 143,814 without the header, woff2 39,952 with no encoding Lazy-loading the mono face was the obvious next idea and it does not hold: IBM Plex Mono is used **5 times above the fold at 390** (the size and age line on every file row) and **16 times at 1440** (the size column, "folder", "just now"), so deferring it would swap the type on the first screen a person sees.
| A search says what it found, on both clients | Desktop: the sentence above the list and the Clear search button are drawn from the query each load fetched with, so a load that clears the search clears the sentence (0.1.129). Web: the same sentence and button, drawn from the query the rows were fetched for, on the URL load and on the live filter (`web/src/views/files.ts`), and one clear control rather than two, since a `type=search` field carries the browser's own cancel button and the desktop draws only the button (`ed230bb`) | 2027-01-01, a fixture with 2012 files and 3 folders, count computed from the database first: 111 rows whose name contains "cap9". Desktop, from the published 0.1.129 `.deb`: search "cap9" drew "Showing 111 matches for cap9" with Clear search, and returning from Shares to Files drew an empty box with no sentence. Web, from the server's own build in headless Chrome: `/files?q=cap9` drew "Showing 111 matches for “cap9”" with Clear search, and Clear search emptied the box, dropped the sentence and restored the cap notice. **Three separate findings came out of proving it, and they are separate rows of evidence, not one sentence.** (1) *The search field was replaced under the person's hands.* The Files view re-read the folder on the window's focus event, and a click gives the window focus, so the first click into the page re-entered the whole view: the press focused the field, and the re-read replaced it, taking the characters typed in between. Measured: the focused element was gone from the document 1.2 s after the press with activeElement back on BODY. Fixed in `600e01a`, which keeps only the tab-visibility re-read; after it, a real press plus real key events typed `cap9` once and 4 s later the value, the same element, the focus and the sentence all held. The sort box and a ticked row were checked the same way, each set before the press and read back after it, and both held. A tick that vanished in one run was the search changing the rows, which clears the selection by design, not the same defect. (2) *The instrument could not see what it was measuring.* A MutationObserver on the document recorded nothing when the toolbar was replaced, because the toolbar is built detached and inserted as a subtree; the timestamps here come from marking the element with a dataset attribute and polling its identity, which does see it. (3) *Two controls for one action.* The x inside the web's box was the browser's cancel button on a `type=search` field, drawn at the same moment as Clear search; removed in `ed230bb`. **Typing was then proved with real X input.** A headful Chrome in app mode on the Xvfb display, driven by xdotool: the password field and Sign in clicked, the search box clicked, `cap9` typed, and the page drew "Showing 111 matches for “cap9”" with Clear search. Two captures seven seconds apart are byte-identical, sha256 `eb4725d4165361772f62a675ba16aff94b0a6acc8217bb3f4c4bb5b68b0ce311`, so nothing moved in the window where the old build replaced the field. That is a real pointer and a real keyboard at the X level, which is not his machine and not his window manager; the frame also carries Chrome's own "unsupported command-line flag: --no-sandbox" bar, which is the browser's warning about how it was launched and not the app. **The route that works is app mode on the display with xdotool, not a headless protocol**, because the protocol is what made the input untrusted in the first place; a headful Chrome never exposed a debugging port here and did not need to. **Still not proved: his machine and his window manager.** |
| The Trash and Shares pages report what the server holds | The pages are rendered from the server's own build and their numbers are compared with the database, after a state change made through the server: one file trashed, one share created, then the file restored and the share revoked | 2027-01-01, a fixture with 2012 files and 3 folders: trashed `cap100.bin` and created a link for `cap1.bin` (slug `C_YywvfSlZAZ`, no expiry, 0 downloads). Trash then read "1 file in the trash · cleared 30 days after deletion" with the retention taken from the server's own `retention_days`, Shares read four rows with the live one carrying its slug, "no expiry" and 0 downloads and the three revoked ones marked, and Files read "Showing the first 2003 of 2014 items" against 2011 live files plus 3 folders. **The fixture was then put back to exactly its old counts**, 2012 live files, 0 deleted, 0 live shares, 3 shares total, and that took one deliberate step worth recording: revoking the link leaves the row behind, so the fourth row was deleted from the database. A fixture that only matches because someone tidied it afterwards is a fixture the next person cannot reproduce. **Not proved: the pages' own buttons.** The state changes went through the server's API, so the Trash page's Restore and Delete and the Shares page's revoke dialog are unwalked by a pointer. |


| A green desktop run means compiled, not seen | This is a rule about evidence, not a feature: the desktop client cannot be compiled on the box where its changes are written, so a green CI run is the first compile and the published binary is the first look | 2027-01-01, measured. Two walls, and they are different. **The first is fontconfig**: `cargo build` stops in `yeslogic-fontconfig-sys`'s build script because `pkg-config` cannot find `fontconfig.pc`; the runtime library is present (`/usr/lib/x86_64-linux-gnu/libfontconfig.so.1`) and a hand-written `fontconfig.pc` pointing at it in `PKG_CONFIG_PATH` gets past that wall. **The second is memory**: with the first wall out of the way the build reaches the one crate that holds the slint-generated `app.rs` and rustc is killed with `signal: 9, SIGKILL` at a measured peak RSS of 1407 MB, on a box with 1992 MB of RAM, no swap and a 2 GB cgroup cap, with `-C debuginfo=2` and again with `CARGO_PROFILE_DEV_DEBUG=0`. So it is not the linker and not the clock: it is the cap. CI compiles it on a machine with more room. **Consequence: a green desktop run proves the code compiles and the tests pass, and nothing about how the screen looks.** The first look at any desktop change is the published binary, which is also what the release-body rule requires, so a desktop change ships with its frame taken from the `.deb` that carries it. |

### Which of these rows can fail on their own

Every row above is now a command that exits non-zero except the two Android ones. `scripts/verify-local.sh` runs the typecheck, the server tests, the bundle budget, the resume proof, the webhook, export and FTP proofs, eight a11y passes across both designs, the keyboard sheet check, the table formatting check and the documented routes and settings. `bun run bench` exits 1 on a budget miss and `run.sh bundle` exits 1 over 120 KiB.

The exceptions are the Android rows: `ScreenSmokeTest` and the camera-backup tests only run when someone starts an emulator, and `android-emulator-evidence.sh` already refuses a short run, a skipped test and a missing numbers file. What is missing is a runner with KVM to call it, which is infrastructure rather than a check, so those two rows stay as a named gap rather than a half-done one.

## Findings that running the list turned up

- **A failed transfer showed a filesystem path.** The transfer row printed the exception's
  own message, and for an unreadable file that message is the path: the row read
  `Failed at 0 B of 24 B · /data/user/0/com.kokofiles.app.debug/files/uploads/`, cut off
  mid-path, which tells a person nothing they can act on. The cause underneath was a
  content URI ending in a slash giving an empty display name, so the upload tried to read
  the uploads directory itself. Both are fixed: a blank name falls back to
  `shared-upload.bin`, and the row shows a reason ("the file could not be read from this
  device; sharing it again usually fixes it") while the exception and its stack go to the
  log. Found in run 49266002171, in the screenshot of the selection bar rather than by
  reading the code.
- **An FTP upload was recorded with the hash of nothing** (`e3b0c442…`), so dedupe never
  hit and the stored hash was worthless. Found by `scripts/proof-ftp.py`, fixed in
  `aa5e0d7`. Two separate statements, because they are two separate things:
  - **New writes are correct.** After `aa5e0d7` the bytes reach the hasher, and
    `proof-ftp.py` shows a 300,000-byte file stored over FTP, read back over FTP, and
    listed by the HTTP API under the same sha256.
  - **Records written before `aa5e0d7` are damaged, and rehashing will not fix them.**
    Every FTP upload was stored under the empty hash, so the first file that arrived over
    FTP became the one blob and every later one was "deduped" onto it.
    `scripts/proof-ftp-legacy.py` writes three files with the pre-fix build (two of them
    distinct, one an overwrite of the first) and then reads the store with the current
    build: both records hold the first file's bytes, and the overwrite never took effect.
    Nothing is repaired or deleted automatically. An instance that used FTP before this
    fix can only recover those files from the originals or from a backup; the stored
    bytes for every FTP upload after the first are not that file.
- **The Files list could crash the app.** `ScreenSmokeTest.filesScreenRenders` threw
  `IndexOutOfBoundsException: Index 6, size 6` inside Compose's lazy list: the transfer
  rows were a conditional item, and the upload queue settles asynchronously, so the item
  count could change between a measure pass and its key lookup. Found by the capture on
  `a7f62f7` (run 49272484757, one failure), fixed by emitting the transfer slot
  unconditionally and drawing nothing when there are no transfers.
- **Two writers on one upload collided.** Reusing an upload row for the same bytes made
  two concurrent sends of the same chunk race on one temp file, and the loser's rename
  threw ENOENT, which reached the phone as "The server hit an error handling that
  request". Found in run 49266002171's server log, fixed with a per-writer temp name and
  an idempotent rename, proven by `scripts/proof-concurrent-chunks.py`.

The spec also asks for tests of upload (resumable and raw), download with Range, dedup,
webhooks (inbound scope enforcement and outbound signature and retry), pairing, backup and
FTP. Those are the 46 tests in `server/test`, and the ranges they cover are:

- upload: `uploads a 10 MB file in chunks and commits it`, `resumes after an interrupted upload without resending chunks`, `rejects a chunk whose hash does not match`, `enforces the size cap before accepting the body`, `clears chunks when the assembled file fails its sha256`
- download: `downloads with Range and ETag`
- dedup: `dedupes identical bytes and reports the saving`, `two clients uploading the same bytes at once both succeed and store one blob`
- webhooks: `refuses a path outside the token's folder`, `private addresses are refused unless the config allows them`, `a file upload delivers a signed event that verifies`, `a 500 is retried, then delivered`
- pairing: `a QR code pairs a device and the device token works`
- backup: `backup-all estimates and streams`
- FTP: the two tests named above, plus `MKD`, `SIZE`, `LIST`, `DELE` in the same test

## One link in the chain that no green run has exercised yet

The evidence run pulls what the scale test measured out of the device
(`files/scale-result.txt`) so the numbers are a record rather than a green tick. That line,
and the gate line that names the scale test, arrived in `92d49be`, which is *after* the last
green emulator run (`48976275874` on `9020302`). That run's log ends at the gate and its
artifact has no `scale-result.txt`, because the code to write one did not exist yet.

So the numbers have never been produced by CI. The next capture run is the first that will,
and its artifact must contain a `scale-result.txt` with the measured counts. If that file is
missing or empty while the gate still passes, the gate is incomplete: it proves the test ran,
not that anyone can read what it measured.

Run all of it with:

```sh
bash scripts/contrast-sweep/run.sh bundle   # what a cold first visit downloads, per file
bun test web/test             # 22 web client tests: the request layer, the upload state machine, the copy path
bash scripts/verify-local.sh   # 19 checks, the ones that need no device
bun test server/test           # the 46 server tests on their own
bun run bench                  # the five budgets
```

## Path to a live file list, not built

The web client has no live channel: no SSE and no WebSocket anywhere in `server/src` or
`web/src`. What exists is the signed outbound webhook stream (`server/src/webhooks/sign.ts`,
`webhook-signature` over `{id}.{timestamp}.{body}`), written for bots. A live list is that
stream pointed at the browser instead of at a bot URL: an authenticated SSE endpoint on the
same server that publishes the events already dispatched, with the client re-reading only the
folders it is showing. Until then the client re-reads the current folder when the tab becomes
visible and when the window regains focus (`web/src/views/files.ts`), measured at one extra
`/api/files` request per focus (3 to 4), and nothing on a timer.

## The list is never older than the screen

The one form of the stale-list bug a person can see, measured in the real client: do the
thing, count the rows, reload, count again. A disagreement is the bug.

| Action | Rows after the action | Rows after a reload |
| --- | --- | --- |
| Drop a file, before the fix | 5 | 6 |
| Drop a file, after the fix | 6 | 6 |
| Move a file to trash from its row menu | 4 | 4 |

Every user-initiated mutation already ended in `await refresh()`; the gap was a file that
arrived from elsewhere, which the page could not know about. It now re-reads the current
folder once when the tab becomes visible and once when the window regains focus, measured at
one extra `/api/files` request (3 to 4), and nothing on a timer.
