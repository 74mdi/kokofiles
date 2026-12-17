# Draft notes for the next desktop release

Not published. The release page is his.

## KFiles desktop 0.1.11

This one closes the parity list: every row that said "built but unproven" now has a probe that
proves it on the running window, with a frame.

## Added

- **A probe for a file whose stored bytes are gone.** It uploads a file of its own, removes
  that file's blob from the data directory, presses the row's Download from inside the process
  and checks the page shows the server's own sentence - "The stored bytes for this file are
  missing." - rather than the client's old "the server refused that".
- **A probe for a share past its expiry.** The server multiplies `expires_hours` by 3600, so a
  tiny positive value rounds to zero and the share is expired the moment it is created; the
  probe makes one, opens Shares and checks the row's own expiry text is "expired", beside a
  share that says "no expiry" in the same column.
- **A probe for the accent the window draws.** It switches to the other design through the same
  callback the design card calls, reads the accent the window reports, and holds it against the
  accent the server sent for that design - the payload the web draws from - then switches back.
  On the fixture: `trove` draws `#18181B`, which is what the server says for it. The old row
  rested on a test that parsed hexes, which tests the parser, not the window.

## Parity: every screen, and what backs it

The list lives at the top of `docs/ACCEPTANCE-DESKTOP.md`, one row per web route with the
desktop view, the probes and frames behind it, and what is open:

| Screen | Backed by |
| --- | --- |
| Sign in | `--login-probe`, frames at two sizes, the six-size audit |
| Files, list | twelve probes plus the audit, and now `--gone-probe` for a 410 |
| Files, grid | `--grid`, the coverage floor, the clip check on the tiles |
| File sheets | the audit fixture's frames and the clip check on the panel |
| Previews | `--preview-probe`; PDF and video are not built |
| Shares | `--copy-probe`, `--options-probe`, `--revoke-probe`, and `--expired-probe` for the expired badge |
| Trash | `--confirm-probe`, `--fixture-probe`, `--trash-notice-probe` |
| Webhooks | `--webhooks-probe` (which reads the Copy button back), `--fixture-probe`, `--confirm-probe` |
| Connect | `--account-probe`, `--fixture-probe` |
| Settings | `--settings-probe`, `--account-probe`, `--empty-probe`, and `--design-probe` for the accent |
| Window and keyboard | `--tab-probe`, `--nav-probe`, `--refuse-probe` |

## Rows that moved, and why

- **A file whose bytes are gone (410): proven.** The client now shows the server's sentence,
  and the probe presses the row's Download from inside the process.
- **A link past its expiry: proven.** The row's own expiry text is checked, and the frame shows
  an expired share beside one with no expiry.
- **Motion and accent colour: proven for the accent.** The window's drawn accent is compared
  with the server's value for the design it switched to.
- **Pagination past one page of files: neither a gap nor a divergence.** The web is not paged
  either; both clients show "Showing the first N of M items" when the server caps the listing.
  What is missing is a fixture with more items than the cap, which is not a feature.

## What was not tested

- The three that are his call: dropping a file on the list, PDF and video preview, and the
  Windows window. None of them is in this build.
- Windows: the same source builds and its tests run on `windows-latest`. Nobody has opened the
  window there.
- A real wheel or trackpad: the scroll offsets in the screenshots were set by the client's own
  review property, not by fingers.
- The probe flags are not in this build: they are compiled out of a release build and refused
  as unknown arguments, which is checked on the published binary before this page goes up.
