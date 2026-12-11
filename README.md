# KFiles (KokoFiles)

Self-hosted personal cloud: one Bun process that stores files, serves a monochrome web client, speaks FTP, and takes uploads from bots through signed webhooks. A native Android app (Kotlin + Jetpack Compose) pairs with the server by QR.

- **Server**: Bun + TypeScript, no web framework, SQLite index, content-addressed storage with dedup.
- **Web**: hand-rolled TypeScript + Tailwind + daisyUI + GSAP, served by the same process, under 120 KB gzipped.
- **Android**: `com.kokofiles.app`, Compose only, no WebView, no analytics.
- **Two designs**: Ink (default) and Trove, switched live behind one token layer.
- **Android builds**: tagged releases attach a sideloadable debug APK.

## Quick start

```sh
bun install
bun run build        # builds the web client into web/dist
bun run dev          # starts the server on http://127.0.0.1:8787
```

The first start creates the owner account and writes the initial password to `data/INITIAL_PASSWORD` (or set `KFILES_PASSWORD`). Sign in at `/login`.

```sh
bun test             # API integration tests
bun run bench        # performance budgets: idle RSS, 1 GB transfer, resume, dedup
```

## Layout

```
server/    Bun + TypeScript server (src/index.ts entry point)
web/       web client sources; built output is embedded by the server
android/   Gradle project, Kotlin + Compose
docs/      API.md, WEBHOOKS.md, DESIGN-TOKENS.md, SELF-HOST.md
bench/     bun run bench: RSS under load, resume, dedup
```

## Status

Working today: uploads that resume and are integrity-checked, dedup, sharing,
trash, webhook tokens and signed outbound events, FTP, QR pairing, export-all and
backup-all, the Docker image, and the Android app building in CI.

Measured, not estimated: 41 server tests green, `bun run bench` for the runtime
budgets, Lighthouse 12 on the login page (performance 95, accessibility 100, best
practices 100, SEO 100).

Not yet proven: the Android app has never run on a phone or emulator here. It
compiles and packages; cold start, frame rate and memory are unmeasured. See
[android/README.md](android/README.md).

## Docs

- [docs/SELF-HOST.md](docs/SELF-HOST.md) - install, reverse proxy, TLS, FTP, backups
- [docs/API.md](docs/API.md) - every endpoint
- [docs/WEBHOOKS.md](docs/WEBHOOKS.md) - bot uploads and signed event delivery
- [docs/DESIGN-TOKENS.md](docs/DESIGN-TOKENS.md) - the token layer and `design.json`
- [docs/RUNBOOK.md](docs/RUNBOOK.md) - upgrades, cutting an Android release, what to check

## Licence

MIT. See [LICENSE](LICENSE).
