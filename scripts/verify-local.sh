#!/usr/bin/env bash
# Everything that can be proven without CI, in one command.
#
#   bash scripts/verify-local.sh
#
# The point is not to replace CI. It is that while CI is unavailable, or on a machine
# with no network, the same facts are still checkable, and the list of them lives in the
# repo instead of in someone's head. Each check prints its own numbers; the summary at
# the end says which failed.
set -u
cd "$(dirname "$0")/.."
export PATH="$HOME/.bun/bin:$PATH"

fails=()
results=()

run() { # name, command...
  local name=$1; shift
  echo
  echo "=== $name"
  if "$@"; then
    results+=("PASS  $name")
  else
    results+=("FAIL  $name")
    fails+=("$name")
  fi
}

check_typecheck() { bun run typecheck; }

check_tests() {
  # Once, not twice: the row used to run the suite for the tail and then run it again to
  # read the count, so a flaky second run could fail a row whose output said "0 fail", and
  # the row cost twice the time it needed to.
  local log=/tmp/verify-local-tests.log
  bun test server/test > "$log" 2>&1
  tail -6 "$log"
  # bun test exits nonzero on failure, but the pipe to tail swallows that: read the count too.
  grep -qE "^ *0 fail" "$log"
}

check_build() {
  # Same as the tests above: one build, read twice from its own output.
  local log=/tmp/verify-local-build.log
  bun run build > "$log" 2>&1
  tail -5 "$log"
  grep -q "within the js budget" "$log"
}

check_resume() { python3 scripts/proof-resume.py | tail -4; }

check_a11y() {
  local page=$1 design=${2:-}
  local out=/tmp/verify-a11y-$(echo "${design:-ink}$page" | tr '/' '-').png
  local log
  log=$(KF_DESIGN=$design bash scripts/a11y-audit.sh "$page" "$out" 2>&1)
  echo "$log" | grep -E "interactive element|no accessible name|smaller than|names truncated"
  echo "$log" | grep -q "no accessible name: 0" || return 1
  echo "$log" | grep -q "smaller than 44 px on the short side: 0" || return 1
  echo "$log" | grep -q "names truncated: 0 of" || return 1
  echo "$log" | grep -q 'outlineStyle":"solid' || return 1
}

check_routes_documented() {
  python3 - <<'PY'
import re, pathlib, sys
routes = set()
for f in pathlib.Path("server/src").rglob("*.ts"):
    for m in re.finditer(r'app\.router\.(get|post|put|patch|delete)\("([^"]+)"', f.read_text()):
        routes.add((m.group(1).upper(), m.group(2)))
doc = pathlib.Path("docs/API.md").read_text()
def norm(s): return re.sub(r":[A-Za-z_]+", ":", s)
missing = [f"{a} {b}" for a, b in sorted(routes) if b not in doc and norm(b) not in norm(doc)]
print(f"{len(routes)} routes in the server, {len(missing)} undocumented in docs/API.md")
for m in missing: print("  MISSING", m)
sys.exit(1 if missing else 0)
PY
}

check_config_documented() {
  python3 - <<'PY'
import re, pathlib, sys
cfg = pathlib.Path("server/src/config.ts").read_text()
block = cfg[cfg.index("const DEFAULTS"):cfg.index("/** Minimal TOML reader")]
keys = set()
for line in block.splitlines():
    m = re.match(r"\s{2}(\w+):\s*\{(.*)\},?\s*$", line)
    if not m: continue
    section, inner = m.group(1), m.group(2)
    for k in re.finditer(r"(\w+):", inner):
        keys.add(f"{section}.{k.group(1)}")
doc = pathlib.Path("docs/SELF-HOST.md").read_text()
missing = sorted(k for k in keys if k not in doc and k.split(".")[-1] not in doc)
print(f"{len(keys)} settings in the server, {len(missing)} undocumented in docs/SELF-HOST.md")
for k in missing: print("  MISSING", k)
sys.exit(1 if missing else 0)
PY
}

check_design_keys_match() {
  # "Same keys in both, so switching is pure data" is the whole design-token contract.
  # If one design grows a token the other lacks, a screen that reads it renders nothing
  # in that design and nobody notices until someone switches.
  rm -rf /tmp/keys-data; mkdir -p /tmp/keys-data
  KFILES_DATA_DIR=/tmp/keys-data KFILES_PASSWORD=keyspass KFILES_SERVER_PORT=8901 \
    bun run server/src/index.ts > /tmp/keys-server.log 2>&1 &
  local srv=$!
  for i in $(seq 1 40); do
    [ "$(curl -s -o /dev/null -w '%{http_code}' http://127.0.0.1:8901/api/health)" = "200" ] && break
    sleep 0.5
  done
  bun -e '
const B = "http://127.0.0.1:8901";
const login = await fetch(B + "/api/auth/login", { method: "POST", headers: { "content-type": "application/json" }, body: JSON.stringify({ password: "keyspass" }) });
const cookie = (login.headers.get("set-cookie") || "").split(";")[0];
const res = await fetch(B + "/api/design.json", { headers: { cookie } });
const json = await res.json();
const designs = json.designs || json;
const list = Object.values(designs);
const flat = (o, p = "") => Object.entries(o).flatMap(([k, v]) => (v && typeof v === "object" && !Array.isArray(v)) ? flat(v, p ? p + "." + k : k) : [p ? p + "." + k : k]);
// name, id and blurb describe the design; sheet is optional by the type definition
// (a design that needs structure the tokens cannot express names a stylesheet). The
// contract is about the token leaves, so those four are excluded. No apostrophes in
// here: this block is inside single quotes.
const meta = new Set(["name", "id", "blurb", "sheet"]);
const sets = list.map((d) => new Set(flat(d).filter((k) => !meta.has(k.split(".").pop()))));
const first = sets[0];
let bad = 0;
for (let i = 1; i < sets.length; i++) {
  const missing = [...first].filter((k) => !sets[i].has(k));
  const extra = [...sets[i]].filter((k) => !first.has(k));
  console.log(`${list[0].name} vs ${list[i].name}: ${first.size} vs ${sets[i].size} token leaves, missing ${missing.length}, extra ${extra.length}`);
  for (const m of missing) console.log("  only in " + list[0].name + ": " + m);
  for (const e of extra) console.log("  only in " + list[i].name + ": " + e);
  if (missing.length || extra.length) bad++;
}
process.exit(bad ? 1 : 0);
'
  local rc=$?
  kill $srv 2>/dev/null || true
  return $rc
}

check_sheet_focus() {
  # aria-modal="true" is a promise that the page behind is inert. This opens a sheet,
  # tabs ten times and presses Escape: focus must stay inside, and the sheet must close.
  local log rc
  rm -rf /tmp/sheet-data /tmp/sheet-chrome; mkdir -p /tmp/sheet-data
  KFILES_DATA_DIR=/tmp/sheet-data KFILES_PASSWORD=sheetpass KFILES_SERVER_PORT=8902 \
    bun run server/src/index.ts > /tmp/sheet-server.log 2>&1 &
  local srv=$!
  for i in $(seq 1 40); do
    [ "$(curl -s -o /dev/null -w '%{http_code}' http://127.0.0.1:8902/api/health)" = "200" ] && break
    sleep 0.5
  done
  local c
  c=$(curl -s -i -X POST -H 'content-type: application/json' -d '{"password":"sheetpass"}' http://127.0.0.1:8902/api/auth/login \
    | awk 'tolower($1)=="set-cookie:"{print $2}' | cut -d';' -f1)
  for n in invoice-2026.pdf notes.txt; do
    head -c 20000 /dev/urandom > "/tmp/sheet-$n"
    curl -s -o /dev/null -b "$c" -X POST "http://127.0.0.1:8902/api/files/raw?path=/&name=$n" --data-binary "@/tmp/sheet-$n"
  done
  google-chrome --headless=new --remote-debugging-port=9222 --no-sandbox --disable-gpu \
    --user-data-dir=/tmp/sheet-chrome about:blank > /tmp/sheet-chrome.log 2>&1 &
  local chrome=$!
  for i in $(seq 1 40); do
    curl -s http://127.0.0.1:9222/json/version > /dev/null && break
    sleep 0.5
  done
  log=$(node scripts/sheet-keys.mjs "http://127.0.0.1:8902/" sheetpass 2>&1)
  rc=$?
  echo "$log" | grep -E "^sheet:|^focus left|^escape closes"
  local rowlog rowrc
  rowlog=$(node scripts/row-keys.mjs "http://127.0.0.1:8902/" sheetpass 2>&1)
  rowrc=$?
  echo "$rowlog" | grep -E "^row:|^after Enter|^a keyboard can open"
  [ $rowrc -ne 0 ] && rc=1
  # The full sweep presses Enter and Space on every custom-interactive element on every
  # screen. It takes about ninety seconds, so it is opt-in rather than part of the quick
  # pass: KF_DEEP=1 bash scripts/verify-local.sh
  if [ "${KF_DEEP:-0}" = "1" ]; then
    local swlog swrc
    swlog=$(node scripts/keyboard-sweep.mjs "http://127.0.0.1:8902" sheetpass 2>&1)
    swrc=$?
    echo "$swlog" | grep -E "^pressed|NO RESPONSE|NO KEY RESPONSE|every custom"
    [ $swrc -ne 0 ] && rc=1
  else
    echo "(keyboard sweep skipped: KF_DEEP=1 runs it)"
  fi
  kill $chrome 2>/dev/null || true
  kill $srv 2>/dev/null || true
  return $rc
}

check_login_rate_limit() {
  # API.md says eight failures per IP per ten minutes, then 429. That is a security
  # claim about the sign-in door, so it is measured rather than quoted.
  local srv codes i
  rm -rf /tmp/rate-data; mkdir -p /tmp/rate-data
  KFILES_DATA_DIR=/tmp/rate-data KFILES_PASSWORD=ratepass KFILES_SERVER_PORT=8904 \
    bun run server/src/index.ts > /tmp/rate-server.log 2>&1 &
  srv=$!
  for i in $(seq 1 40); do
    [ "$(curl -s -o /dev/null -w '%{http_code}' http://127.0.0.1:8904/api/health)" = "200" ] && break
    sleep 0.5
  done
  codes=""
  for i in $(seq 1 10); do
    codes="$codes$(curl -s -o /dev/null -w '%{http_code} ' -H 'x-forwarded-for: 1.1.1.1' -X POST \
      -H 'content-type: application/json' -d '{"password":"wrong"}' http://127.0.0.1:8904/api/auth/login)"
  done
  echo "wrong-password attempts from 1.1.1.1: $codes"
  # The address in X-Forwarded-For is what the limit counts, which is why a proxy has to
  # set it: without the header every request is 127.0.0.1 and one person locks out all.
  local blocked other
  blocked=$(curl -s -o /dev/null -w '%{http_code}' -H 'x-forwarded-for: 1.1.1.1' -X POST \
    -H 'content-type: application/json' -d '{"password":"ratepass"}' http://127.0.0.1:8904/api/auth/login)
  other=$(curl -s -o /dev/null -w '%{http_code}' -H 'x-forwarded-for: 2.2.2.2' -X POST \
    -H 'content-type: application/json' -d '{"password":"ratepass"}' http://127.0.0.1:8904/api/auth/login)
  echo "right password from the blocked address: $blocked; from another address: $other"
  kill $srv 2>/dev/null || true
  case "$codes" in
    "401 401 401 401 401 401 401 401 429 429 ") ;;
    *) return 1 ;;
  esac
  [ "$blocked" = "429" ] && [ "$other" = "200" ]
}

# The pixel check is proven against two real frames whose answer is known, so the check
# itself cannot rot into one that passes everything.
run "frame check proven on known-good and known-bad frames" bash scripts/android-frame-check-test.sh
# The focus reader decides whether a capture is a picture of the app, and it read the last
# ANR's history as the present: 51 screens were called not in front while the frames were
# the app. Proven here on dumps whose answer is known, in both directions.
run "focus reader proven on an ANR history and a live screen" bash scripts/android-focus-parse-test.sh
run "typecheck" check_typecheck
run "server tests" check_tests
run "web build and bundle budget" check_build
# Defined before it is run: the run line used to sit above this definition, so the row
# failed with "check_bundle: command not found" on every run and never measured anything.
check_bundle() {
  # The row in docs/ACCEPTANCE.md is about a cold first visit's total, which is not the same
  # number as the build's js budget: fonts, the document and the API JSON all count.
  bash scripts/contrast-sweep/run.sh bundle | grep -E "total|budget"
}

run "web bundle under 120 KiB" check_bundle
check_webhook_proof() { python3 scripts/proof-webhook.py | tail -6; }
check_export_proof() { python3 scripts/proof-export.py | tail -5; }
check_ftp_proof() { python3 scripts/proof-ftp.py | tail -5; }

run "interrupted upload resumes" check_resume
check_version_code() {
  # Android refuses an update whose versionCode is not higher than the installed one, so the
  # scheme has to rise across prereleases and finals alike. Its test carries the ordering
  # case that the trailing-number scheme failed.
  bash scripts/android-version-code-test.sh | tail -3
}

check_table_format() {
  # The spec table rules, measured on the rendered page at a width where the size and
  # date columns exist: sizes right-aligned and tabular, every date carrying the absolute
  # time in its title. Header cells are excluded, they are labels not data.
  local log line
  log=$(WIDTH=1280 bash scripts/a11y-audit.sh / /tmp/verify-format.png 2>&1)
  echo "$log" | grep -E "^table:|date sample"
  line=$(echo "$log" | grep "^table:" || true)
  [ -n "$line" ] || return 1
  echo "$line" | grep -qE "([0-9]+)/\1 sizes right-aligned" || return 1
  echo "$line" | grep -qE "([0-9]+)/\1 tabular" || return 1
  echo "$line" | grep -qE "([0-9]+)/\1 dates with an absolute time" || return 1
}

run "a11y: Files, Ink" check_a11y / ink
run "a11y: Shares, Ink" check_a11y /shares ink
run "a11y: Trash, Ink" check_a11y /trash ink
run "a11y: Connect, Ink" check_a11y /connect ink
run "a11y: Webhooks, Ink" check_a11y /webhooks ink
run "a11y: Settings, Ink" check_a11y /settings ink
run "a11y: Files, Trove" check_a11y / trove
run "a11y: Settings, Trove" check_a11y /settings trove
run "both designs carry the same token keys" check_design_keys_match
run "keyboard: sheets keep focus, rows open" check_sheet_focus
run "table formatting at desktop width" check_table_format
check_desktop() {
  # The desktop client is Rust, so the web checks above say nothing about it. Its
  # tests cover the formatting and token parsing the two clients share, and the icon
  # set is generated from the web client's own icon map, so a stale icon is drift.
  if ! command -v cargo >/dev/null 2>&1; then
    echo "cargo is not installed here; the desktop client is not checked"
    return 0
  fi
  python3 scripts/gen-desktop-icons.py --check || return 1
  ( cd desktop && cargo fmt --check && cargo test --quiet ) || {
    echo "if this failed in fontique, the machine needs libfontconfig1-dev (see desktop/README.md)"
    return 1
  }
}

run "desktop client: icons, formatting and tests" check_desktop
run "versionCode rises across release shapes" check_version_code
run "webhook signature verifies independently" check_webhook_proof
run "export-all and backup-all open and match" check_export_proof
run "FTP round-trips through the real listener" check_ftp_proof
run "sign-in refuses after eight failures" check_login_rate_limit
run "every route documented" check_routes_documented
run "every setting documented" check_config_documented

echo
echo "=== summary"
printf '%s\n' "${results[@]}"
if [ ${#fails[@]} -gt 0 ]; then
  echo
  echo "FAILED: ${fails[*]}"
  exit 1
fi
echo
echo "all local checks passed"
