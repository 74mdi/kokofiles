# Draft notes for the next desktop release

Not published. The release page is his.

## KFiles desktop 0.1.14

Three places the window and the app behind it described a wait wrongly.

## Fixed

- **The pairing card says whether it is waiting or has no code.** An empty box under
  "PAIRING CODE" with a live copy button read as "there is no code", and the button had
  nothing to copy. It now says "Waiting for the server" while the request is out, "No code
  yet" when the answer was an empty one, and the copy button only exists when there is a code.
- **A second press on the token sheet makes nothing.** That sheet stays open while its request
  is out, because the secret has to be shown where the form was, and its button stayed live:
  on a slow link a second press made a second token whose secret was never shown, leaving a
  device that could not be paired and no way to see why. It now uses the same in-flight state
  as the move sheet, and the button reads "Checking..." and refuses until the answer lands.
- **The webhook tests wait long enough to be right.** One of them failed on a commit that
  touched two markdown files, because a real HTTP delivery to a local receiver took longer
  than the test runner's five second default. A timeout there reads as a delivery that never
  happened, which is a much worse claim than a slow runner.

## How this was checked

- The token sheet, by count rather than by picture, same probe and same three-second proxy
  both ways: with the guard removed, two presses made 2 tokens; with it, 2 presses made 1.
  Each run deleted the ids it had made.
- The pairing card, photographed half a second into a three-second request: an empty box with
  a live copy button before, "Waiting for the server" and no button after.
- The published AppImage's checksum matches the shipped SHA256SUMS, it prints
  `kfiles-desktop 0.1.14`, and it refuses the probe flags as unknown arguments.

## What was not tested

- The three that are his call: dropping a file on the list, PDF and video preview, and the
  Windows window.
- Windows: the same source builds and its tests run on `windows-latest`. Nobody has opened the
  window there.
- A real wheel or trackpad: the scroll offsets in the screenshots were set by the client's own
  review property, not by fingers.
