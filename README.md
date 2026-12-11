# KFiles (KokoFiles)

Self-hosted personal cloud: one Bun process that stores files, serves a monochrome web client, speaks FTP, and takes uploads from bots through signed webhooks. A native Android app (Kotlin + Jetpack Compose) pairs with the server by QR.

- **Server**: Bun + TypeScript, no web framework, SQLite index, content-addressed storage with dedup.
- **Web**: hand-rolled TypeScript + Tailwind + daisyUI + GSAP, served by the same process, under 120 KB gzipped.
- **Android**: `com.kokofiles.app`, Compose only, no WebView, no analytics.
- **Two designs**: Ink (default) and Trove, switched live behind one token layer.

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

## Docs

- [docs/SELF-HOST.md](docs/SELF-HOST.md) - install, reverse proxy, TLS, FTP, backups
- [docs/API.md](docs/API.md) - every endpoint
- [docs/WEBHOOKS.md](docs/WEBHOOKS.md) - bot uploads and signed event delivery
- [docs/DESIGN-TOKENS.md](docs/DESIGN-TOKENS.md) - the token layer and `design.json`

## Licence

MIT. See [LICENSE](LICENSE).
