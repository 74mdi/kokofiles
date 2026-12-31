# KFiles API

Base URL: your server, e.g. `https://files.example.com`. All responses are JSON unless stated. Errors look like `{ "error": "code", "message": "what happened" }`.

Auth: a session cookie from `POST /api/auth/login` (web), or `Authorization: Bearer kf_...` (API tokens and paired devices).

## Auth

| Method | Path | Notes |
| --- | --- | --- |
| POST | `/api/auth/login` | `{ username, password }`. Sets the `kf_session` cookie. 8 failures per IP per 10 minutes, then 429. |
| POST | `/api/auth/logout` | Clears the session. |
| GET | `/api/auth/me` | Current user, settings and storage totals. |
| GET | `/api/auth/state` | `{ signed_in }`. Public, and cheap: a client asks this before it paints to decide between the login screen and the app. |
| GET | `/api/tokens` | API tokens (never the values). |
| POST | `/api/tokens` | `{ name }` → `{ id, token }`. The token is shown once. |
| DELETE | `/api/tokens/:id` | Revoke. |

## Files and folders

| Method | Path | Notes |
| --- | --- | --- |
| GET | `/api/files?path=/&q=&sort=name\|size\|date\|type&dir=asc\|desc&limit=&offset=` | Listing with breadcrumbs, folders and files. `q` searches names across the tree. |
| GET | `/api/files/:id` | Download. Supports `Range` and `ETag`; 206, 304, 416 as usual. `?inline=1` for previews. 410 if the stored bytes are gone. |
| PATCH | `/api/files/:id` | `{ name?, path?, tags? }` rename or move. |
| DELETE | `/api/files/:id` | Move to trash. |
| POST | `/api/files/batch` | `{ ids, op: "copy"\|"move"\|"delete", path? }` → `{ ok, op, count, skipped }`. `count` is how many ids the server acted on; `skipped` names the ids it could not find, such as a file deleted from another session since the listing. |
| GET | `/api/files/:id/thumb` | JPEG thumbnail, generated lazily with ffmpeg. 415 when there is none. |
| POST | `/api/folders` | `{ path, name }` create. |
| PATCH | `/api/folders/:id` | `{ name?, path? }` rename or move a folder tree. |
| DELETE | `/api/folders/:id` | Trash a folder and everything under it. |
| GET | `/api/folders/:id/zip` | Streaming zip of the folder tree. |
| GET | `/api/trash` | Trashed files and folders with their age. |
| POST | `/api/trash/:id/restore` | Restore a file or folder. |
| DELETE | `/api/trash/:id` | Delete forever. |
| POST | `/api/trash/empty` | Empty the trash. |

## Uploads

Resumable, integrity-checked, chunked. The client hashes the file, splits it into chunks, and can resume after a reload or a server restart.

| Method | Path | Notes |
| --- | --- | --- |
| POST | `/api/upload/init` | `{ path, name, size, sha256, chunk_size? }` → `{ id, chunk_size, chunk_count }`. `sha256` is 64 lowercase hex. `size` may be 0: the file has one chunk and that chunk is empty. |
| PUT | `/api/upload/:id/:n` | Raw chunk body, `X-Chunk-Sha256` header. 400 `chunk_hash` if it does not match, 400 `chunk_size` if the length is wrong. |
| GET | `/api/upload/:id/state` | `{ received: [..], missing: [..] }` for resuming. |
| POST | `/api/upload/:id/finish` | Assembles, verifies the full sha256, commits. 409 `incomplete` with `missing` until every chunk is there; 400 `hash_mismatch` clears the chunks; 409 `in_progress` if another finish is running for this upload (a retry, not an error: the second call is answered once the first commits). Returns `{ file, deduped, saved_bytes }`, or `{ ok, deduped, file_id, already }` when the upload was already committed. |
| POST | `/api/files/raw?path=&name=` | Single-shot upload: raw body, or `multipart/form-data`. `X-Filename` works instead of `?name=`. An empty body is a file of zero bytes, not a bad request. |

## Shares

| Method | Path | Notes |
| --- | --- | --- |
| POST | `/api/shares` | `{ file_id, expires_hours?, password? }` → `{ share }`. |
| GET | `/api/shares` | All links with downloads and expiry. |
| DELETE | `/api/shares/:id` | Revoke. |
| GET | `/api/share/:slug` | Public: file metadata. 401 `password_required`, 403 `wrong_password`, 410 `expired`. |
| GET | `/api/share/:slug/download?password=` | Public: the file. |

## Webhooks

| Method | Path | Notes |
| --- | --- | --- |
| GET | `/api/webhooks/tokens` | Inbound tokens. |
| POST | `/api/webhooks/tokens` | `{ name, path, max_bytes?, expires_hours? }` → `{ token, secret }`, shown once. |
| PATCH | `/api/webhooks/tokens/:id` | `{ enabled?, max_bytes?, expires_hours?, name? }`. |
| DELETE | `/api/webhooks/tokens/:id` | Delete. |
| GET | `/api/webhooks/tokens/:id/log` | Every hit: time, IP, bytes, filename, result, dedup. Also served as `GET /api/webhooks/:id/log`. |
| POST | `/hook/:token` | The bot endpoint. See [WEBHOOKS.md](WEBHOOKS.md). |
| GET | `/api/webhooks/endpoints` | Outbound endpoints. |
| POST | `/api/webhooks/endpoints` | `{ name, url, events }` → `{ endpoint, secret }`. Private addresses are refused unless the config allows them. |
| PATCH | `/api/webhooks/endpoints/:id` | `{ enabled?, url?, events?, name? }`. |
| DELETE | `/api/webhooks/endpoints/:id` | Delete. |
| GET | `/api/webhooks/endpoints/:id/log` | Deliveries with state, attempts and last status. |
| POST | `/api/webhooks/endpoints/:id/test` | Send a signed `ping` now. |

## Pairing and devices

| Method | Path | Notes |
| --- | --- | --- |
| POST | `/api/pair/qr` | `{ code, payload, svg, expires_at, fingerprint, url }`. The code is single-use and lasts five minutes. |
| POST | `/api/pair/claim` | `{ code, name, platform, pubkey? }` → `{ device_id, token, server }`. No session needed; the code is the credential. |
| GET | `/api/devices` | Paired devices and the server fingerprint. |
| PATCH | `/api/devices/:id` | `{ seen: true }` heartbeat, or `{ name }`. |
| DELETE | `/api/devices/:id` | Revoke the device and its token. |

The `fingerprint` is the server's identity: a digest of the server's public key, in the same
form for every client. The phone shows it under the pairing code and the desktop client puts
it on screen so a person can check the two match before they trust the pairing. It changes
only if the server's key does, so a changed fingerprint on a familiar server is worth
stopping for. `serverFingerprint` in `server/src/http/pair.ts` is where it is derived.

## Settings, export, backup

| Method | Path | Notes |
| --- | --- | --- |
| GET | `/api/settings` | Settings plus storage totals. |
| PATCH | `/api/settings` | `{ design, theme, scale, accent, density, reduced_motion, auto_clean_days }`. `auto_clean_days` (1-365) is how long a trashed item stays before the cleaner removes it for good. It is the value the cleaner uses and the value `/api/trash` reports as `retention_days`; when it has never been set, both fall back to the server's `storage.trash_retention_days` config. A setting that has been set wins over the config. |
| GET | `/api/design.json` | Both design token sets. No session needed: the sign-in screen uses it. |
| GET | `/api/settings/stats` | Storage by folder and by type. |
| GET | `/api/settings/export-all` | Zip of the metadata index: `index.json` plus CSV per table. |
| GET | `/api/backup/all/estimate` | `{ bytes, files }` before a backup. |
| GET | `/api/backup/all` | Streaming zip of every stored file. `X-Kfiles-Files` and `X-Kfiles-Missing` headers. |
| POST | `/api/settings/wipe` | `{ confirm: "wipe", files? }` clears the index (and optionally the store). |
| GET | `/api/activity` | Recent events. |
| GET | `/api/health` | Public. `{ ok, product, version, uptime_s, rss_bytes }`. |

## Status codes worth handling

| Code | Meaning |
| --- | --- |
| 401 | Not signed in, or a revoked token. |
| 403 | Out of scope (webhook token, share password), or a cross-origin write. |
| 409 | A name is taken, or an upload is incomplete. |
| 410 | The link expired, or the stored bytes are gone. |
| 413 | Over a size cap. |
| 416 | A bad `Range`. |
| 429 | Too many login attempts. |
| 507 | The disk is full; nothing was written for that request. |
