# Server and web client, for the next release

Written as the changes landed, one line each: what was wrong, what it does now.
The phone notes live in the release body; these belong beside them.

## Fixed

- Saving a setting with a body the server could not read answered 200 and changed
  nothing, so a failed save looked saved. It now answers 400 and says the body was
  not valid JSON.
- One corrupt row in the database took a whole screen with it: the activity list,
  the webhook endpoint list and the delivery log all answered 500 for every row
  because one of them would not parse. The bad row is reported in the log and
  skipped, and the rest of the list renders.
- A thumbnail the server could not make was reported as "no thumbnail for this
  file", which blames the file for a broken ffmpeg. It now answers 503 and says
  the thumbnail could not be made.
- "Link copied" could appear when the browser had blocked the copy and the
  clipboard was empty. It now says the copy did not go through and asks you to
  select the link instead.
- Opening a text file whose preview failed left "Loading..." on the screen
  forever. It now says what went wrong.
- An upload whose saved progress could not be read started again from the first
  chunk without a word. The transfer row now says the progress could not be read
  and that it is sending from the start.
- An FTP client that tried to create a folder that was already there, or used a
  name the server cannot store, got the same "550 Could not create directory" for
  both. It now gets "already exists" or the actual reason.
- A webhook that could not be queued left the event stored with no delivery and a
  log line that did not say which event it was. The line now names the event.
- The reason for a server error was only logged when a debug flag was set, while
  the failure itself was always logged: the one line that explained a 500 was the
  one missing. It is always logged now.
- A host that never resolved held webhook delivery open indefinitely. Resolution
  now gives up after five seconds and the delivery is retried.
- The pairing code's countdown kept running after you left the screen. It stops.
- A request the server never answered left the screen waiting with no end. Every call
  now gives up after thirty seconds, five minutes for an upload chunk and for the
  step that assembles a finished upload, and says the server did not answer in time
  so you can try again.

### Web client

- Connect phone put the QR code and the instructions side by side, so on a 360px phone the
  instructions were squeezed into a narrow strip and the code shrank to an empty box. They
  are stacked until there is room for two columns.
- The drop area said "A large upload carries on where it stopped if the connection drops."
  It does not carry on by itself: the same file has to be dropped again, and the sentence
  now says so.
- One failure could put two identical banners on the screen, one from the handler that saw
  it and one from the global rejection listener. The same sentence twice is now one notice
  with one way to dismiss it.
- A failed upload was counted as a pending one, so the transfers panel read "0/1 uploaded"
  for a transfer that had already failed. It now says "0 of 1 uploaded, 1 failed", and
  "2 uploaded" when they are all done.
- A webhook delivery that failed said only "dead". It now says what happened in a
  sentence, with the exact error from the target behind a "Raw error" disclosure.
- A dialog's action button greyed out while its work ran and kept its label, so on a slow
  server saving a name looked like a click that did nothing. It now says "Save name…" and
  tells a screen reader it is busy until the answer comes back.
- A failure could put a bug's own text in front of you: a `TypeError` or a browser's
  "Script error." appeared where a sentence should be, in the notice, the screen-load
  panel, the upload row, the preview, the share dialog and the sign-in form. The server's
  own sentence still shows exactly as written; anything that is a bug in the client now
  says what failed and keeps its detail in the console. `docs/error-messages.md` lists
  every site.
- A keyboard user could not see where they were on the Upload button or in the file list:
  the focus ring was drawn in the same colour as the control it surrounded, and inside the
  list card it was clipped away. Focus is now two bands, paper then ink, so it is visible
  on filled buttons, on the segmented controls and inside the rows.
- A save that failed only existed as a toast that disappeared after 2.6 seconds, and an
  unhandled error said nothing at all. Failures and confirmations now stay on the screen
  until you dismiss them, and a failed save offers to try again.
- With only folders selected, Share and Move did nothing when clicked and Trash ignored
  folders. The two buttons are now disabled with a line saying why, and Trash moves the
  selected folders to the trash as well as the files.
- Page subtitles were set in the same uppercase, wide-tracked style as a 11px label,
  which is a label's job, not a sentence's. They are 13px sentences now, capped at 62
  characters a line.
- Muted text sat just under 4.5:1 on every screen at both widths: 30 of the measured
  pieces of text failed, the worst at 3.49:1. The muted grey is one step darker in every
  light theme and the six phone labels are 11px instead of 10px, and nothing measured on
  Files, Shares, Webhooks, Trash or Settings is under 4.5:1 any more. Below 360px the phone
  tabs keep their icon and drop the word, with the name still there for a screen reader and
  on hover, instead of showing six cut-off words.
- On a phone with a home indicator the bottom navigation sat inside the system gesture
  area, so the tabs were partly unusable. The bar now keeps clear of it, and the page
  leaves room for the taller bar.
- On a phone the page drew a large dashed "drop files to upload" box that a phone cannot
  use, because nothing can be dragged onto a page, and its second line described chunk
  sizes and hashing. The box is gone below 768px, and where it stays it says what a person
  needs to know: a large upload carries on where it stopped if the connection drops.
- On a phone, selecting files pushed the whole list down by 90px because the selection bar
  took a row of its own. It now floats above the navigation, so the rows you are tapping
  stay where they are.
- A file's action menu had no way to move that one file to the trash, so a file could only
  be deleted by selecting it first, while a folder could be deleted from its own menu. Both
  menus now end with Move to trash.
- Folder rows ended in a bare trash button while file rows ended in a menu, so one list
  offered two rules. A folder row now ends in a menu too, with Open, Download as zip and
  Move to trash, which is what its two loose icons did between them.
- The accent colour row read "Custom <swatch> design default", so nothing said that
  clicking opens a colour picker or that "design default" is what Reset restores. The
  button now says "Choose colour", the state sits beside it, and the reset says what it
  resets to.
- In the grid, a folder or a file with no preview drew a 22px glyph inside a 169px box, so
  it read as an empty box rather than as a placeholder. The glyph is 40px now, the same as
  the desktop client's grid.
- The Ink/Trove design switcher sat at the bottom of the navigation on every screen, next
  to the links that change which files you see. It is now only where the other appearance
  settings are, under Design in Settings.
- An empty folder offered "Upload files or create a webhook for your bots", which put a
  bot's job beside the upload button on a screen that cannot create a webhook. It now says
  the folder is empty, offers Upload, and mentions Webhooks as where bots are set up.
- The drop area at the top level read "Drop files to upload to /". It now says "Drop files
  to upload here", and names the folder everywhere else.
- Settings spread a label and the control it sets to opposite edges of a wide screen, 850px
  apart with nothing between them. The page is capped at a readable width, so they read as
  one row.
- Connect pushed the page sideways at 200 % zoom: the pairing code was a fixed 280px box,
  the fingerprint could not wrap, and two button pairs refused to. The code now shrinks to
  fit, the fingerprint wraps, and the buttons stack.
- At 200 % zoom the page ran off the right edge by 79px on Files and 18px on Shares, with
  the header actions, file names and nav labels clipped. Headers and toolbars now wrap,
  and below 360px the phone tabs show their icons with the name kept for a screen reader
  and on hover, instead of six cut-off words.

- The server sent the web client uncompressed: the first visit downloaded 333,196 bytes
  where the same files compressed come to 140,441. Text now goes out gzipped above 1 KB,
  files that are already compressed (woff2, images, zips) go out untouched, and every
  response that varies says so with `Vary: accept-encoding`.

## Changed

- An empty or unreadable request body on the endpoints that need one now answers
  `400 bad_json` instead of `400 bad_request`.
- The thumbnail route answers `503 thumb_failed` where it used to answer
  `415 no_thumb` for a file it could not process. A type with no thumbnail still
  answers `415`.
- The `muted` colour is darker in the four light themes. The token lives in
  `server/src/design.ts`, which both clients generate their theme from, so the phone app
  gets the same fix; its generated `Neutrals.kt` follows with the next Android build
  rather than in this change, because it is Kotlin and this branch does not push Kotlin
  that CI has not compiled.
- Web: a file that finishes uploading now appears in the list straight away instead of waiting for the next page load.
- Web: coming back to the Files tab re-reads the folder, so a file a bot added while the page was in the background is there when you look.
- Web: the Test button on a webhook endpoint says what happened and the status instead of pasting the endpoint's raw error into the toast; that text stays in the delivery log.
- Web: a webhook token's row keeps its folder, size cap and expiry on a phone instead of truncating to an ellipsis.
- Web: a webhook token's expiry reads "expires in 29 d" rather than "just now", and a token past its expiry shows "expired" instead of "on".
- Web: Connect says "Making a code…" and, if the pairing request fails, says so in the code box instead of leaving it blank.
- Web: a file in the trash shows when it was deleted on a phone, where the Deleted column is hidden.
- Web: opening /login while signed in offers a way to the files instead of a bare sentence on an empty page.
- Web: on a phone the Files search box gets its own row instead of being cut to "Search this fol".
- Web: counts read as sentences ("1 file", "2 files") instead of "1 file(s)" and "0 folders".
- Web: a screen that is still loading says "Loading…" instead of showing a blank page.
- Web: a paired device's platform reads "Android" or "iOS" instead of the word the app sent.
- Server: a test reads every error sentence in the source and fails if one is not written for a person.
- Web: an address that does not exist offers a way back to the files instead of one sentence.
- Web: a share page names the file type as a word ("PDF") instead of its MIME type.
- Web: a folder card says when the folder last changed ("changed 2 d ago") instead of the word "folder", which the icon beside it already said; the list view no longer repeats that word in its size column.
- Web: "Share link" in a file's actions sheet opens the share form on its own instead of on top of the sheet you just left, which left that sheet's Cancel and Save name clipped underneath and two dialogs claiming to be modal.
- Web: the self-hosted typefaces are cut down to the glyphs this app can draw, which takes 25.6 KiB off the fonts the server ships and 7.8 KiB off a first visit with no change to the type on screen. Regenerate with `python3 scripts/subset-fonts.py`; it reads the character set out of `web/src` and `server/src`, so a new string with a new character belongs in a new subset, not in a fallback font.
- Web: the stylesheet no longer ships daisyUI. The app's components are its own `kf-*` classes, so 12.4 KB gzipped of daisyUI components and utilities went unused; the one rule the app took from it (the root scrollbar colour) is copied into `app.css` with a note saying where it came from. A first visit to `/files` is 120,994 bytes, under the 120 KB budget for the first time.
- Server: an upload whose bytes are already stored no longer trusts the stored copy by name. A blob left short by a crash or a full disk is now replaced by the verified upload instead of being deduplicated against, which used to hand every reader of that file a truncated copy for good.
- Server: an incomplete upload says "Upload still missing 3 chunks." instead of "chunk(s)", and the message test now fails on any sentence with a form-field plural in it.
- Server: a file whose stored copy lost bytes is refused instead of served. Download, a public share link, a folder zip, export-all, the scheduled backup and FTP all check the blob's length against the file record and answer with a sentence naming the file and both numbers, rather than handing back a short file with a 200.
- Server: the five-minute housekeeping now walks the blobs once and logs any whose length disagrees with the file record, once per path and again only if the length changes. One stat per blob; on this machine 10,000 blobs take 13 ms.
- Server: the FTP login compares the configured password in constant time and ends the connection after five wrong attempts, with a quarter second of delay on each, the same protections the web login already had.
- Server: the blob GC leaves alone anything younger than ten minutes. An upload commits its blob before it inserts the row that points at it, so a pass landing in that window could delete a blob belonging to a file that had just been written.
- Server: moving a file to the trash ends its public share link, and restoring the file brings the link back. A revoked share stays revoked.
- Dev: `scripts/ci-green.sh record <sha>` now checks GitHub for a successful android workflow on that commit and refuses to record the tree otherwise; without a token it refuses rather than guessing, and `--assume-green` records a hand check with a line in `ci/android-green-trees.txt` saying it was asserted rather than verified.
- Dev: `run.sh contrast` exits non-zero when any measured text is under 4.5:1, and `run.sh bundle` prints the 120 KiB budget verdict and exits non-zero when a cold first visit is over it. Both used to print a number and exit 0 whatever it said.
