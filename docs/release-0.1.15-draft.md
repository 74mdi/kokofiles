# Draft notes for the next desktop release

Not published. The release page is his.

## KFiles desktop 0.1.15

The buttons on the files page that looked fine, and were not.

## Fixed

- **Download and Zip say they are working and refuse a second press.** On a slow link the
  first press looked like nothing had happened, so a person pressed again and got a second
  download, or a second archive of the same folder. Counted through a server that answers
  three seconds late, with the client's own probe: two presses used to put two identical
  requests on the wire, and now put one. The Zip button reads "Zipping..." and is disabled
  while it works, and the row's download button is disabled with it.
- **A sheet submit with no sheet open does nothing.** After the trash confirm's first press
  the sheet is closed, so a second press arrived with nothing to submit; the submit path ran
  anyway and reloaded the list. Counted, a double press on the trash confirm used to send
  `DELETE`, `GET /api/files`, `GET /api/files` and `GET /api/auth/me`; it now sends `DELETE`
  and one `GET /api/files`.
- **The first listing's skeleton ends when the listing arrives.** Opening on a saved session
  set the files page's loading state, and the first answer applied the rows without clearing
  it, so the skeleton sat under a list that had already arrived until the person navigated
  away and back.

## How this was checked

- By count, not by eye, because every one of these looks correct on a fast link. The client
  keeps a debug-only list of the requests it sends, and `--press-double-probe` presses each
  button twice half a second apart through `scripts/slow-server.py`, then prints the requests
  that went out. Before: 2, 2, and 4 requests. After: 1, 1, and `DELETE` plus one `GET`.
- The published AppImage's checksum matches the shipped SHA256SUMS, it prints
  `kfiles-desktop 0.1.15`, and it refuses the probe flags as unknown arguments.

## What was not tested

- The three that are his call: dropping a file on the list, PDF and video preview, and the
  Windows window.
- Windows: the same source builds and its tests run on `windows-latest`. Nobody has opened the
  window there.
- A real wheel or trackpad: the scroll offsets in the screenshots were set by the client's own
  review property, not by fingers.
