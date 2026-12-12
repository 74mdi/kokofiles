#!/usr/bin/env bash
# Audit the real server with Lighthouse: build the client, start the server on a
# throwaway data dir, audit the login page with mobile emulation, print the scores.
#
#   ./scripts/lighthouse.sh            # audits http://localhost:8787/
#   PORT=9000 ./scripts/lighthouse.sh
#
# Needs Chrome and network access for `npx lighthouse`. Nothing is written to
# your real data dir; the temp one is deleted afterwards.
set -euo pipefail
cd "$(dirname "$0")/.."

PORT="${PORT:-8787}"
DATA="$(mktemp -d)"
OUT="$(mktemp -d)/lighthouse.json"
SRV=""

cleanup() { [ -n "$SRV" ] && kill "$SRV" 2>/dev/null || true; rm -rf "$DATA"; }
trap cleanup EXIT

bun run build
KFILES_SERVER_DATA_DIR="$DATA" KFILES_PASSWORD=lighthouse KFILES_SERVER_PORT="$PORT" bun run server/src/index.ts >/tmp/kfiles-lighthouse.log 2>&1 &
SRV=$!

for _ in $(seq 1 30); do
  curl -sf -o /dev/null "http://localhost:$PORT/api/health" && break
  sleep 1
done
curl -sf -o /dev/null "http://localhost:$PORT/api/health" || { echo "server did not come up; see /tmp/kfiles-lighthouse.log" >&2; exit 1; }

npx --yes lighthouse "http://localhost:$PORT/" --quiet \
  --output=json --output-path="$OUT" \
  --only-categories=performance,accessibility,best-practices,seo \
  --chrome-flags="--headless=new --no-sandbox --disable-dev-shm-usage"

node -e '
const d = require(process.argv[1]);
for (const [k, v] of Object.entries(d.categories)) console.log(k.padEnd(16), Math.round((v.score ?? 0) * 100));
for (const k of ["first-contentful-paint","largest-contentful-paint","total-blocking-time","cumulative-layout-shift","total-byte-weight"]) console.log(k.padEnd(26), d.audits[k].displayValue);
' "$OUT"
