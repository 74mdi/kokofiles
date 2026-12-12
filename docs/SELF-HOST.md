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

## Without Docker

```sh
bun install
bun run build
KFILES_SERVER_HOST=0.0.0.0 KFILES_SERVER_DATA_DIR=/srv/kfiles bun run server/src/index.ts
```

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
