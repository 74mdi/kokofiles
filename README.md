![KFiles in the browser and on a phone: one file list, ten files, 474 KB, 74 KB saved by dedup](docs/screens/readme-hero.png)

*Real captures of the running client. The dedup figure is measured, not rounded up. All screens: [docs/screens](docs/screens/).*

# KFiles (KokoFiles)

Self-hosted personal cloud: one Bun process that stores files, serves a monochrome web client, speaks FTP, and takes uploads from bots through signed webhooks. A native Android app (Kotlin + Jetpack Compose) pairs with the server by QR.

- **Server**: Bun + TypeScript, no web framework, SQLite index, content-addressed storage with dedup.
- **Web**: hand-rolled TypeScript + Tailwind + daisyUI + GSAP, served by the same process, under 120 KB gzipped.
- **Android**: `com.kokofiles.app`, Compose only, no WebView, no analytics.
- **Two designs**: Ink (default) and Trove, switched live behind one token layer.
- **Android builds**: tagged releases attach a signed release APK (`assembleRelease`, R8, the project's own key).

## Quick start

```sh
bun install
bun run dev          # builds the web client, then starts the server on http://127.0.0.1:8787
```

The first start creates the owner account and writes the initial password to `data/INITIAL_PASSWORD` (or set `KFILES_PASSWORD`). Sign in at `/login`.

```sh
bun run build        # production build: the web client lands in web/dist
bun test             # API integration tests
bun run bench        # performance budgets: idle RSS, 1 GB transfer, resume, dedup
```

## Layout

```
server/    Bun + TypeScript server (src/index.ts entry point)
web/       web client sources; built output is embedded by the server
android/   Gradle project, Kotlin + Compose
docs/      API.md, WEBHOOKS.md, DESIGN-TOKENS.md, SELF-HOST.md, RUNBOOK.md, ACCEPTANCE.md
bench/     bun run bench: RSS under load, resume, dedup
```

## Status

Working today: uploads that resume and are integrity-checked, dedup, sharing,
trash, webhook tokens and signed outbound events, FTP, QR pairing, export-all and
backup-all, the Docker image (published to `ghcr.io/74mdi/kokofiles` on every
release), and the Android app building in CI.

Measured, not estimated: 48 server tests green, `bun run bench` for the runtime
budgets, Lighthouse 12 on the login page (performance 100, accessibility 100, best
practices 100, SEO 100).

Not yet proven: the Android app has not been run on a physical phone. It runs in
CI on an API 34 emulator - launched, timed, screenshotted and covered by a Compose
smoke test per screen - so the numbers in the run summary are real, but an
emulator is not a phone. See [android/README.md](android/README.md).

**Signing.** A tagged release attaches `app-release.apk`, built with `assembleRelease`
and signed with the project's own release key. The key is not in this repository: it
lives in the repository secrets and the workflow writes it outside the checkout. An APK
signed with a different key will not upgrade over this one, so updates must keep the same
key. See [android/README.md](android/README.md#signing).

## Docs

- [docs/SELF-HOST.md](docs/SELF-HOST.md) - install, reverse proxy, TLS, FTP, backups
- [docs/API.md](docs/API.md) - every endpoint
- [docs/WEBHOOKS.md](docs/WEBHOOKS.md) - bot uploads and signed event delivery
- [docs/DESIGN-TOKENS.md](docs/DESIGN-TOKENS.md) - the token layer and `design.json`
- [docs/RUNBOOK.md](docs/RUNBOOK.md) - upgrades, cutting an Android release, what to check
- [docs/ACCEPTANCE.md](docs/ACCEPTANCE.md) - each clause of the spec's Done-means list, and what proves it

## Licence

MIT. See [LICENSE](LICENSE).
