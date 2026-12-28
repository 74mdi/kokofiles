# Self-hosting KFiles

One process, one data directory. KFiles stores everything under `/data` and reads one config file.

## Docker (recommended)

```sh
git clone https://github.com/74mdi/kokofiles.git
cd kokofiles
cp kfiles.config.toml kfiles.config.toml.bak   # optional: keep the example
mkdir -p data
docker compose up -d --build
docker compose logs -f kfiles
```

On the first start the server creates the owner account and writes the password to `data/INITIAL_PASSWORD`:

```sh
cat data/INITIAL_PASSWORD
```

Open `http://localhost:8787`, sign in as `owner` with that password, and change it from Settings.

To choose the password yourself, either set it before the first start:

```sh
KFILES_PASSWORD='something long' docker compose up -d
```

or set `[auth] password` in `kfiles.config.toml` before the first run. Once the owner exists, that value is ignored.

### What the container looks like

- Runs as the unprivileged `bun` user (uid 1000). Nothing outside `/data` is writable.
- `/data` is a volume. Remove and recreate the container and nothing is lost.
- `/config/kfiles.config.toml` is mounted read-only. Edit it on the host, then `docker compose restart kfiles`.
- Environment variables override the file: `KFILES_<SECTION>_<KEY>`, for example `KFILES_SERVER_PORT`, `KFILES_FTP_ENABLED`, `KFILES_WEBHOOKS_ALLOW_PRIVATE_TARGETS`.
- `STOPSIGNAL SIGTERM` with a 30 s grace period: the server stops accepting connections, finishes in-flight requests, stops the FTP listener and the job loop, closes the index, then exits. An upload that was mid-flight resumes from its chunks on the next start.
- Healthcheck: `GET /api/health` every 30 s.

### Ports

| Port | What |
| --- | --- |
| 8787 | HTTP (web client and API) |
| 2121 | FTP control |
| 30000-30100 | FTP passive data |

If you change `pasv_min` / `pasv_max` in the config, change the compose port range to match.

The default range sits below the ephemeral port range on Linux and Windows, so a
busy machine rarely collides with it. The window is a preference rather than a hard limit. If every port in it is already
taken, by another FTP server or a second KFiles on the same machine, a transfer moves
to the next window of the same size instead of failing, and the log says so:
`passive FTP window 30000-30100 was busy; using port 30101`. Only if eight consecutive
windows are full does the transfer refuse, and the error names `pasv_min` and
`pasv_max` as the thing to change.

Passive FTP has to advertise an address the client can reach, so set your host's LAN address:

```sh
KFILES_PASV_HOST=192.168.1.20 docker compose up -d
```

## The published image

Each release publishes the image to GitHub's own registry, so there is nothing to build:

```sh
docker pull ghcr.io/74mdi/kokofiles:0.1.0-alpha.14
```

Every tag gets the version it was cut from, without the `v`. `latest` is published only
for a version that is not a prerelease, so it means the newest real release and never an
alpha; while every release is an alpha, no `latest` exists and the version tag is the one
to pin.

A newly published package starts **private** even on a public repository, so the first
pull by someone who is not signed in to ghcr.io gets `denied`. The owner fixes that once,
in the package's settings on GitHub (Packages, the package, Package settings, Change
visibility, Public). Until then, pulling needs a token:
`echo $GITHUB_TOKEN | docker login ghcr.io -u <username> --password-stdin`.

Run it the way compose runs it:

```sh
mkdir -p data
docker run -d --name kfiles --restart unless-stopped \
  -p 8787:8787 -p 2121:2121 -p 30000-30100:30000-30100 \
  -e KFILES_FTP_PASV_HOST=192.168.1.20 \
  -v kfiles-data:/data \
  -v "$PWD/kfiles.config.toml:/config/kfiles.config.toml:ro" \
  ghcr.io/74mdi/kokofiles:0.1.0-alpha.14
```

Or keep this directory's compose file and point it at the published image instead of
building from source:

```sh
KOKOFILES_IMAGE=ghcr.io/74mdi/kokofiles:0.1.0-alpha.14 docker compose up -d --no-build
```

The image is the same one `docker compose up --build` produces: it runs as uid 1000 and
writes only to `/data`. If you use a host directory instead of the named volume,
`sudo chown -R 1000:1000 data` first.

## Without Docker

```sh
bun install
bun run build
KFILES_SERVER_HOST=0.0.0.0 KFILES_SERVER_DATA_DIR=/srv/kfiles bun run start
```

`bun run start` runs the server with Bun's `--smol` flag, which keeps idle memory down; the
container uses the same flag. Starting `server/src/index.ts` directly works too, it just
holds more memory.

Keep the checkout read-only if you like; only the data directory needs to be writable.

## Behind a reverse proxy

KFiles expects to sit behind TLS termination. Caddy:

```
files.example.com {
    reverse_proxy 127.0.0.1:8787
    request_body {
        max_size 0
    }
}
```

nginx:

```
server {
    listen 443 ssl http2;
    server_name files.example.com;
    client_max_body_size 0;

    location / {
        proxy_pass http://127.0.0.1:8787;
        proxy_http_version 1.1;
        proxy_request_buffering off;
        proxy_read_timeout 3600s;
        proxy_set_header Host $host;
        proxy_set_header X-Forwarded-For $proxy_add_x_forwarded_for;
        proxy_set_header X-Forwarded-Proto $scheme;
    }
}
```

`client_max_body_size 0` and `proxy_request_buffering off` matter: without them a large upload is buffered twice and fails at the proxy's limit rather than streaming to KFiles.

Set the public URL so QR pairing codes carry the right address:

```toml
[server]
public_url = "https://files.example.com"
```

## If a correct password stops working

Sign-in allows **8 failed attempts per IP address per 10 minutes**. The ninth is refused
with `429 Too many attempts. Wait ten minutes.`, and that refusal applies to the right
password as well until the window passes. Nothing is wrong with the account and no data
is lost; the door is simply shut for a few minutes.

This matters most behind a reverse proxy, and on a shared address:

- **KFiles reads the client address from `X-Forwarded-For` (first value) or `X-Real-IP`,
  and falls back to `127.0.0.1` when neither is present.** The nginx example earlier in
  this file sets `X-Forwarded-For`, and that line is not optional: without it every
  request looks like it came from the proxy, so one person mistyping their password
  eight times locks out everybody for ten minutes.
- **On a shared address** (an office, a household, a VPN), eight wrong guesses between
  you all trip the same limit.
- **There is no setting for this.** The count and the window are fixed in the server
  (`server/src/http/auth.ts`), so raising the limit or exempting an address is a code
  change, not a configuration one. Say so rather than leaving someone hunting for a key
  that does not exist.
- **The counter lives in memory.** Restarting the server clears it, so a restart is the
  practical way out if you are locked out and cannot wait.

Measured, not assumed: eight wrong passwords from `1.1.1.1` give eight `401`s, the ninth
attempt from `1.1.1.1` gives `429` even with the correct password, and the same correct
password from `2.2.2.2` gives `200` in the same second. That is the whole reason the
proxy has to pass the header through.

## Every setting

`kfiles.config.toml` holds these. Any of them can also be set in the environment as
`KFILES_<SECTION>_<KEY>`, which wins over the file: `KFILES_SERVER_PORT=9000`,
`KFILES_WEBHOOKS_ALLOW_PRIVATE_TARGETS=true`. Empty means "unset" and the default
applies.

### `[server]`

| Key | Default | What it does |
| --- | --- | --- |
| `port` | `8787` | The port the server listens on. |
| `host` | `127.0.0.1` | Bind address. `127.0.0.1` means only a proxy on the same machine can reach it, which is what the nginx example above assumes. |
| `data_dir` | `./data` | Where the database, blobs, thumbnails and upload parts live. This is the directory you back up and the one to put on a real volume. |
| `public_url` | `""` | The address clients should use, e.g. `https://files.example.com`. QR pairing codes carry it; leave it empty and pairing codes carry whatever address the phone reached you on. |
| `tls` | `false` | Terminate TLS in KFiles instead of at a proxy. Only for setups with no proxy in front. |
| `tls_cert` / `tls_key` | `""` | Certificate and key paths, used only when `tls = true`. |

### `[auth]`

| Key | Default | What it does |
| --- | --- | --- |
| `password` | `""` | The owner password. Empty means one is generated on first run and written to `data/INITIAL_PASSWORD`, mode 0600. Change it from Settings after the first sign-in. |
| `session_days` | `30` | How long a browser session or a paired device stays signed in before it has to sign in again. |

### `[storage]`

| Key | Default | What it does |
| --- | --- | --- |
| `chunk_size` | `4194304` (4 MiB) | Resumable upload chunk size. A client may ask for its own between 256 KiB and 64 MiB; this is what it gets if it does not ask. |
| `trash_retention_days` | `30` | How long a deleted file stays in the trash before it is purged. `0` turns automatic purging off: the trash then keeps everything until you empty it by hand. |
| `thumbnails` | `true` | Generate image and video thumbnails. |
| `ffmpeg` | `ffmpeg` | The ffmpeg binary to use for image and video thumbnails. A path if it is not on `PATH`. Without it the server still runs: images and videos show a type icon instead of a preview, and the server says `thumbnails off: ffmpeg not found` on its first line of output. |

### `[ftp]`

| Key | Default | What it does |
| --- | --- | --- |
| `enabled` | `true` | Serve FTP. Set `false` if you do not want the port open. |
| `host` / `port` | `0.0.0.0` / `2121` | Where the FTP listener binds. |
| `pasv_min` / `pasv_max` | `30000` / `30100` | The passive data port range. These are the ports to open in a firewall. |
| `pasv_host` | `127.0.0.1` | The address handed to the client for passive transfers. Must be an address the client can reach, or FTP connects and then hangs on every transfer. |
| `user` | `kfiles` | FTP username. |
| `password` | `""` | FTP password. Empty means FTP sign-in uses the owner account's password, the same one you sign in with in the browser. |

### `[webhooks]`

| Key | Default | What it does |
| --- | --- | --- |
| `max_body_bytes` | `5368709120` (5 GiB) | The largest body the inbound `/hook/<token>` intake accepts, whatever a token's own cap says. |
| `retry_attempts` | `5` | Delivery attempts for an outbound event before it is dead-lettered. Transient failures only: connection errors, timeouts, 5xx and 429. |
| `timeout_ms` | `15000` | Per-attempt delivery timeout. Answer 2xx fast and do the work after. |
| `allow_private_targets` | `false` | Allow outbound webhook URLs that resolve to private or link-local addresses. Off by default because it lets a token-holder make the server reach inside your network. Turn it on for a local bot, and nothing else. |

### `[backup]`

| Key | Default | What it does |
| --- | --- | --- |
| `enabled` | `false` | Run scheduled backups. |
| `schedule` | `daily` | `daily` or `weekly`. |
| `folders` | `[]` | Which folders to include. Empty means every folder. |
| `destination` | `""` | Where the archives are written. Put it on a different volume from `data_dir`. |

### `[limits]`

| Key | Default | What it does |
| --- | --- | --- |
| `max_upload_bytes` | `0` | The largest single upload the server accepts, across every route. `0` means no limit of its own; the proxy's limit and the disk's space are then the real ones. |

## Backups

Two different things, both in Settings:

- **Export all** - a small zip of the metadata index: every file record as JSON and CSV, plus shares, webhook tokens, endpoints and devices.
- **Backup all files** - one streaming zip of every stored file. The archive is never held in memory.

Scheduled backups write to a directory you choose:

```toml
[backup]
enabled = true
schedule = "daily"        # or "weekly"
folders = ["/documents"]  # empty means everything
destination = "/data/backups"
```

If the destination is inside `/data`, remember that a copy on the same disk is not a backup. Point it at a mounted second volume.

Restoring is copying files back: the store is content-addressed (`data/files/<aa>/<bb>/<sha256>`) and the folder tree is hard links (`data/tree/<user>/...`), so a plain `cp -a data/` restores everything. Restore the whole `data` directory, including `kfiles.db`, or use the zip and re-upload.

## Upgrading

```sh
git pull
docker compose up -d --build
```

The index is migrated on start. Take a backup first if the release notes say the schema changed.

## Running as a service without Docker

```ini
# /etc/systemd/system/kfiles.service
[Unit]
Description=KFiles
After=network.target

[Service]
Type=simple
User=kfiles
WorkingDirectory=/opt/kokofiles
Environment=KFILES_SERVER_HOST=0.0.0.0
Environment=KFILES_SERVER_DATA_DIR=/var/lib/kfiles
ExecStart=/usr/local/bin/bun run server/src/index.ts
Restart=on-failure
KillSignal=SIGTERM
TimeoutStopSec=30

[Install]
WantedBy=multi-user.target
```

## Troubleshooting

- **`no_space` (507)** - the data volume is full. Nothing was written for that request; free space and retry.
- **`read_only`** - the data directory is not writable by the container user. Check the volume's ownership: it must be writable by uid 1000.
- **Uploads fail at a proxy** - raise the proxy body limit and turn off request buffering (see above).
- **FTP connects but `LIST` hangs** - passive ports are not published, or `pasv_host` is an address the client cannot route to.
- **QR code pairs to the wrong host** - set `public_url`.

## External programs

The server shells out in two places: `ffmpeg` for thumbnails (`server/src/thumbs.ts`) and the
same binary's presence check at startup (`server/src/index.ts`). Both treat a missing binary
as a state the server reports, never as a throw that reaches the startup path - `Bun.spawn`
and `Bun.spawnSync` throw on a missing executable rather than returning a non-zero code, and
the startup check took the whole server down on the first machine that tried it without
ffmpeg installed. If a third program is added, wrap the spawn the same way and say on startup
what is off, because the person running this server should learn it from a line of output
rather than from a picture that never arrives.
