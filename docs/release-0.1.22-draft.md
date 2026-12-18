# Draft notes for the next desktop release

Not published. The release page is his.

## KFiles desktop 0.1.22

What the window says when the server refuses, and how the pages fill a narrow one.

## Fixed

- **A refused session is not a missing folder.** Against a server answering 403 the Files
  page read "This folder could not be loaded" with "HTTP 403 - Request failed (403)." under
  it, and the toast read "Request failed (403)." - the client knew the session had been
  refused and blamed the folder, in the HTTP library's words. It says "The server didn't
  accept this session. Sign in again." now, with "The server answered 403." under it, and
  the server's own message when it sends one.
- **The same failure says the same thing on every page.** Files showed the second line and
  every other page hid it behind a "Details" button; it is inline everywhere.
- **One place says it.** When the page is the error, the toast no longer repeats the same
  sentence at the bottom of the same screen.
- **The Settings page fills its window, up to the web's measure.** It was as wide as its
  widest row - about 365 px at every window size, which at 450 squeezed every row into a
  132 px strip and left two thirds of a 1280 window empty. It takes the page's width and
  stops at 880 px, the web's own `.kf-page-measure`.
- **One Sign out button, not two.** The wide actions row was in the file twice.
- **A way out of Shares, Trash, Webhooks and Connect at a narrow width.** Below 700 px the
  rail is hidden and only Files and Settings drew the menu button, so those four pages had
  no way to reach another one. They draw it now, and the four pages take the window's
  width - adding a 28 px icon to a page that was as wide as its widest child pulled them
  into a 120 px strip until the scroll area was given a width too.

## How this was checked

- A saved session pointed at a stub that answers 403 to everything, walked page by page and
  photographed: Files, Shares, Trash, Webhooks, Connect, Settings.
- Ink measured on the frames rather than judged by eye: at 450 every page reaches x=417 of
  450, at 1280 the pages reach 1247 and Settings 1157 because of the cap.
- The menu button photographed opening the rail on each of the four pages, with the page it
  is on ticked.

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
