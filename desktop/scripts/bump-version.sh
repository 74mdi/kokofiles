#!/bin/sh
# Bump the desktop client's version in both files that carry it, and prove they agree.
#
# The two files are desktop/Cargo.toml and desktop/Cargo.lock, and a release has already
# died at the tag because only one of them was moved. Do not edit either by hand: run
# this, which moves both and then asks cargo whether the lock and the manifest agree.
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

t = open('Cargo.toml').read()
m = re.search(r'(?m)^version = "([^"]+)"', t)
if not m:
    sys.exit('no package version line in Cargo.toml')
t2 = t[:m.start(1)] + v + t[m.end(1):]
open('Cargo.toml', 'w').write(t2)

l = open('Cargo.lock').read()
i = l.find('name = "kfiles-desktop"')
if i < 0:
    sys.exit('no kfiles-desktop entry in Cargo.lock')
head, tail = l[:i], l[i:]
m = re.search(r'(?m)^version = "([^"]+)"', tail)
if not m:
    sys.exit('no version line after the kfiles-desktop entry in Cargo.lock')
tail = tail[:m.start(1)] + v + tail[m.end(1):]
open('Cargo.lock', 'w').write(head + tail)
PY

meta=$(mktemp)
err=$(mktemp)
if ! cargo metadata --locked --format-version 1 >"$meta" 2>"$err"; then
    echo "cargo metadata --locked failed - the manifest and the lock disagree:" >&2
    cat "$err" >&2
    rm -f "$meta" "$err"
    exit 1
fi
got=$(python3 -c "import json,sys;d=json.load(open(sys.argv[1]));print(next(p['version'] for p in d['packages'] if p['name']=='kfiles-desktop'))" "$meta")
rm -f "$meta" "$err"
if [ "$got" != "$v" ]; then
    echo "manifest and lock disagree: cargo reports $got, asked for $v" >&2
    exit 1
fi
echo "bumped to $v; cargo metadata --locked agrees"
