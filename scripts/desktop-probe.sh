#!/bin/sh
# Run a desktop probe, but only after the binary says it has the probes.
#
# A probe is review machinery behind cfg(probes), which build.rs turns on for the debug
# profile only. A probe that is compiled out of the binary that runs asserts nothing, and
# a log that says nothing reads exactly like a probe that found nothing. So the binary is
# asked first: `--probe-check` prints "probes on" in a build with the probes and is an
# unknown argument in a build without them.
#
#   scripts/desktop-probe.sh ./desktop/target/debug/kfiles-desktop --layout-probe /tmp/out
set -eu
bin="${1:?usage: desktop-probe.sh BINARY [PROBE ARGS...]}"
shift
if ! "$bin" --probe-check 2>/dev/null | grep -qx 'probes on'; then
  echo "REFUSING: $bin has no probes. A probe run against it would assert nothing." >&2
  exit 1
fi
# A probe that prints a FAIL line and exits 0 is worse than a probe that says nothing:
# the run looks green. The verdict is the FAIL line, so the exit status follows it. The
# probe's own output passes through unchanged, stdout to stdout and stderr to stderr.
out=$(mktemp) || exit 1
err=$(mktemp) || exit 1
"$bin" "$@" >"$out" 2>"$err"
rc=$?
cat "$out"
cat "$err" >&2
failed=0
if grep -q '^FAIL' "$out"; then
  echo "REFUSING to call this a pass: the probe printed a FAIL line" >&2
  failed=1
fi
rm -f "$out" "$err"
[ "$failed" = 0 ] || exit 1
exit $rc
