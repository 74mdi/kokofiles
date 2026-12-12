# KFiles 0.1.0-alpha.12 (Android, debug)

What changed since alpha.11.

## One photo, one row

A backup that ran twice at the same time could put the same photo in your camera
roll folder twice: "roof-13.jpg" and "roof-13 (2).jpg", pointing at the same
bytes. The bytes were never stored twice, so nothing was lost and no space was
used up, but the folder showed a duplicate row for every photo the two passes
overlapped on. Turning camera backup on starts a pass immediately, so tapping
"Back up now" at that moment was enough to do it.

Two changes, and both are needed. The phone now runs one backup pass at a time,
so the scheduled pass and the one you started by hand take turns instead of
racing. And the server treats the same bytes under the same name in the same
folder as one file: a second upload of the same photo returns the record that is
already there instead of adding a second row. That second half also covers a
retry after a timeout, a resumed upload, and any client written later, because it
does not depend on the client behaving.

The same photo under a different name is still two files, so nothing that was
deliberately uploaded twice disappears.

## Backups screen

Carried from alpha.11, which was not delivered: the screen answers while you
watch. "Backing up now" while a pass runs, "Queued, waiting to start" when it is
waiting on Wi-Fi or the charger, and the counts and last-run line when it
finishes, all without leaving the screen. The paragraph under the counts is two
sentences.
