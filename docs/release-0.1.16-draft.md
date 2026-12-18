# Draft notes for the next desktop release

Not published. The release page is his.

## KFiles desktop 0.1.16

What happens when a second press, or a dead worker, meets a slow server.

## Fixed

- **A move cannot go out twice.** The move sheet stays open while the destination is checked,
  so a second press arrived while the first was still out and sent a second batch move -
  counted through a server that answers three seconds late: two `POST /api/files/batch` for
  one press pair, now one.
- **A dead zip worker no longer leaves the button disabled.** The in-flight state was cleared
  on the last line of the worker thread, and that line does not run when the thread unwinds, so
  a worker that died left the Zip button disabled until the window was restarted. A guard now
  owns the state and clears it when it is dropped, and a panic inside the worker becomes the
  sentence the person needed - "The archive failed: the download stopped before it finished."

## How this was checked

- By count, on a server that answers three seconds late, with the client's own probe pressing
  each button twice half a second apart and printing the requests that went out. Rename, move,
  revoke a share and delete a webhook endpoint: one request each, where move sent two before.
- The dead worker, by stopping it on purpose: the button is disabled while it is alive and
  enabled again after it dies, with the strip saying the archive failed. The first version of
  that check was worthless - the worker died before the first photograph, so it would have
  passed even if the state had never been claimed - and the check now keeps it alive long
  enough to be seen.
- The probe refuses rather than reporting a count when the sheet it is about to press never
  opened, which is how two of these read as zero the first time: no shares existed, nothing was
  pressed, and a zero went into a report as if it were a measurement.
- The published AppImage's checksum matches the shipped SHA256SUMS, it prints
  `kfiles-desktop 0.1.16`, and it refuses the probe flags as unknown arguments.

## What was not tested

- The three that are his call: dropping a file on the list, PDF and video preview, and the
  Windows window.
- Windows: the same source builds and its tests run on `windows-latest`. Nobody has opened the
  window there.
- A real wheel or trackpad: the scroll offsets in the screenshots were set by the client's own
  review property, not by fingers.
