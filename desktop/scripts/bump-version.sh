#!/bin/sh
# Bump the desktop client's version in every file that carries it, and prove they agree.
#
# Since the generated UI module became a crate of its own there are two manifests, and
# the lock has an entry for each: desktop/Cargo.toml, desktop/ui-gen/Cargo.toml and the
# two entries in desktop/Cargo.lock. A release has already died at the tag because only
# one file was moved, and a member crate left behind drifts quietly, so this moves all of
# them and then asks cargo whether the lock and the manifests agree.
#
#   desktop/scripts/bump-version.sh 0.1.51
#
# `cargo metadata --locked` is the check the packages workflow itself trusts: it fails in
# a second when the lock and the manifest disagree, and costs nothing when they do not.
set -eu

v=${1:-}
case "$v" in
    [0-9]*.[0-9]*.[0-9]*) ;;
    *) echo "usage: bump-version.sh X.Y.Z" >&2; exit 2 ;;
esac

cd "$(dirname "$0")/.."

python3 - "$v" <<'PY'
import re, sys
v = sys.argv[1]

def bump_manifest(path):
    t = open(path).read()
    m = re.search(r'(?m)^version = "([^"]+)"', t)
    if not m:
        sys.exit('no package version line in ' + path)
    open(path, 'w').write(t[:m.start(1)] + v + t[m.end(1):])

def bump_lock(name):
    l = open('Cargo.lock').read()
    i = l.find('name = "%s"' % name)
    if i < 0:
        sys.exit('no %s entry in Cargo.lock' % name)
    head, tail = l[:i], l[i:]
    m = re.search(r'(?m)^version = "([^"]+)"', tail)
    if not m:
        sys.exit('no version line after the %s entry in Cargo.lock' % name)
    open('Cargo.lock', 'w').write(head + tail[:m.start(1)] + v + tail[m.end(1):])

for p in ('Cargo.toml', 'ui-gen/Cargo.toml'):
    bump_manifest(p)
for n in ('kfiles-desktop', 'kfiles-ui-gen'):
    bump_lock(n)
PY

meta=$(mktemp)
err=$(mktemp)
if ! cargo metadata --locked --format-version 1 >"$meta" 2>"$err"; then
    echo "cargo metadata --locked failed - the manifests and the lock disagree:" >&2
    cat "$err" >&2
    rm -f "$meta" "$err"
    exit 1
fi
got=$(python3 -c "import json,sys;d=json.load(open(sys.argv[1]));print(' '.join(sorted(p['name']+'='+p['version'] for p in d['packages'] if p['name'].startswith('kfiles-'))))" "$meta")
rm -f "$meta" "$err"
want="kfiles-desktop=$v kfiles-ui-gen=$v"
if [ "$got" != "$want" ]; then
    echo "manifest and lock disagree: cargo reports '$got', asked for '$want'" >&2
    exit 1
fi
echo "bumped to $v; cargo metadata --locked agrees on both crates"
