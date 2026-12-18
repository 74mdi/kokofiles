# Draft notes for the next desktop release

Not published. The release page is his.

## KFiles desktop 0.1.19

What an upload says, and what a failure says.

## Fixed

- **A failure is a sentence everywhere, not only in the middle of the page.** The message under a
  failed load had been fixed; the toasts had not, and a toast reading "timeout: global" - the HTTP
  library's own setting name - appeared under a strip that was saying the right thing. Every
  failure toast now goes through the same sentence, and the server's own words are left alone
  when the server answered at all.
- **Uploads carry their chunks on the long timeout.** A chunk is bytes on the wire, like a
  download; the thirty-second timeout could cut a large chunk off over a slow link and fail an
  upload that was arriving fine. Chunks now get the ten minutes the downloads get.
- **The upload strip's own error line says what happened.** It printed the library's message for
  the same reason the toasts did.

## How this was checked

- A server that accepts the connection and never answers: the upload row reads "waiting" to 28.8
  seconds and then "The server did not answer in time." - an end state, not a wait that never
  ends. A 40 MB file through a three-second proxy fills the bar in steps: 10%, 21%, 31%, 42%,
  52%, 63%, 73%. Both photographed.
- The published AppImage's checksum matches the shipped SHA256SUMS, it prints
  `kfiles-desktop 0.1.19`, and it refuses the probe flags as unknown arguments.

## What was not tested

- An upload that fails part-way through its chunks: the resumption path is older than this
  release and was not re-measured here.
- The three that are his call: dropping a file on the list, PDF and video preview, and the
  Windows window.
- Windows: the same source builds and its tests run on `windows-latest`. Nobody has opened the
  window there.
