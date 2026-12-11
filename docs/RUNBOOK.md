# Runbook

Day-two operations: upgrading, cutting an Android build, and what to check when
something looks wrong.

## Upgrading a running server

The data directory is the only state. Everything else can be replaced.

```sh
# docker compose
docker compose pull          # or: git pull && docker compose build
docker compose up -d
docker compose logs -f kfiles

# bare process
git pull && bun install && bun run build
sudo systemctl restart kfiles
```

The index is SQLite and migrates forward on boot. Back up before a big jump
anyway:

```sh
curl -OJ -H "Authorization: Bearer $TOKEN" https://files.example.com/api/backup/all
```

### Stale files in a browser after an upgrade

Should not happen. The client bundle is content-hashed (`/assets/app-<hash>.js`),
the stylesheet is inlined into `index.html`, and `index.html` is served
`no-cache`. If you put a CDN in front of KFiles, do not cache `/` or
`/index.html` beyond the deploy.

## Cutting an Android build

Tags are the trigger:

```sh
git tag -a v0.1.0-alpha.2 -m "KFiles 0.1.0-alpha.2"
git push origin v0.1.0-alpha.2
```

`.github/workflows/release.yml` builds `assembleDebug` on that commit and attaches
`app-debug.apk` to a **prerelease**, because the APK is signed with the Android
debug key: sideload only, not for the Play Store. Update
`android/RELEASE-NOTES-0.1.0-alpha.1.md` or add a new notes file and point the
workflow at it, so the release body describes that build.

A release can also run by hand: Actions -> release -> Run workflow, and type the
tag name.

## Checking a deploy

```sh
curl -s https://files.example.com/api/health      # {"ok":true,...}
curl -sI https://files.example.com/               # cache-control: no-cache
```

Budgets and audits, from the repo root:

```sh
bun run build             # prints gzipped JS and CSS against the 120 KB budget
./scripts/lighthouse.sh   # performance, accessibility, best practices, SEO
```

Last measured on the login page, Lighthouse 12, mobile emulation: performance 95,
accessibility 100, best practices 100, SEO 100, FCP 2.0 s, LCP 2.5 s, TBT 0 ms,
CLS 0. Re-measure after touching the client.

## When a screen is blank

The router catches a failed view and shows "This screen could not load" with the
error and a retry, so a blank content area means the shell itself did not boot.
Check the browser console and `/api/health`, then:

```sh
docker compose logs --tail=200 kfiles
```

Usual causes: the data volume is not writable by uid 1000 (see
[SELF-HOST.md](SELF-HOST.md)), or the web client was never built (`bun run build`),
in which case `/` answers with a plain-text note saying so.

## Rotating secrets

- **Owner password**: `KFILES_PASSWORD` only matters on first start; change it in
  Settings. Changing it does not revoke paired devices, so revoke them on Connect
  phone if you think they are compromised.
- **Webhook signing secrets**: shown once per endpoint. Delete and recreate the
  endpoint to rotate.
- **API tokens**: listed in Settings; revoke and create a new one.

## What the logs contain

Startup (ports, uid, data dir), FTP binds, webhook delivery failures with the
endpoint id, and job loop errors. File contents, tokens and passwords are never
logged.
