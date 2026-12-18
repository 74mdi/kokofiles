# Draft notes for the next desktop release

Not published. The release page is his.

## KFiles desktop 0.1.17

The rest of the buttons that send something, counted.

## Fixed

- **Upload refuses a second press.** Two presses started two upload sessions for the same file
  (two `POST /api/upload/init`), which is two copies. The strip is the state: while any row is
  queued or sending, another press has nothing to add.
- **Restore from trash refuses a second press.** The trash list does not change until the answer
  lands, so the row was still there for the second press and the same item was restored twice.
- **One pairing code at a time.** Two presses made two codes, and the second is the one on
  screen, so the first was a code nobody ever saw.

## How this was checked

- Every action the probe presses, twice, half a second apart, through a server that answers three
  seconds late, with the requests printed: rename, move, revoke a share, delete a webhook,
  upload, restore, empty trash, pair a device. One action request each now. Before: move and
  upload and restore and pair each sent two.
- The probe refuses rather than reporting a count when the list or sheet it needs is not there,
  and exits non-zero with a FAIL line. Two of these first read as zero against a server that had
  no shares and no endpoints: nothing was pressed and a zero went into a report as if it were a
  measurement.
- The published AppImage's checksum matches the shipped SHA256SUMS, it prints
  `kfiles-desktop 0.1.17`, and it refuses the probe flags as unknown arguments.

## What was not tested

- The three that are his call: dropping a file on the list, PDF and video preview, and the
  Windows window.
- Windows: the same source builds and its tests run on `windows-latest`. Nobody has opened the
  window there.
- A real wheel or trackpad: the scroll offsets in the screenshots were set by the client's own
  review property, not by fingers.
