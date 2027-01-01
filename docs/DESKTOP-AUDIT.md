# Desktop client: end to end against the web

Every action and every state the web client has, beside what the desktop client does with
it. This is the document to read before saying the desktop is finished, so it is written to
be honest about the rows nobody has walked.

Three marks, and only three:

- **seen**: a frame or a probe output exists in this repository for that row, produced by
  running the client, not by reading the code.
- **compile-only**: the desktop has code for it, it builds, and nobody has watched it work.
- **not built**: the desktop has nothing for it.

A row marked seen names the probe or the capture that shows it. A row marked compile-only
is a promise, not evidence.

## How the marks are produced

Every command below runs through `scripts/desktop-probe.sh`, which asks the binary
whether it has the probes (`--probe-check`) before it runs anything and refuses a
binary that cannot answer. A probe is compiled out of a release build, and a probe
that was never compiled in asserts nothing while its log reads exactly like a probe
that found nothing. With the wrapper, a run that produces nothing is a refusal rather
than a result.

    cd desktop
    # A probe's own FAIL line is the run's exit status, and a probe that prints no verdict
    # at all is refused too: the wrapper exits non-zero in both cases, so a script can trust
    # the exit code rather than reading the log.
    ../scripts/desktop-probe.sh ./target/debug/kfiles-desktop --screenshot DIR --size 900x600    # nine screens + layout audit
    ../scripts/desktop-probe.sh ./target/debug/kfiles-desktop --screenshot DIR --size 640x480    # the same at the window's minimum
    ../scripts/desktop-probe.sh ./target/debug/kfiles-desktop --sheet-scroll-probe DIR --size 640x480
    ../scripts/desktop-probe.sh ./target/debug/kfiles-desktop --options-probe DIR                # the share sheet's expiry list
    ../scripts/desktop-probe.sh ./target/debug/kfiles-desktop --empty-probe DIR                  # an empty folder, made and opened
    ../scripts/desktop-probe.sh ./target/debug/kfiles-desktop --webhooks-probe DIR               # both webhook logs, held to the pixels
    ../scripts/desktop-probe.sh ./target/debug/kfiles-desktop --confirm-probe DIR                # restore, empty the trash, delete a token, each through its confirm
    # The account probe signs out and signs back in, so it needs the fixture's password in
    # KFILES_PROBE_PASSWORD; without it the sign-in step says INCOMPLETE and the wrapper refuses
    # the run, and it also leaves the saved session deleted, so run it last or sign in again after.
    KFILES_PROBE_PASSWORD=... ../scripts/desktop-probe.sh ./target/debug/kfiles-desktop --account-probe DIR
    ../scripts/desktop-probe.sh ./target/debug/kfiles-desktop --settings-probe DIR               # backup and export, opened and read; the danger zone's confirm
    ../scripts/desktop-probe.sh ./target/debug/kfiles-desktop --copy-probe DIR                   # a share link copied and read back
    ../scripts/desktop-probe.sh ./target/debug/kfiles-desktop --revoke-probe DIR
    ../scripts/desktop-probe.sh ./target/debug/kfiles-desktop --tab-probe DIR                    # tab order, one frame per stop
    ../scripts/desktop-probe.sh ./target/debug/kfiles-desktop --sort-probe DIR
    ../scripts/desktop-probe.sh ./target/debug/kfiles-desktop --nav-probe DIR
    ../scripts/desktop-probe.sh ./target/debug/kfiles-desktop --move-probe DIR
    ../scripts/desktop-probe.sh ./target/debug/kfiles-desktop --refuse-probe DIR
    ../scripts/desktop-probe.sh ./target/debug/kfiles-desktop --upload-probe DIR FILE
    ../scripts/desktop-probe.sh ./target/debug/kfiles-desktop --preview-probe DIR
    ../scripts/desktop-probe.sh ./target/debug/kfiles-desktop --search-probe DIR
    ../scripts/desktop-probe.sh ./target/debug/kfiles-desktop --select-probe DIR
    ../scripts/desktop-probe.sh ./target/debug/kfiles-desktop --menu-probe DIR
    ../scripts/desktop-probe.sh ./target/debug/kfiles-desktop --dialog-probe DIR
    ../scripts/desktop-probe.sh ./target/debug/kfiles-desktop --downloads-probe DIR
    ../scripts/desktop-probe.sh ./target/debug/kfiles-desktop --zip-probe DIR FOLDER     # DIR to write into, FOLDER to zip
    ../scripts/desktop-probe.sh ./target/debug/kfiles-desktop --resume-probe DIR
    ../scripts/desktop-probe.sh ./target/debug/kfiles-desktop --login-probe DIR

The listing is a page, not the account, and every probe has to assume it. `GET /api/files`
clamps `limit` at 2000 (`server/src/http/files.ts`), both clients ask for 2000
(`web/src/api.ts`, `desktop/src/api.rs`) and neither ever sends `offset`, so the fixture's
2012 files arrive as 2003 rows: 2000 files plus the 3 folders, which the server returns
whole. Both clients say so in the same words, "Showing the first N of M items. Move some
into folders to see the rest.", and the sentence is right: the rest is not in the response.
A probe therefore finds its own work by search or by the id the server returned, never by
looking for it in the listing. Three probes were written the other way on 2027-01-01: the
move probe (twice), the resume probe, and the settings probe's cleanup, which removed
nothing and reported ok because it counted leftovers in a page that never held them, leaving
three files in the account on every run. A probe file whose name sorts after the fixture's
`cap*.bin` files is not in the page at all, which is why probe files are prefixed `0-`.

The window has a minimum size, 640x480, and `--size` below it is clamped by the window
itself: asking for 360x400 draws a 640x480 frame. The minimum is where the layout survives,
measured on 2027-01-01 with this audit: at 360 wide it reported 24 problems (text past the
right edge, row actions outside the window), and at 400, 640, 720 and 900 none. It is not
higher, because the app has narrow behaviour of its own (square Folder and Upload buttons at
400 and below, the shortened search placeholder at 640, the destinations menu below 700) and a
minimum above that would make the code unreachable. A command that asks for less than the
minimum is not testing a state a person can reach.

The trash has two coverage floors, 5 empty and 8 with rows, because one number for both states
was the reason the minimum was briefly set to 720: a floor must not decide the shape of the
app. The other screens report well above their floors in both states, so they keep one number
each.

The audit in `--screenshot` fails the run on a control outside the window, a control cut
off by its own panel, a sheet body whose arithmetic disagrees with what was drawn, a body
that overflows with no scroll bar, text past the window's bottom or side, text past the
card it sits in, one text drawn over another, and a screen that reports fewer controls than
its floor. It also fails when a check's own input never arrived.

Two numbers in `--webhooks-probe` come from its own mistakes, and both are load-bearing.
It waits a second before it reads a sheet, because the first version captured 450 ms after
the click and the frame showed the page instead of the sheet: a capture that fires too
early reads as a broken feature. Its endpoint posts to `https://example.com/hook-probe`
rather than to `127.0.0.1`, because the server's SSRF guard refuses loopback targets, which
is the server working; a fixture that cannot be reached is not a delivery, so the log
would have stayed empty and a row count of zero would have matched a server saying zero.

`scripts/pre-push.sh` is installed as `.git/hooks/pre-push` and refuses a push whose desktop
tree is not formatted, because CI's format step was twice the first thing to see a missed
`cargo fmt`. Seen both ways: clean tree passes, an unformatted one refuses.

Two builds, and they are not the same build. The probes are compiled and run from an
incremental debug build, because a full rebuild of this crate is the slowest step in the
loop; the gate before a commit is the clean one, `cargo fmt --check`, `cargo clippy
--all-targets -- -D warnings` and `cargo test` with `CARGO_INCREMENTAL=0`. Every probe is
debug-only, so none of it reaches a release binary.

## Login

| Action or state | Web | Desktop | Mark |
| --- | --- | --- | --- |
| Sign in with a password | `api.login` | same call, `Login` view | seen (`--login-probe`, `--screenshot` at 900x600) |
| Wrong password | inline refusal | inline refusal, field marked | seen (`--screenshot`, `login` screen) |
| Hint under the form | present | present | seen (`--screenshot`; it was cut at 320 before the text check existed) |
| Sign out | `api.logout` | same call, Settings row | seen (`--account-probe`: pressing it puts the window on the login page and the server then says signed in is `false`; the probe's sign-back-in step is skipped unless `KFILES_PROBE_PASSWORD` is set, and says so rather than failing a step it never tried) |

## Files

| Action or state | Web | Desktop | Mark |
| --- | --- | --- | --- |
| List a folder | `api.list` | same call | seen (`--screenshot`, `files` and `files-grid`) |
| Grid view | web has it | yes, `--grid` toggle | seen (`files-grid` frame) |
| Sort menu, five orders, ascending and descending | select | card menu on the page | seen (`--sort-probe`) |
| Open a folder | route change | same | seen (`--nav-probe`) |
| Search | query box | same | seen (`--search-probe`) |
| New folder, and the refusal when the name is empty | `api.newFolder` | same, refuses visibly | seen (`--refuse-probe`) |
| Rename | `api.rename` | same | seen (`--dialog-probe`) |
| Move to a folder, and the refusal for one that does not exist | `api.batch` | same | seen (`--move-probe`) |
| Move to the trash | `api.trashFile`, `api.trashFolder` | same, asks first | seen (`--dialog-probe`) |
| Select rows, select all | checkbox | same | seen (`--select-probe`) |
| Upload one or more files, chunked | `api.upload` | same, picker sheet | seen (`--upload-probe`) |
| Resume an interrupted upload | chunk offsets | same call | seen (`--resume-probe` on a 20 MiB file: 5 chunks of 4 MiB, cut after 2, the second init came back `resumed true` holding chunks [0,1], the second run sent 3 and skipped 2, and the server's copy has the local sha256. It used to stop with an OS error, which was the disk being full rather than the sandbox; with room on the disk it runs end to end) |
| Download a file | `api.downloadUrl` | saved to Downloads, name made safe, no overwrite | seen (`--save-probe`: it uploads 64 KiB of its own, presses that row (found by the file id the server returned in the finish response), checks the bytes in Downloads equal the bytes it uploaded, presses again, and finds the second save written as "name (2).txt" with the first file still holding the uploaded bytes; with `free_path` changed to hand back the taken name, the second press replaces the first and that line fails by name. The naming itself has two unit tests) |
| Download a folder as a zip, with progress | `api.folderZipUrl` | same, card with a bar and a byte count | seen (`--zip-probe` on `/zipdemo`: 3 files, 5900424 bytes written, zip header true, 5 progress reports; `--zip-shot` for the card while it runs) |
| Copy a share link as a link | `copyAndSay(location.origin + api.downloadUrl(id))` | same, absolute URL, read back from the clipboard | seen (`--copy-probe`; unit test for the URL) |
| Row menu on a phone width | folded into the row menu | same | seen (`files` at 360x400) |
| Empty folder | empty state | present | seen (`--screenshot`, empty folder) |
| Error state when the server refuses | toast | toast, verb first | compile-only |
| Image preview in the window | img | same | seen (`--preview-probe`) |
| Text preview in the window | iframe | not built, opens in the default app | not built |
| PDF and video preview | iframe | opens in the default app, no renderer | not built |

## Shares

| Action or state | Web | Desktop | Mark |
| --- | --- | --- | --- |
| List links | `api.shares` | same | seen (`shares` frame) |
| Create a link, with an expiry and an optional password and note | `api.createShare` | same sheet | seen (`--screenshot` `sheet-share`, `--options-probe` for the list) |
| Revoke a link, after confirming | `api.revokeShare` | same, asks first | seen (`--revoke-probe`) |
| Copy a link | `api.downloadUrl` | same | seen (`--copy-probe`) |
| Revoked link shown as revoked | badge | badge | seen (`shares` frame) |

## Trash

| Action or state | Web | Desktop | Mark |
| --- | --- | --- | --- |
| List what is in the trash | `api.trash` | same | seen (`--fixture-probe` opens the trash holding six items, five of them left by earlier runs, and the probe's own folder is found among them by id) |
| Restore one item | `api.restore` | same call | seen (`--confirm-probe`: the row it presses is checked to be its own fixture first, then the folder leaves the trash and is back in the root listing while the other fixture stays trashed) |
| Delete one item for good, after confirming | `api.purge` | same, confirmed, server read back | seen (`--fixture-probe`: it trashes a folder it made, finds that folder's row by the id the server returned, checks the confirm is open with the title "Delete forever" and that the item is still in the trash, then submits and reads the server's trash back with the item gone; with the title changed to "Delete for good" that line fails and the probe presses nothing) |
| Empty the trash, after confirming | `api.emptyTrash` | same | seen (`--confirm-probe`: the confirm is checked open with the title "Empty trash" before Submit, then the trash reads 0 and the fixture is gone; with the handler changed to empty without asking, that line fails) |

## Webhooks

| Action or state | Web | Desktop | Mark |
| --- | --- | --- | --- |
| List endpoints | `api.endpoints` | same | seen (`webhooks` frame) |
| Create an endpoint | `api.createEndpoint` | same | seen (`--webhooks-probe`: the server has one more, and the row appears) |
| Delete an endpoint, after confirming | `api.deleteEndpoint` | same, server read back | seen (`--fixture-probe`: it creates an endpoint of its own, finds its row by id, checks the confirm is open with the title "Delete endpoint" and the endpoint still listed, then submits and reads the server's endpoint list back without it; with the title changed to "Delete webhook" that line fails and the probe presses nothing) |
| Send a test event | `api.testEndpoint` | same call | seen (`--webhooks-probe`: toast "Test event sent") |
| Endpoint log | `api.endpointLog` | same call | seen (`--webhooks-probe`: after a test event the sheet draws with the log title and 1 row against the server's 1, card 558x436 at 361,212 with 559 px of title ink; the same probe fails when the sheet is unmounted) |
| Tokens: list, create, enable or disable, delete | `api.webhookTokens` and the rest | same calls | create, list, enable and disable seen (`--webhooks-probe`: after pressing Pause the server says enabled is false, after pressing again true, and it reads the list's first row before it presses); delete seen (`--confirm-probe`: the row is checked to be the probe's token, the confirm is checked open with the title "Delete token", then the server has no token with that id) |
| Token log | `api.webhookTokenLog` | same call | seen (`--webhooks-probe`: the sheet draws the title and the empty-state sentence against a server with no hits, card 558x436 at 361,212 with 443 px of title ink; the same probe fails when the sheet is unmounted) |

## Connect phone

| Action or state | Web | Desktop | Mark |
| --- | --- | --- | --- |
| Show a pairing code and its QR | `api.pairQr` | same, code, expiry and server URL | seen (`connect` frame) |
| New code | same call | same | seen (`--account-probe`: the page showed a code first, the press replaced it with a different ten-character upper-case hex code). The code itself is not compared with the server's, because the server mints a new one on every ask, so there is nothing to read back: the shape, the change and the clipboard are what the row rests on |
| Copy the code | button | same | seen (`--account-probe`: the clipboard holds the code the page shows, read back with the same clipboard call the row's button uses) |
| Refresh the device list | `api.devices` | same | seen (`--account-probe`: 1 row against the server's 1 on the dev server; on a server with none paired the line says so rather than counting a matching zero as proof) |
| Revoke a device, after confirming, naming it | `api.revokeDevice` | same, server read back | seen (`--fixture-probe`: it pairs a device by claiming a code it asked the server for, finds that device's row by id, checks the confirm is open with the title "Revoke device" and the device's own name in the message, then submits and reads the server's device list back with the device marked revoked; with the name left out of the message that line fails and the probe presses nothing) |
| No devices paired | empty state | present | seen (`connect` frame before pairing) |

## Settings

| Action or state | Web | Desktop | Mark |
| --- | --- | --- | --- |
| Design: Ink or Trove | `api.settings` | same, saved | seen (`settings` frame; the choice persists, compile-only for the save) |
| Theme: light, dark, system | same | same | seen (`settings` frame) |
| Neutral scale | same | same | seen (`settings` frame) |
| Accent colour | same | same | seen (`settings` frame) |
| Density and motion | same | same | seen (`settings` frame) |
| Storage numbers | `api.stats` | same | seen (`settings` frame) |
| Backup estimate and Backup All | `api.backupEstimate`, `api.backupUrl` | same calls, saved to Downloads | seen (`--settings-probe`: the confirm opens with the title and the server's own numbers, 6.6 KB across 3 file(s), nothing is in Downloads before it is answered, one `kfiles-backup.zip` lands with 3 entries whose names are the three fixtures, its real 7.1 KB against the 6.6 KB estimate, and it is deleted by its path with Downloads read back empty. With the handler put back to download on the press, both the confirm line and the nothing-written line fail) |
| Export All | `api.exportUrl` | same call | seen (`--settings-probe`: `kfiles-export.zip` lands with 7 entries, `index.json` and six `.csv` files, and is deleted by its path with Downloads read back empty. No confirm here, because the web's is a plain download link too) |
| Sign out | `api.logout` | same | seen (`--account-probe`: the window lands on the login page and the server says signed in is false; signing back in then reads signed in is true, and that second read is what found the dead cookie the fix before it addressed) |
| Danger zone | empty the trash from Settings | same | seen (`--settings-probe`: this entry point opens the same confirm with the same title, "Empty trash", which is what the row is about, not the trash being empty again) |

## Window and keyboard

| Action or state | Web | Desktop | Mark |
| --- | --- | --- | --- |
| Tab order through a screen | n/a | documented in `docs/keyboard-tab-order.md` | seen (`--tab-probe`, one frame per stop) |
| Escape closes a sheet | n/a | yes | seen (`--tab-probe`, `after-escape` frame) |
| Enter submits a sheet | n/a | yes, and it is why the empty-name refusal had to be visible | seen (`--refuse-probe`) |
| Rail below 700 px, menu button above 480 | n/a | hamburger and nav menu | seen (`--nav-probe` at 640x480: the menu changed 39,866 pixels inside a 180x428 box at (12, 52), and the frame shows the six destinations with the current one ticked) |
| Six destinations from the menu | n/a | same | seen (`--nav-probe`, same frame: Files, Shares, Webhooks, Connect, Trash, Settings) |

## Deliberate divergences from the web

Rows where the desktop does something the web does not, on purpose, with the reason. These
are decisions, not drift: the next person comparing the two clients should find the reason
here rather than rediscover the difference.

- **The no-matches state offers "Clear search", the web offers "Upload files".** Someone who
  has typed a query and matched nothing wants their list back. Uploading is the weaker
  action there, and it is also the wrong one: it uploads into the folder they were searching
  rather than into the search. Seen: `--search-probe` (`search-no-results.png`).
- **The options list is one control at every width.** The web's expiry field is a native
  `<select>`; this client draws its own list so that it can be one control at every width
  and anchored under its field. Seen: `--options-probe` at 400x360, 900x600, 1280x860.

The empty folder state is not one of them, though it was listed here once: the web's own
fixtures never held an empty folder, so nobody had looked at that state. `--empty-probe`
makes one through the API and opens it, so the line is checked rather than assumed. That is
a difference in what was proved, not in what the window does.

Both of the two above stay, and the next build's release notes carry one line each saying
they are deliberate and why.

## The picker's rows at 400x360 were the check's fault, not the list's

The audit reported thirteen problems on the file picker at a short window: rows at 44 and
336 by 343 through 463, the list at 36,163 328x321, its card, and its last line, all "outside
the container that clips it (16,16 368x328)". They were named as known entries for a while.
They were not clipped: the sheet body scrolls (it reports `SheetScroll` at 369,90 4x87), the
rows are below the viewport and reachable, and the check was comparing them against the
dialog's panel instead of the body they scroll in.

Using the body's content box as the container is the obvious fix and is wrong: that box
contains the footer's rows as well, so the title and the buttons were then reported instead
(twenty-three problems). What works is excusing content that sits inside the body's box and
is not its chrome - the buttons and the scroll bar are still held against the panel - and
only while the body actually scrolls: a body whose content already fits its viewport excuses
nothing, or a row past its edge would be excused and really be cut off. Two tests hold both
halves: `content_in_a_scrolling_body_is_not_clipped_but_its_chrome_is` and
`a_body_that_does_not_scroll_excuses_nothing`. At 400x360 and at 1280x860 the audit reported
0 unexplained and 0 known on the day that was written.

**That number is not reproducible, and this paragraph says so rather than repeating it.**
Run on 17 December against the same server data, the same sizes gave 0 at 900x600 and
1280x860, and 3 to 5 at 320x400, 400x360, 400x400, 450x300 and 640x430; a second run at
640x430 in the same minute gave 0. The problems in the failing runs are coverage-floor
lines (`files-error reported 9 controls, floor is 10`, `shares reported 4 controls, floor is
9`), which means the capture measured a screen in its error or empty state rather than with
its rows. So the run currently measures how fast the server answered as much as it measures
the client.

**What actually made it vary: three servers on one port.** Checking the machine rather than
the client, `ss -ltnp` showed three separate server processes all listening on
`127.0.0.1:8787` - two of them on one data directory and one on another. With more than one
listener on a port the kernel hands each new connection to a different process, so a capture
run's requests were split between two databases: the session cookie was valid on one and a
401 on the other. That is why the same build against "the same data" gave 0 in one minute and
5 in the next, and why the failing screens were the signed-in ones (`shares`, `webhooks`,
`trash`) with "The server didn't accept this session. Sign in again." on them. Killing the
duplicates and running one server left the numbers stable and the session errors gone; the
coverage lines that remain are floors measured on an empty database (below).

The coverage line now carries the screen's own error when it has one, so a capture that
measures an error state says which error it measured instead of only that the count fell
short.

The fix for the floors is a fixture the audit builds itself, and it exists now:
`--audit-fixture` makes seven files at the root, three inside a folder, three links and two
files in the trash through the API before the first screen is drawn, keeps every id the
server returned, and removes exactly those afterwards. Names carry the process id and the
millisecond so a run cannot collide with a person's file, and the teardown runs before the
verdict: a run that cannot clean up says which id it could not remove and exits non-zero,
whatever the audit said. With it the audit is 0 unexplained at 320x400, 640x430 and
1280x860.

Both halves are in. The audit refuses to measure anything when more than one process is
listening on the server's port, because that is the fault that cost an hour to find, and it
proved both ways: a second server on the same port makes the run print AUDIT REFUSED and
measure nothing, and killing the duplicate lets the same run report 0. And the teardown
works: with the server's purge deleting revoked share rows first, a run removes the 14 items
it makes and exits 0.

Measured on 17 December, one run per size, fixture on, one server on the port: 0 unexplained
at 320x400, 400x360, 400x400, 450x300, 640x430, 900x600 and 1280x860, every run removing the
14 items it made. That is the number a release note may quote, with the sizes and the data
it was measured on.

**Measured after the duplicate servers were killed**, one server, signed-in session, a
three-item fixture at the root: 0 unexplained at 900x600 and 1280x860; 2 at 320x400 and
400x360 (`shares` 3 controls against a floor of 9, `trash` 3 against 8 - both empty on that
database); 3 at 450x300 and 640x430 (the same two plus `files-grid` 24 against 26). None of
those lines is about the client's layout: they are floors that assume rows the database did
not have.

## A sheet whose body was sized from an estimate clipped its own field

At 320x400 and 400x360 the audit reported, for `sheet-newfolder` and `sheet-rename`, that the
body held 93 px of content in a 79 px viewport (new-folder) and 79 in 55 (rename) with nothing
to say it scrolled, and that the sheet had worked out 55 px of content where 79 was drawn.
Both were real: the frame showed the rename sheet's name field cut off at the bottom edge of
the body, half the input hidden behind the buttons, with no scroll bar because the viewport
was the sheet's own estimate and the estimate said everything fitted.

The panel sizes its viewport from `body-content`, arithmetic built on constants (a 17 px
label, a 4 px gap, a 34 px control, a 24 px sentence). A sentence that wraps to two lines at
320 px is taller than 24, and the layout knows the real number. The viewport is now
`min(max(body-content, body.preferred-height), body-cap)`: the arithmetic is still the
estimate it always was, the layout's own preferred height is the floor, and the cap still
keeps the panel inside the window. The scroll bar's condition, the flickable's
`content-height` and its offset clamp all read the same number, so the bar appears exactly
when content passes the viewport.

Both lines are gone at 320x400 and 400x360, and the frame shows the whole field. The
remaining lines at those sizes are the coverage floors described above.

## A check's report is not evidence until a frame shows the same thing

Written after `--card-clip-probe`, because the check passed three times while the picture said
otherwise. The probe draws one control past the files table card's right edge, and the audit
has to report it as cut. Each of these was green in the audit and wrong on screen:

1. The control was drawn in `Theme.muted`, the card's own surface. Twenty pixels of it sat
   inside the edge and read as nothing; the forty past the edge were clipped away by the card
   being tested. The report was right and the frame proved nothing.
2. Made magenta, it was still a child of the `Card` component, so every instance's rows painted
   over it. The audit collected the rect and reported the cut; the frame showed a clean card.
3. Magenta and on top, `x: self.width - 40px` used the bar's own width, so it sat next to the
   checkbox, well inside the card. The check correctly reported nothing, and only the frame
   said why.

The rule: when a check is new, or its subject is a pixel, the frame is the evidence and the
check is the claim. Look at the picture before believing the line. A check that reports the
right thing about the wrong picture will keep doing so, and the next person reads the line and
not the picture.

## What is not covered here

- **Windows**: the same code builds and its tests run on `windows-latest` in CI. Nobody has
  opened the window on Windows. Every row above is a Linux row.
- **A real wheel or trackpad**: a headless capture cannot turn a wheel. The page does not
  move under a synthetic one either, so scroll offsets in this document were set by the
  client's own review property, not by a person's fingers.
- **Slow or failing networks**: nothing here was walked against a server that stalls. The
  error toasts are compile-only.
- **Long sessions**: no row was checked after hours of use, a resume from sleep, or a
  server restart while the window is open.
- **Two probes that did not run here, and the reason**: `--downloads-probe` and
  `--resume-probe` both stopped with an OS error, which was the disk being full, not
  something the sandbox forbids. With room they both run: the resume probe is now in the
  table with its offsets, and the downloads probe writes the export and backup zips. The
  single file's download, which neither of them covered, is now `--save-probe`.
- **Accessibility**: no screen reader was run against this client.
- **The coverage floor no longer separates the webhooks page's two states.** With no token
  and no endpoint the page draws two empty states and reports 9 controls where the
  populated page reports 10, so the floor is 9 and a populated page that lost a control
  would not be caught by it. One number for both states is the cost; the alternative is a
  floor that knows which state it is looking at, which the error state already has.

## Two calls that were the user's, decided here

He was asked twice and has not answered, and his standing rule is that routine build
decisions are the agent's to make. Both are recorded with the reason.

- **A file dropped on the window uploads, as it does on the web.** The web accepts a drop
  over the whole content area (`web/src/views/files.ts:380`) and continues a broken
  transfer when the same file is dropped again. The desktop now does the same: a `DropArea`
  over the Files page, the paths read in the host from Slint's `data-transfer`, and the
  upload going through the same `start_uploads` the picker uses, which is what makes the
  resume behave identically. A folder dropped on the window says so instead of uploading
  nothing. Seen: `--drop-probe` prints `ok a dropped file is accepted: true`, `ok the drop
  started an upload: rows 0 -> 1`, `ok a dropped folder is not uploaded`.
- **A PDF or a video opens in the system viewer, not inside the window.** The web renders
  a PDF in an `<iframe>` (`web/src/views/files.ts:457`), which is the browser's own
  renderer. The desktop draws every pixel itself and adopts no webview, so the equivalent
  is the operating system's viewer: the same file, opened by the same double-click a person
  would use in a file manager. This is the one place the desktop is deliberately not the
  web, and it is the webview rule that decides it, not a preference.
