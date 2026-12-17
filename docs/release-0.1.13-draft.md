# Draft notes for the next desktop release

Not published. The release page is his.

## KFiles desktop 0.1.13

Two things the window said that were not true, both of them about waiting.

## Fixed

- **A saved session opens the app, not a sign-in form.** While the first request was in
  flight the window drew the sign-in page, and it drew it again whenever that request failed
  for a network reason. A person who was already signed in was asked for a password that was
  never the problem, for as long as the server took to answer. Now a session on disk opens the
  files page with its loading state, and a first request that cannot be answered keeps the app
  open on the error it can name, with the reload every failed load already has.
- **The storage line says it is waiting.** With no figure yet, the rail used to print "Storage
  unavailable" - including during the seconds before anything had failed. It now says it is
  waiting, and keeps "unavailable" for an answer that came back wrong.

## How this was checked

- A server that accepts the connection and answers three seconds late (`scripts/slow-server.py`)
  in front of a disposable dev server, photographed with the client's own search probe. Before:
  the sign-in form 1.8 seconds into a 3 second request. After: the files page, skeleton rows,
  the typed query in the box, and the storage line waiting.
- The published AppImage's checksum matches the shipped SHA256SUMS, it prints
  `kfiles-desktop 0.1.13`, and it refuses the probe flags as unknown arguments.

## What was not tested

- The three that are his call: dropping a file on the list, PDF and video preview, and the
  Windows window.
- Windows: the same source builds and its tests run on `windows-latest`. Nobody has opened the
  window there.
- A real wheel or trackpad: the scroll offsets in the screenshots were set by the client's own
  review property, not by fingers.
