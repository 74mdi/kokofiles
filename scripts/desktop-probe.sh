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
exec "$bin" "$@"
