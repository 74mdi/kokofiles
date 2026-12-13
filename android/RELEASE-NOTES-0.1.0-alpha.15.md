# KFiles 0.1.0-alpha.15

Everything since alpha.14, and all of it on the phone. Three things a person could see were
wrong, and one of them was wrong in the data rather than on the screen.

## Fixed on the phone

- **A file picked from the picker keeps its name.** The picker handed the app a document URI,
  and the app took its last path segment as the filename: for a photo or a download that
  segment is the media provider's own id, so a 20 MB file was stored on the server as
  `msf:1000000028`, and the transfer row and the snackbar repeated it. The app now asks the
  content resolver for the display name, which is the name the picker showed, and that is what
  the row, the snackbar and the server record all use. This was in alpha.14: if you uploaded
  from the picker with that build, the file is on the server under that name and can be renamed.
- **A share link says whether it has a password.** A protected link and an open one looked
  identical on the phone: the row's last line carried "password" as its final word and the row
  clipped it away at 360 wide. It is a badge on the row now, and the row's name, URL and state
  line all read in full.
- **A share row prints the part of the URL that identifies it.** The row showed the scheme and
  the host and cut the rest off; it now shows "…/s/<slug>", and Copy link and Open link still
  use the whole URL.
- **Trash asks before it destroys.** Emptying the trash and deleting one item for good used to
  fire on the first tap, with no question, on the one screen where the action cannot be undone.
  Both go through the same filled danger confirm as every other destructive action, with the
  count in the sentence ("Delete 2 items for good?"), and Restore is still one tap.
- **A row's last line is no longer cut by the card's edge.** A row whose content was three
  lines tall grew to exactly its text, so the card's border crossed the last line. Rows now
  carry vertical padding, and one-line rows are unchanged.

## New: an upload you can watch

- **A transfer row that says what is happening.** An upload used to be invisible: the picker
  closed, the screen did nothing while the file went, and a snackbar said "Uploaded" at the
  end. The row shows the file's name, a bar, the bytes the server has acknowledged, the speed,
  the elapsed time, and a Cancel button while it runs. It ends in a named state rather than
  disappearing: "20 MB uploaded in 00:08", or "Cancelled at 4.0 MB of 20 MB · the server keeps
  what arrived", or the failure's reason. The Files list reloads itself when a file lands.
- **The numbers are the server's, not a guess.** The progress comes from the resumable upload's
  own chunk acknowledgements, so the bytes shown are bytes the server has. Measured on the
  device over a link throttled to about 2.4 MB/s: 20,971,520 bytes, 8 seconds end to end, and
  the row read "8.0 MB / 20 MB · 00:03" at 40% while it ran. Cancel at 4.0 MB left the chunks
  on the server and no half-written file in the listing, and choosing the same file again
  picked up where it stopped: the new row's first reading was "20 percent", four of twenty
  megabytes, rather than zero, and it finished from there. That end state says how much was
  already there rather than implying the whole file travelled in the time shown.

## Tests and the release path

- **The evidence run is the same gate as alpha.14**: sixteen instrumented tests, none skipped,
  the scale test by name, and the three scale numbers read from the log rather than a green
  tick.
- **A CI debug build cannot install over the previous one.** Each CI run signs its debug APK
  with its own debug keystore, so `adb install -r` refuses the next one with
  `INSTALL_FAILED_UPDATE_INCOMPATIBLE`. That is two debug keys disagreeing, not a broken APK;
  the RUNBOOK says so next to the note about which app the APK is.

## Known and outstanding

- **There is still no physical phone in the loop.** Every device screenshot and measurement in
  this release comes from the emulator the evidence run drives, so a real phone, its camera and
  its battery behaviour remain untested.
- **The idle RSS budget is still the number it was, and it is the owner's decision.** Asked
  about the miss he said he does not mind, so the budget stays at 40 MB and the measurement
  keeps running rather than being rewritten to 45 to match the code. Last measured 41.0 MB
  median of five boots against a runtime floor of 28.4 MB.
