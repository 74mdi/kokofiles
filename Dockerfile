# syntax=docker/dockerfile:1
# KFiles: build the web client, then ship the server with only what it needs at runtime.

FROM oven/bun:1.4.5 AS build
WORKDIR /app
COPY package.json bun.lock ./
RUN bun install --frozen-lockfile
COPY tsconfig.json kfiles.config.toml ./
COPY server ./server
COPY web ./web
COPY scripts ./scripts
COPY docs ./docs
RUN bun run build

FROM oven/bun:1.4.5-slim AS runtime
ENV NODE_ENV=production \
    KFILES_SERVER_HOST=0.0.0.0 \
    KFILES_SERVER_PORT=8787 \
    KFILES_SERVER_DATA_DIR=/data \
    KFILES_CONFIG=/config/kfiles.config.toml \
    KFILES_STORAGE_FFMPEG=ffmpeg
WORKDIR /app
COPY package.json bun.lock ./
RUN bun install --production --frozen-lockfile && rm -rf /root/.bun/install/cache
COPY --from=build /app/server ./server
COPY --from=build /app/web/dist ./web/dist
COPY --from=build /app/kfiles.config.toml ./kfiles.config.toml

# The image runs unprivileged (uid 1000 in the official Bun image) and only /data is writable.
RUN mkdir -p /data /config && chown -R bun:bun /data /config
USER bun
VOLUME ["/data"]

EXPOSE 8787
EXPOSE 2121
EXPOSE 50000-50100

HEALTHCHECK --interval=30s --timeout=5s --start-period=10s --retries=3 \
  CMD bun -e "fetch('http://127.0.0.1:8787/api/health').then((r) => process.exit(r.ok ? 0 : 1)).catch(() => process.exit(1))"

STOPSIGNAL SIGTERM
# --smol matches `bun run start` and the memory the bench measures: without it the
# container runs a different mode than the budget in docs/RUNBOOK.md describes.
CMD ["bun", "--smol", "run", "server/src/index.ts"]
