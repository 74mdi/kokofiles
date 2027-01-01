# KFiles desktop

A native desktop client for the KFiles server: Rust and [Slint](https://slint.dev), no
webview, no GTK, no Electron. It draws the web client's design itself rather than wearing
the desktop's own look, and it talks to the same Bun server over the same documented API
([docs/API.md](../docs/API.md)).

```
desktop/     this client
web/         the web client, whose tokens and type scale this one reproduces
android/     the phone app
server/      the server all three talk to
```

It sits beside the other clients at the top of the repo because it is one: a fourth front
end over one server, not a piece of another.

## The generated UI module is a crate of its own

`ui-gen/` compiles `ui/app.slint` and holds the module Slint writes from it, 158k lines and
14 MB of it, in a crate of its own. `src/` depends on that crate and re-exports its items,
so `AppWindow` and the rest keep the names they had. The reason is the compiler: the
generated module wants most of a small machine's memory, and while it lived in the same
crate as the app, every change to the app recompiled both together and the build was killed
before it finished. Split, the module compiles once and a change to the app recompiles the
app: about 5 seconds and 0.58 GB here, against a build that did not finish at all.

## What it does

Sign in to a server (the session cookie is kept in `~/.config/kfiles/session.json`), then:

- **Files**: browse, breadcrumb, search, sort, list or grid, multi-select, new folder,
  rename, move, trash, download, share, details.
- **Uploads**: pick files from an in-app browser, sent in 4 MiB chunks with a sha256 per
  chunk and a whole-file sha256 the server verifies, with progress per file.
- **Shares**: create, copy, revoke; expiry and password.
- **Webhooks**: inbound tokens (create, pause, delete, hit log) and outbound endpoints
  (create, test, delete, delivery log).
- **Connect phone**: a one-time pairing code with its countdown, the server fingerprint,
  and the paired devices with revoke.
- **Trash**: restore, delete forever, empty, and the retention the server enforces.
- **Settings**: design, theme, neutral scale, accent, density, motion, storage and type
  totals, export-all, backup-all, sign out.

## The design is data

`GET /api/design.json` is the single source of the look, the same payload the web client
writes into CSS custom properties. `src/theme.rs` writes it into the Slint `Theme` global:
colours for the active theme, the three font stacks, the type scale, radii, motion and row
density. Nothing in the UI matches on a design id, so a third design is a json entry and no
Slint change.

The four families the Android app bundles are bundled here too, and for the same reason:
chrome that depends on a font download is a failure mode, not a feature. A stack naming a
family we do not ship falls back by the same rule `android/.../DesignSource.kt` documents.

Icons are not hand-drawn. `scripts/gen-desktop-icons.py` reads the icon path data out of
`web/src/ui.ts` and writes one SVG per icon into `assets/icons/`, so the two clients cannot
drift; run it with `--check` to fail on a stale icon.

## Install

Four packages, one binary. None of them needs Rust on the machine that runs it.

```sh
# Debian and Ubuntu
sudo apt install ./KFiles-<version>-amd64.deb

# Fedora, RHEL
sudo dnf install ./KFiles-<version>-x86_64.rpm

# AppImage, no install at all
chmod +x KFiles-<version>-x86_64.AppImage
./KFiles-<version>-x86_64.AppImage

# Flatpak
flatpak install --user ./KFiles-<version>-x86_64.flatpak
flatpak run io.github.kfiles.KFiles
```

Each release carries `SHA256SUMS` beside the packages. Check one before installing it:

```sh
sha256sum -c SHA256SUMS --ignore-missing
```

### Pointing it at a server

The first run asks for a server address and a password, and the session cookie is kept in
`~/.config/kfiles/session.json`. To skip the question, or to keep two servers apart:

```sh
kfiles-desktop --server https://files.example.com
```

The address is the one the web client is served from, with no trailing slash. Nothing else
is configured by hand: the design, the theme and the density are stored on the server with
the rest of the settings, so the same account looks the same in every client.

## Build and run

```sh
# Linux: the one system dependency is fontconfig's development files, which Slint's
# text stack links against. xkbcommon and X11/Wayland come with any desktop.
sudo apt install libfontconfig1-dev          # Debian/Ubuntu
sudo dnf install fontconfig-devel            # Fedora

cd desktop
cargo run                                    # asks for a server on first run
cargo run -- --server http://127.0.0.1:8787
```

On a machine without fontconfig's headers, Slint's `fontique` dependency will not link.
Setting `RUST_FONTCONFIG_DLOPEN=1` makes it dlopen fontconfig at runtime instead, which
builds on a box that has the shared library but not the `-dev` package.

**Windows** builds from the same source with the MSVC toolchain, and there is no console
window behind the app. CI builds and tests it on `windows-latest`: run 49131848011, both
jobs green (Linux: format, clippy, tests; Windows: build and tests). Everything measured
screen by screen below was measured on Linux.

## Checking it without a person in front of it

```sh
cargo test                                   # byte/date shapes, token parsing, font fallbacks
cargo run -- --screenshot /tmp/shots         # renders every screen and the sheets to PNGs
cargo run -- --server URL --upload FILE --path /photos
                                             # one file through the same chunked upload path
```

`--screenshot` walks the six destinations, waits for each to load against a real server,
and writes what the window actually drew. That is how the client is reviewed on a machine
with no display: the PNGs are the evidence, not a description of them.

## What is verified, and what is not

Verified on Linux, against a real server started from this repo:

- sign-in by cookie, `/api/auth/me`, `/api/files`, `/api/design.json`, `/api/settings`,
  shares, webhook tokens and endpoints, `/api/pair/qr`, `/api/trash`, `/api/settings/stats`;
- the chunked upload path end to end: an 11 MB file as three chunks, with the stored
  sha256 equal to the file's own;
- every screen and two sheets rendered through `--screenshot`;
- `cargo test`: the formatting helpers match `web/src/ui.ts`, CSS lengths and hex colours
  parse, and font stacks fall back by the documented rule.

Not verified, and not to be described as working until it is:

- **the Shares row's icon buttons sit 9 px above the centre line** of their row. That row
  is the only one left: its two-line cell is 56 px, and the buttons draw at y 137-147 in a
  row at 124-179. Trash's buttons are centred (129-162 in a row at 124-167) and Webhooks'
  are within 2 px (122-160 in a row at 121-165), both of which use the same `RowAction`;
  only `IconButton` in the taller cell misses. Seven fixes were tried and
  measured, none moved a pixel: a nested action layout with `height: 100%` and
  `vertical-stretch`, the buttons as direct children of the row layout, an explicit row
  height on the layout, `Btn`'s inner layout at button height, `IconButton` and
  `RowAction` rebuilt as Rectangles placed by `y: (parent.height - 34px) / 2`, and an
  explicit `cell-height` property. A child of a row layout is placed on the row's top
  edge at its own preferred height, and only `Text` stretches to the row. A known defect,
  not a tested one;
- clicking through the picker and the upload button in a running window (no pointer on
  this machine; the transfer underneath is the code proved above);
- scrolling the settings page;
- drag and drop onto the window;
- previews (image and text) and the row detail sheet;
- the app against a server behind TLS with a self-signed certificate.

## Licence

MIT, the same as the rest of the repo.
