# Screens

Real captures of the running web client, not mockups: `scripts/capture-screens.mjs`
signs in to a local server with the owner password, drives the client with headless
Chrome, and `scripts/imagery.sh` frames what it gets. Nothing here is drawn by hand
and nothing here shows a feature the client does not have.

Every number in them is that instance's own: the storage line reads `10 files ·
474 KB` and `74 KB saved by dedup` because the same bytes were uploaded twice, so
the dedup figure is a measurement rather than a rounded-up claim.

| File | What it shows |
| --- | --- |
| `readme-hero.png` | the README hero: Files on the desktop beside the phone layout |
| `files-ink.png` | Files in Ink, the default design |
| `files-ink-dark.png` | Files in Ink, dark |
| `files-trove.png` | Files in Trove, the second design, from the same token layer |
| `files-mobile-ink.png` | the phone layout, Ink |
| `files-mobile-trove.png` | the phone layout, Trove |
| `shares.png` | share links: expiry, downloads, revoke, open, copy |
| `settings.png` | design, theme, neutral scale, accent, density, motion, storage, the danger zone |
| `trash.png` | trashed items with their age, restore and delete-forever |

## Regenerating them

The captures need a running server with a few files in it, and Chrome:

```sh
bun run dev                                  # in another shell
npm i --no-save puppeteer-core               # not a project dependency
node scripts/capture-screens.mjs             # -> screens-raw/*.png
sh scripts/imagery.sh                        # -> docs/screens/*.png
```

`screens-raw/` is scratch and is not committed. The capture script takes `KF_BASE`,
`CHROME`, `OUT` and `KF_SESSION` from the environment if the defaults do not fit;
`imagery.sh` takes `SCREENS` for a different capture directory.

The Android app is not in this set. The only app captures in the repository are the
alpha.15 emulator shots under `docs/design-audit-alpha15/`, and a release page should
not show an app screen that may be out of date.
