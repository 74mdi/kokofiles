#!/usr/bin/env bash
# Ten boots of the real bench, reporting the idle RSS of each and then the median
# and the full range.
#
# One sample cannot decide a 1.5 MB question: identical boots on the same machine
# came back 40.5, 40.6, 41.5, 41.5, 41.5 MB. This runs the bench N times (default
# 10) and prints every sample, because a median with the spread hidden is the same
# mistake in a nicer suit.
set -u
cd "$(dirname "$0")/.."
export PATH="$HOME/.bun/bin:$PATH"
N=${1:-10}
SAMPLES=()
for i in $(seq 1 "$N"); do
  line=$(bun run bench 2>&1 | grep -E "idle RSS" | head -1)
  mb=$(echo "$line" | sed -E 's/.*idle RSS +([0-9.]+) MB.*/\1/')
  verdict=$(echo "$line" | awk '{print $1}')
  echo "boot $i: ${mb:-?} MB  $verdict"
  [ -n "${mb:-}" ] && SAMPLES+=("$mb")
done
if [ ${#SAMPLES[@]} -eq 0 ]; then echo "no samples: the bench did not print an idle figure"; exit 1; fi
python3 - "${SAMPLES[@]}" <<'PY'
import statistics, sys
xs = sorted(float(x) for x in sys.argv[1:])
print(f"samples {len(xs)}  min {xs[0]}  median {statistics.median(xs)}  max {xs[-1]}  spread {round(xs[-1] - xs[0], 1)} MB")
PY
