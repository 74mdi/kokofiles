#!/usr/bin/env bash
# The desktop's control for a pixel diff: shoot the same screens three times on one
# build and compare. A page shows a fresh pairing code, a fresh share slug and a live
# token value on every load, so a plain before/after diff cannot tell a styling change
# from content that simply differs between runs.
#
# Regions that differ in both pairs are content. Regions that differ in only one pair
# are unstable - a fade, a late frame, a lazy layout - and a change that claims to be
# visually neutral cannot rest on them.
#
# Usage: scripts/desktop-samediff.sh <binary> <server> <size> [out-dir]
#   e.g. scripts/desktop-samediff.sh target/debug/kfiles-desktop http://127.0.0.1:8899 450x300
set -euo pipefail

BIN="${1:?give the binary path}"
SERVER="${2:?give the server url}"
SIZE="${3:?give the window size, e.g. 450x300}"
OUT="${4:-$(mktemp -d)}"
mkdir -p "$OUT"

for run in 1 2 3; do
  "$BIN" --server "$SERVER" --size "$SIZE" --screenshot "$OUT/run$run" >/dev/null 2>&1 || {
    echo "desktop-samediff: run $run failed" >&2
    exit 1
  }
done

python3 - "$OUT" <<'PY'
import sys, os
import numpy as np
from PIL import Image

out = sys.argv[1]
runs = [os.path.join(out, f"run{i}") for i in (1, 2, 3)]
names = sorted(f for f in os.listdir(runs[0]) if f.endswith('.png'))
unstable_total = 0
for name in names:
    paths = [os.path.join(r, name) for r in runs]
    if not all(os.path.exists(p) for p in paths):
        print(f"{name:24s} missing in a run")
        unstable_total += 1
        continue
    imgs = [np.asarray(Image.open(p).convert('RGB')).astype(np.int16) for p in paths]
    if len({i.shape for i in imgs}) != 1:
        print(f"{name:24s} different window size between runs")
        unstable_total += 1
        continue
    # Block level, not pixel level. A pairing code that changes every run redraws
    # different glyphs each time, so the same pixels are not the ones that move; what is
    # stable is the region. An 8x8 block counts as changed if any pixel in it moved, and
    # a block that changes in one pair but not the others is the unstable kind.
    def blocks(a, b, size=8):
        h, w, _ = a.shape
        hb, wb = h // size, w // size
        d = np.any(a[:hb*size, :wb*size] != b[:hb*size, :wb*size], axis=2)
        return d.reshape(hb, size, wb, size).any(axis=(1, 3))
    b12, b13, b23 = blocks(imgs[0], imgs[1]), blocks(imgs[0], imgs[2]), blocks(imgs[1], imgs[2])
    content = b12 & b13 & b23
    unstable = (b12.astype(int) + b13.astype(int) + b23.astype(int)) == 1
    if unstable.sum() == 0:
        print(f"{name:24s} stable: {content.sum()} block(s) differ in every pair (content), 0 unstable")
    else:
        ys, xs = np.nonzero(unstable)
        print(f"{name:24s} UNSTABLE: {unstable.sum()} block(s) differ in only one pair, "
              f"at y{ys.min()*8}-{ys.max()*8} x{xs.min()*8}-{xs.max()*8}")
        unstable_total += 1
print(f"\n{len(names)} screens, {unstable_total} with unstable pixels")
sys.exit(1 if unstable_total else 0)
PY
