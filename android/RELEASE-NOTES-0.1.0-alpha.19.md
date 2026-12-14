# KFiles 0.1.0-alpha.19

alpha.18 answered the design audit. This one answers the acceptance list: each clause in
`docs/ACCEPTANCE.md` was run against a real server, and four of them turned up defects
that reading the code had not. What was measured on a device and what was not is at the
end, as always.

## Found by running the list, and fixed

- **An FTP upload was recorded with the hash of nothing.** `STOR` created a hasher and
  never fed it a byte: the data path wrote chunks to the file and not to the hash, so
  every file that arrived over FTP was recorded as `e3b0c442…`, the sha256 of an empty
  string. The chunks now reach the hasher on both data paths, and a file uploaded over
  FTP today is stored and listed under the hash of its own bytes.

  **What this means for an instance that used FTP before this build, in its own
  paragraph because it is not the same statement.** Storage is content-addressed by that
  hash, so the first file that arrived over FTP became the one blob and every later FTP
  upload was treated as a duplicate of it. Measured, not inferred: writing three files
  with the pre-fix build (two distinct, one an overwrite of the first) and reading the
  store with this build shows both records holding the *first* file's bytes, and the
  overwrite never taking effect. Nothing here repairs or deletes anything. Those files
  can only be recovered from their originals or from a backup; the bytes the server holds
  for every FTP upload after the first are not that file, and no amount of rehashing
  changes what is on disk. Files uploaded through the app, the web client or the HTTP API
  are unaffected: those paths always hashed correctly.
- **Two writers on one upload collided.** Reusing an upload row for the same bytes — the
  change that lets a reload resume — meant two concurrent sends of the same chunk wrote
  one temp file, and the loser's rename threw ENOENT. On the phone that read as "The
  server hit an error handling that request". Each write gets its own temp name now and
  the rename is idempotent when the chunk is already in place.
- **A failed transfer showed a filesystem path.** The row printed the exception's own
  message, and for an unreadable file that message is the path, cut off mid-path. The
  cause underneath was a content URI ending in a slash giving an empty display name, so
  the upload tried to read the uploads directory itself. A blank name falls back to
  `shared-upload.bin`, the row shows a reason a person can act on, and the exception and
  its stack go to the log.
- **An export of an empty table was a zero-byte file,** which a reader cannot tell apart
  from a broken one. `Export all` now writes the column header for tables with no rows.

## Changed

- **An unfinished upload survives the app dying.** The queue lived in memory alone while
  the drop zone promised "resumes after a reload". It is written to disk now, intake
  copies live in `filesDir` instead of `cacheDir` so their bytes survive, and on launch
  the app re-enqueues what is unfinished and drops the tasks whose files are gone.
  Measured on the emulator, with both radios off and the device unable to reach the host:
  the upload did not finish on its own in 60 s, the app was force-stopped and started
  again with the network up, and it finished 36 s later. The 268,435,456 bytes on the
  server are byte-identical to the file on the phone.
- **A paused upload finishes by itself when the network returns.** The same cut on this
  build: the row read "Paused at 16 MB of 256 MB. It continues when the network is back.",
  and 24 s after the network came back it finished on its own, with nothing pressed. The
  268,435,456 bytes on the server are byte-identical to the file on the phone.
- **A dropped network pauses the upload instead of failing it.** Nothing retried while the
  app was open: the row went to Failed with the raw reason and the only way forward was to
  choose the file again. An upload that loses the network now lands on Paused, says how
  far it got, and offers Continue, which asks the server what it holds and sends only the
  rest. While something is paused the app listens for a validated network and resumes on
  its own when one arrives, once per network return, so a captive portal cannot make the
  row flicker. The "uploaded in" figure at the end counts only the time actually moving.
- **The server can resume an upload across a restart.** `POST /api/upload/init` inserted
  a new row every time, so a re-enqueued task would have started from zero. It hands back
  the open upload for the same folder, name, size and sha256, with the chunks it holds.
- **The selection bar has one name and fits, at every text scale.** "Move to trash" did
  not fit beside "Move to…": at 1.0 text scale it drew "Move" and a trash glyph. The
  destructive button is icon-only now and its accessibility label is still "Move to
  trash". At 200% the row could not hold three actions at all: it drew "1 SELECTED",
  "Share", a button clipped to "Mo" and pushed the trash button off the screen entirely.
  Above 1.4 text scale the count takes its own line and the actions wrap underneath it;
  below that the bar is the same single row it was.
- **A nav label stops growing before it runs out of room.** At 200% text the bottom bar
  could only draw "Conne…" and "Settin…". The word under a nav icon is support - the icon
  and the spoken name both carry the destination - so it now stops growing at 1.3x while
  every other word on the screen follows the setting, and the full name stays in the
  content description so a screen reader still says "Connect".
- **A long file name keeps its extension.** Names wrapped wherever they ran out of room,
  so the list read "budget-2026.c" and then "sv", and a name cut inside its extension
  reads as a damaged file rather than a long one. The stem now elides and the extension
  is drawn whole beside it: "budget-2…csv".
- **The design picker's specimen shows structure, not only type.** Trove's card draws the
  tracked eyebrow and a one-line pinned row; Ink's draws neither, from the tokens
  (`eyebrow`, `pinned`) rather than a case in the picker.

## What was measured, and what was not

Measured by running the thing and reading the result:

- `scripts/proof-resume.py`: the socket is closed with half of a chunk written, the server
  reports `received [0]`, the resumed upload finishes, and the 700,000 bytes read back are
  byte-identical.
- `scripts/proof-web-resume.mjs`: the real web client in Chrome, cut at the browser's own
  network layer mid-upload, page reloaded, same file dropped again. Cut at 3 of 10 chunks,
  the second drop sent chunks 3 to 9; cut at 5, it sent 5 to 9. Both times the server held
  41,943,040 bytes at the sha256 of the file on disk.
- `scripts/proof-export.py`: Export All 2,234 bytes with an index naming all three
  uploaded files; Backup All 300,415 bytes with all three files byte-identical.
- `scripts/proof-ftp.py`: 300,000 bytes stored over FTP, read back byte-identical, and the
  HTTP API lists the same file under the same sha256.
- `scripts/proof-webhook.py`: one multipart curl produces a `file.uploaded` delivery
  naming that file id; the HMAC recomputed independently matches, and a tampered body
  does not.
- `scripts/proof-concurrent-chunks.py`: two simultaneous writes of the same chunk both
  answer 200 and the finished file is byte-identical.
- `bun run bench`: 4 of 5 budgets. Idle RSS is 41.9 MB median of five boots against a
  40 MB budget whose floor alone is 28.5 MB; the budget stays where the owner left it and
  the row in `docs/ACCEPTANCE.md` stays "Not met".
- On the emulator: three back probes, the design specimens, the spacing sweep changing no
  pixel on Files, and the QR decode path through the same function the camera frames go
  through (19 instrumented tests, 0 failures).
- The 200% text sweep, run 49317404760: every screen the bar carries plus Webhooks and
  Backups, in both designs, all 14 clean. Checked three ways. Rectangles from the accessibility dump catch a node that
  leaves the screen, two labels drawn on top of each other, and a label that is the start
  of one the screen is known to carry. And because the dump reports the string Compose was
  given rather than the string it drew - a bar reading "Conne…" is still "Connect" in the
  dump - every shared text component also reports its own layout overflow, and a screen
  that logs one fails the run.

Not measured, and not claimed here:

- **A real QR camera scan.** The payload path is tested with a QR encoded to a frame; a
  phone in hand is the only thing that can prove the camera.
- **The haptics and the tab transition.** Neither can be photographed.
- **Continue, and the reload after a pause.** The capture put a cut through the paused
  upload and the automatic rung finished it first, 24 s after the network returned, so
  neither Continue nor a reload was needed and neither was exercised in that run. They
  are on the screen and in the queue, and this release does not claim them as measured.
- **The trove-shares picture in this run.** The sweep photographed it in the Ink design
  and the Trove design's Shares screen did not come up on the tap, so its 200% picture is
  missing from this run. The 1.0 picture of that screen exists from run 49285655918, and
  the check that failed is the harness's, not the screen's.
- **Two interruptions this proof got wrong before it was trusted.** It passed twice
  without testing anything, and both times the screenshot caught it: the first version
  finished the upload before the cut, and the second turned off wifi while the emulator's
  mobile data stayed up (the shot shows 3G and a transfer still moving at 31 MB/s). It now
  turns off both radios, pings the host, and fails with "RESUME PROOF INVALID" if the
  device can still reach the server.
