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
  bun test server/test 2>&1 | tail -6
  # bun test exits nonzero on failure, but the pipe swallows that: read the count too.
  bun test server/test 2>&1 | grep -qE "^ *0 fail" || return 1
}

check_build() {
  bun run build 2>&1 | tail -5
  bun run build 2>&1 | grep -q "within the js budget"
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

run "typecheck" check_typecheck
run "server tests" check_tests
run "web build and bundle budget" check_build
run "interrupted upload resumes" check_resume
run "a11y: Files, Ink" check_a11y / ink
run "a11y: Shares, Ink" check_a11y /shares ink
run "a11y: Trash, Ink" check_a11y /trash ink
run "a11y: Connect, Ink" check_a11y /connect ink
run "a11y: Webhooks, Ink" check_a11y /webhooks ink
run "a11y: Settings, Ink" check_a11y /settings ink
run "a11y: Files, Trove" check_a11y / trove
run "a11y: Settings, Trove" check_a11y /settings trove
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
