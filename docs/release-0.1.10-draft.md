# Draft notes for the next desktop release

Not published. The release page is his.

## KFiles desktop 0.1.10

This one is about proving the client does what the web does, screen by screen, rather than
about a single defect.

## Added

- **A probe for the page's load error and its Retry.** Run against a live server, it points
  the view at a folder that cannot exist, waits for the page to say so, presses Retry, and
  checks the page really asked the server again. Building it found a real defect: every
  page error's Retry called the files list's refresh, so on Shares, Trash and Webhooks it
  listed files instead of reloading the page, and on Files it could not clear the error at
  all. It now reloads the page it belongs to.
- **The token sheet's Copy button, read back from the clipboard.** The webhooks probe presses
  it with the curl the sheet shows and compares what the clipboard holds a tick later. That
  proves the client put the exact string on the clipboard; it cannot prove a person's desktop
  pastes it into their own application, and the parity row says so.
- **A 410 now says what the server says.** "The stored bytes for this file are missing", "this
  link has expired", "that code expired" are three different things, and the client answered
  all three with "the server refused that".

## Parity: every screen, and what backs it

The list now lives at the top of `docs/ACCEPTANCE-DESKTOP.md`, one row per web route with the
desktop view, the probes and frames behind it, and what is open. In short:

| Screen | Backed by |
| --- | --- |
| Sign in | `--login-probe`, frames at two sizes, the six-size audit |
| Files, list | twelve probes (nav, search, sort, select, upload, zip, move, copy, save, resume, refuse, dialog) plus the audit |
| Files, grid | `--grid`, the coverage floor, the clip check on the tiles |
| File sheets | the audit fixture's frames and the clip check on the panel |
| Previews | `--preview-probe`; PDF and video are not built |
| Shares | `--copy-probe`, `--options-probe`, `--revoke-probe`, frames |
| Trash | `--confirm-probe`, `--fixture-probe`, `--trash-notice-probe` |
| Webhooks | `--webhooks-probe` (which now reads the Copy button back), `--fixture-probe`, `--confirm-probe` |
| Connect | `--account-probe`, `--fixture-probe` |
| Settings | `--settings-probe`, `--account-probe`, `--empty-probe` |
| Window and keyboard | `--tab-probe`, `--nav-probe`, `--refuse-probe` |

## What moved from gap to classified

- **Pagination past one page of files is not a divergence.** The web is not paged either: both
  clients ask for the folder and show "Showing the first N of M items. Move some into folders
  to see the rest." when the server caps the listing. The desktop has that sentence; what it
  lacks is a fixture with more items than the cap.
- **A file whose bytes are gone, a link past its expiry, and the accent colour** all have their
  behaviour in the client and a test or a token behind them. What each still lacks is a
  fixture or a frame that shows it, which is not the same as a missing feature and is not
  written here as if it were.

## What was not tested

- The three that are his call: dropping a file on the list, PDF and video preview, and the
  Windows window. None of them is in this build.
- Windows: the same source builds and its tests run on `windows-latest`. Nobody has opened the
  window there.
- A real wheel or trackpad: the scroll offsets in the screenshots were set by the client's own
  review property, not by fingers.
- The probe flags are not in this build: they are compiled out of a release build and refused
  as unknown arguments, which is checked on the published binary before this page goes up.
