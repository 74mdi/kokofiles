# Desktop parity: every web route and state, and what proves the desktop's

`docs/ACCEPTANCE.md` does this for the server and the two mobile/web clients. This is the
same table for the desktop client: one row per thing the web client can do, what the
desktop does instead, and what actually proves it. **A row with `nothing` in the evidence
column is the work.** Rows are taken from the web's own routes (`web/src/main.ts:168-179`)
and from each view's controls, not from memory of the screens.

Evidence kinds, in descending order of worth:

- `probe:NAME` - a flag on the binary that drives the flow and prints or photographs it.
- `pic:FILE` - a frame that was looked at, in `/downloads/` when it was sent.
- `test:NAME` - a unit test in `desktop/src`.
- `audit` - the six-size layout run (`--screenshot`, 320x400, 400x400, 450x300, 640x430,
  900x600, 1280x860, all 0 unexplained and 0 known).
- `nothing` - unproven. This is the list.

## Shell

| Web behaviour | Desktop | Evidence |
| --- | --- | --- |
| Rail with six destinations | Rail above 700, header menu below it | probe:--nav-probe, pic:rail-701.png, pic:rail-699.png, pic:nav-menu-699-card.png |
| Rail highlight follows the page | Same | probe:--nav-probe |
| Toast for every action | Same, clamped to the window, page reserves its height | pic:toast-long-320.png, pic:toast-short-320.png |
| Sign-in page, centred card, error line | Same, scrolls when the window is short | probe:--login-probe, pic:login-320-scrolled.png |
| Session remembered between launches | Same (`~/.config/kfiles/session.json`) | probe:--account-probe (it signs out and back in, and every other probe run loads the saved session instead of signing in, which is the same file) |
| Sign out | Same | probe:--account-probe |
| Escape closes the open sheet | Same | probe:--dialog-probe (sheet focus scope) |
| Tab reaches every control in order | Focus chain walked | probe:--tab-probe |
| Keyboard shortcuts (web has none beyond Escape) | None | n/a |

## Files (`/files`, `/files/*`)

| Web behaviour | Desktop | Evidence |
| --- | --- | --- |
| List and grid, remembered per session | Same | audit (files, files-grid) |
| Sort menu: four keys and a direction | Same | probe:--menu-probe |
| Search this folder | Same | probe:--search-probe |
| Breadcrumbs, clickable | Same | pic:files-320.png |
| Upload one or many, 4 MiB chunks, resume | Same | probe:--upload-probe, probe:--resume-probe |
| **Drag and drop files onto the page** | **Missing: no drop target at all** | nothing, and why: `docs/DESKTOP-DRAG-AND-DROP.md` (the winit backend forwards no OS drop, so a DropArea would compile and never fire; the options and their costs are there) |
| Open a folder | Same | audit |
| Folder menu: Open, Download as zip, Move to trash | Same, plus rename and move | probe:--zip-probe, probe:--move-probe |
| Toolbar Zip for the folder on screen | Same, with the byte count while it downloads | probe:--zip-shot, pic:zip-card-320-mid.png |
| File menu: preview, download, rename, move, trash | Same | probe:--preview-probe, audit (sheets) |
| Preview: images | Same | pic:preview-sheet-jpg.png |
| Preview: text files | Same: a mono block of the first 200,000 characters on the second surface, "Loading…" until it arrives, and the server's reason when it cannot be read | probe:--preview-probe (kind "text", 110 characters, first line "Shopping list", frame preview.png; with the text branch made unreachable the same run prints FAIL with kind "none") |
| Preview: PDF and video | **Decided: no native renderer, open in the default app instead** | nothing (action not built) |
| Download one file | Same | probe:--save-probe (uploads 64 KiB of its own, presses that row, checks the bytes in Downloads, presses again and finds "name (2).ext" with the first file intact), test:a_name_from_the_server_cannot_climb_out_of_the_downloads_folder, test:a_second_file_with_the_same_name_does_not_replace_the_first |
| Selection bar: count, share, move, trash | Same | probe:--select-probe, pic:select-1280.png |
| Details sheet | Same | audit (sheet-details) |
| Empty folder state | Same | probe:--empty-probe (makes an empty folder through the API, opens it, and the line is in the frame) |
| Load error state with a retry | Same component | nothing |
| Pagination past one page of files | Same | nothing |
| A file whose bytes are gone (410) | Same sentence | nothing |

## Shares (`/shares`)

| Web behaviour | Desktop | Evidence |
| --- | --- | --- |
| List of share links with state | Same | audit (shares) |
| New link: expiry and password | Same, one select-shaped row | probe:--options-probe, pic:share-select-360.png, pic:options-open-360.png |
| Copy a link | Same | `--copy-probe`: copies the first share's link through the same callback the row button uses, reads the clipboard back and fails unless it is the server's address plus the share's path. The preview sheet's Copy link had been copying `/api/files/<id>` with no host. |
| Revoke a link | Same | probe:--revoke-probe, pic:revoke-confirm-half.png. Presses the row's Revoke, checks a Confirm sheet titled "Revoke link" is open and the share is still not revoked, then confirms and checks it is. The failure path (a revoke the server refuses) is not covered. |
| A link past its expiry reads as expired | Same | nothing |

## Webhooks (`/webhooks`)

| Web behaviour | Desktop | Evidence |
| --- | --- | --- |
| List of tokens with scope and expiry | Same | audit (webhooks) |
| New token, shown once | Same: the sheet says the token is shown once and stored as a hash, and prints the curl with the secret in it | probe:--webhooks-probe (creating one opens that sheet and the curl carries the prefix the server stored; with the secret dropped between the response and the sheet the same line fails by name), pic:token-created.png |
| Copy a token | The sheet's Copy button calls the same clipboard call the rest of the client uses | nothing yet: no probe reads the clipboard back for this button |
| Revoke | Same, behind a confirm that names the token | probe:--confirm-probe (deletes its own token through the confirm and reads the server's list back) |
| Delivery log / last status | Same | probe:--webhooks-probe (the sheet draws the server's own row) |

## Connect (`/connect`)

| Web behaviour | Desktop | Evidence |
| --- | --- | --- |
| Devices with last seen | Same | audit (connect) |
| Pair by code and QR | Same, drawn by the client | probe:--account-probe (a new code replaces the old one, and the clipboard holds it); probe:--fixture-probe pairs a device by claiming a code, which is the same call the app makes |
| Endpoints for FTP/WebDAV | Same | audit |
| Remove a device | Same | probe:--fixture-probe (pairs a device of its own, revokes it through the confirm, reads the revoked mark back) |

## Trash (`/trash`)

| Web behaviour | Desktop | Evidence |
| --- | --- | --- |
| Trashed files and folders with age | Same | audit (trash) |
| Restore | Same | probe:--confirm-probe (restores its own folder and checks the server's trash and the root listing) |
| Delete for good, with a confirm | Same | probe:--fixture-probe |
| Retention notice | Same, carrying the server's own number | probe:--confirm-probe (the page says "30 days" and the server's own /api/trash says 30; with the number hard-coded to 14 the line fails by name), pic:trash-1280x860.png |

## Settings (`/settings`)

| Web behaviour | Desktop | Evidence |
| --- | --- | --- |
| Two designs, switched live | Same | audit (settings) |
| Motion, accent colour | Same | nothing |
| Storage figures and dedupe saved | Same | pic (settings) |
| Export all, Backup all | Same, streamed to disk | probe:--downloads-probe |
| Danger zone | Same: Empty trash behind a confirm, and Sign out | pic:settings-1280x1400.png (the section sits below the fold at 860; this frame is outside the audited size set and the design cards stretch at that height, which the nine-size run does not cover), probe:--confirm-probe (empty trash asks first, then the trash reads 0), probe:--account-probe (sign out, then signing back in) |

## Routes that are not the desktop's

| Web route | Why not |
| --- | --- |
| `/s/:slug` | A page for someone who has only a link and no app. The desktop can open one in the browser from the share sheet. |
| `/login` as a page | The desktop has the same form as its first screen. |

## Cross-cutting

| Thing | State | Evidence |
| --- | --- | --- |
| Six-size layout audit, 0 unexplained | Green | audit |
| Text off the bottom, the sides, or out of its card | Reported | test:text_past_the_right_edge_is_reported, test:a_number_crowded_out_of_its_card_is_reported, test:a_text_in_the_next_card_is_not_overflowing_the_first |
| Controls past the window edges, overlapping, hidden | Reported | test (existing layout tests), audit |
| Scroll areas that cannot scroll | Reported | audit |
| Coverage floors per screen | Reported, measured at the widths they apply to | audit |
| Windows: builds and tests in CI | Green on windows-latest | CI |
| **Windows: the window has ever been run** | **Never** | nothing |
| **Packaging: AppImage/.deb, .msi/exe** | AppImage, .deb, .rpm, flatpak and a Windows zip, published on the release page | pic:the desktop-v0.1.7 release page, seven assets with SHA256SUMS; all six download and every sum verifies, the published AppImage prints `kfiles-desktop 0.1.7` and refuses `--screenshot`, `--fixture-probe`, `--trash-notice-probe` and `--audit-fixture` with "unknown argument" |

## Known issues, with numbers

- **An open list leaves 95 px of empty space above the sheet's buttons.** Re-measured on
  the build that sizes the body from the larger of its arithmetic and the layout's preferred
  height (`100614f`), with the share sheet at 900x600 and at 1280x860:
  - List closed: the last field ends 10 px above the buttons at both widths - the body's own
    spacing - so the 85 px this entry used to describe is gone. The body is 144 px tall for
    144 px of content.
  - List open: the panel is 466 px tall at both widths, the list's last row ends 95 px above
    the buttons, and the body is 328 px tall for 243 px of content.
  So the space moved rather than disappeared: it now sits inside the body instead of between
  the body and the footer, and only while a list is open. The body layout still reports more
  preferred height than it draws - the inflation the two earlier arithmetic attempts were
  chasing - and the viewport now inherits it, which is what makes it visible in the body's
  own box. The next step is to find the child that stretches when the list opens, not to size
  the viewport around it.
- **Nothing checks a control clipped by its own container.** With the panel's height
  constant reduced, the share sheet's password field was clipped by the panel's bottom edge
  and the audit still printed `0 unexplained problem(s)` on all nine screens, because it
  looks for controls outside the window and controls drawn over each other. That check is
  the next piece of work.
