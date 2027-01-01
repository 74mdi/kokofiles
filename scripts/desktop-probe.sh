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
# errexit off for this one line: a probe that exits non-zero is the case the output matters
# most for, and with `set -e` the script stopped before printing it. Every FAIL line and every
# refusal was swallowed, and the run looked like a probe that said nothing.
set +e
"$bin" "$@" >"$out" 2>"$err"
rc=$?
set -e
cat "$out"
cat "$err" >&2
failed=0
# Probes write their verdicts to either stream, so both are read. The toolkit's own line
# about the session bus is not a verdict and is dropped before asking whether anything was
# said at all.
said=$(cat "$out" "$err" | grep -v '^Error watching for xdg desktop settings' | grep -v '^[[:space:]]*$')
if printf '%s\n' "$said" | grep -q '^FAIL'; then
  echo "REFUSING to call this a pass: the probe printed a FAIL line" >&2
  failed=1
fi
# A step the probe could not attempt is not a pass either. It says INCOMPLETE and names the
# variable or the fixture it needed, so the run is refused instead of counted as green.
if printf '%s\n' "$said" | grep -q '^INCOMPLETE'; then
  echo "REFUSING to call this a pass: the probe said INCOMPLETE" >&2
  failed=1
fi
# A probe that prints no verdict at all is not a pass either. Silence reads exactly like a
# probe that found nothing, and eight probes were silent when the audit was first run end to
# end. The flag that asked for the probe is named in the refusal so the next person knows
# which one to make speak.
probe_arg=""
for a in "$@"; do
  case "$a" in *-probe) probe_arg="$a" ;; esac
done
if [ -n "$probe_arg" ] && [ -z "$said" ]; then
  echo "REFUSING to call this a pass: $probe_arg printed no verdict line" >&2
  failed=1
fi
rm -f "$out" "$err"
[ "$failed" = 0 ] || exit 1
exit $rc
