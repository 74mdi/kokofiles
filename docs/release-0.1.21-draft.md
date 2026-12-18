# Draft notes for the next desktop release

Not published. The release page is his.

## KFiles desktop 0.1.21

What the window says when the server is not there, and what it looks like in a narrow one.

## Fixed

- **A dead server is not a missing folder.** The Files page turned every failure into "This
  folder could not be loaded", including the case where nothing answered at all, while the
  toast underneath already said "Couldn't reach the server". It says the connection failed
  now, with "The connection failed." under it, and the other failures carry the server's own
  answer as the second line instead of repeating the first.
- **No label without its value.** The Trash subtitle read "Deleted files stay , then the
  server clears them" whenever the retention number had not arrived; Connect said "server
  fingerprint" over nothing; Webhooks left "OUTBOUND ENDPOINTS" and its button over empty
  space after a failed load.
- **One page, one answer about whether the server is there.** With a load failed, Webhooks
  hid "New endpoint" while keeping "New token", and Shares kept "New link". The rule now:
  controls belonging to a part that loaded stay, controls belonging to the part that failed
  go, and a retry is not a control - it is the offer. Sign out stays whatever the server is
  doing, because it ends the session on this machine.
- **The Settings buttons exist below 768 px.** They were drawn only above that width, so a
  narrow window offered none of Export all, Backup all files, Empty trash or Sign out - no
  way to sign out at all. Below the split they are a column of full-width buttons.
- **The settings rows stack in a narrow window.** Side by side, the label column was about a
  finger wide and "Used only for selection, focus and active indicators" ran to six lines
  beside its swatch. The wide layout is unchanged, byte for byte.
- **The search placeholder fits its row**: "Search this folder" was cut to "Search this
  fold" at 450 px, and reads "Search" below 640.

## How this was checked

- A saved session pointed at a dead port, walked page by page and photographed: Files,
  Shares, Trash, Settings, Webhooks, Connect.
- The same page at 1280 and at 450, with the wide frame byte-identical before and after the
  stacking change.
- The published AppImage's checksum matches the shipped `SHA256SUMS`, it prints
  `kfiles-desktop 0.1.21`, and it refuses the probe flags as unknown arguments.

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
