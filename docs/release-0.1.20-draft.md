# Draft notes for the next desktop release

Not published. The release page is his.

## KFiles desktop 0.1.20

Four places where the window knew something and did not say it.

## Fixed

- **A download says what it is doing.** Pressing Download greyed out every button and then
  said nothing until the file was done, while the client knew exactly how many bytes had
  landed. The transfer strip now carries a line for it - the percentage and the size, or the
  bytes so far when the server sends no length - and the bytes stream straight to disk, so a
  large file no longer sits in memory whole.
- **The Zip button says "Zipping..." only when it is zipping.** Its label was tied to the one
  busy flag every file action sets, so a download, an upload or a move made the button claim
  an archive nobody asked for. It reads its own flag now; the disabling still comes from the
  shared one.
- **A search says it is still out.** Typing starts a request a quarter-second after the last
  key, and until it answers the list still shows the rows for the older query. The toolbar
  reads "Searching…" beside the field, in a wide window and in a 320 px one.
- **The rows say which question they answer.** A line under the toolbar names the query the
  rows were fetched for whenever the box holds a different one - "Showing results for
  "photo"", or "Showing every file in this folder" when the list is unfiltered. This works
  only because `applied-query` now means what it says: it was being set when the request went
  out, so it named the search in flight rather than the rows on screen, and the empty state
  could have claimed "no matches" for a query that had not answered.

## How this was checked

- A proxy that delays a second and trickles the response body: the download row reads
  "waiting / 0%" while the request is out, then 13%, 25%, 38%, 50%, 63%, 75%, 88% "of
  6.0 MB", then "done". A finished row goes after a moment; a failed one keeps its sentence.
- The same proxy holding only the search: "zebra" in the box, "Searching…" beside it, and
  "Showing every file in this folder" under the toolbar - the rows saying what they are.
  The same run at 320x700 shows the label in a narrow window.
- Before and after frames of the Zip button during a download: "Zipping..." then "Zip".
- The published AppImage's checksum matches the shipped `SHA256SUMS`, it prints
  `kfiles-desktop 0.1.20`, and it refuses the probe flags as unknown arguments.

## What was not tested

- **An upload or a download that fails part-way**: the resumption path is older than this
  release and was not re-measured here.
- **Windows**: the same source builds and its tests run on `windows-latest`, and
  `KFiles-windows-x86_64.zip` is that build. On the runner the exe is read back as
  GUI-subsystem, not console, and `kfiles-desktop.exe --version` prints there.
  Nobody has opened the window on Windows: there is no Windows machine here to
  open it on.
- **A real wheel or trackpad**: the scroll offsets in the screenshots were set by
  the client's own review property. A headless capture cannot turn a wheel.
- **Long sessions**: no run covers hours of use, a resume from sleep, or a server
  restart while the window is open.
- **Text selection and copy inside the window**, and **screen readers**: not walked.
- **The packages themselves**: the `.deb` is installed and run under Xvfb on the
  runner, and the AppImage is assembled and executed on a Linux machine before it
  is attached. The `.rpm` and the `.flatpak` are built and attached here but
  installed on no machine: this one has no flatpak runtime, so the bundle was
  checked as a bundle and never started.

Every action and state against the web client is listed, with the rows nobody has
walked marked as such, in `docs/DESKTOP-AUDIT.md`.
