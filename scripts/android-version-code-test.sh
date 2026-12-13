#!/usr/bin/env bash
# The versionCode scheme has one job: never go backwards. These cases are the release shapes
# that actually happen, plus the order check that would have caught the bug it replaced.
set -uo pipefail
cd "$(dirname "$0")/.."
script=scripts/android-version-code.sh
fails=0

expect() {
  got=$("$script" "$1" 2>/dev/null) || got="error"
  if [ "$got" = "$2" ]; then
    printf 'ok    %-22s %s\n' "$1" "$got"
  else
    printf 'FAIL  %-22s got %s, wanted %s\n' "$1" "$got" "$2"
    fails=$((fails + 1))
  fi
}

expect 0.1.0-alpha.6   100106
expect 0.1.0-alpha.14  100114
expect v0.1.0-alpha.14 100114
expect 0.1.0-alpha.99  100199
expect 0.1.0-beta.1    100201
expect 0.1.0-rc.2      100302
expect 0.1.0           100999
expect 0.1.1-alpha.1   101101
expect 0.2.0           200999
expect 1.0.0           10000999
expect 2.0.0           20000999

for bad in banana 1.2 1.2.3.4 0.1.0-preview.1 0.1.0-alpha.100 ; do
  if "$script" "$bad" >/dev/null 2>&1; then
    printf 'FAIL  %-22s accepted\n' "'$bad'"
    fails=$((fails + 1))
  else
    printf 'ok    %-22s refused\n' "'$bad'"
  fi
done
if "$script" >/dev/null 2>&1; then
  printf 'FAIL  %-22s accepted\n' "(no argument)"
  fails=$((fails + 1))
else
  printf 'ok    %-22s refused\n' "(no argument)"
fi

# The whole point: sorted by release order, the codes must rise. A stable release has to
# outrank its own prereleases, a later stage has to outrank an earlier one whatever their
# numbers, and the next patch has to outrank the previous stable.
ordered="0.1.0-alpha.1 0.1.0-alpha.6 0.1.0-alpha.13 0.1.0-alpha.14 0.1.0-alpha.99 0.1.0-beta.1 0.1.0-beta.9 0.1.0-rc.1 0.1.0 0.1.1-alpha.1 0.1.1 0.2.0-alpha.1 0.2.0 1.0.0-alpha.1 1.0.0"
prev=0
for v in $ordered; do
  code=$("$script" "$v")
  if [ "$code" -le "$prev" ]; then
    printf 'FAIL  order: %s (%s) does not outrank %s\n' "$v" "$code" "$prev"
    fails=$((fails + 1))
  fi
  prev=$code
done
[ "$fails" -eq 0 ] && printf 'ok    %-22s %s shapes rise in order\n' "order" "15"

if [ "$fails" -gt 0 ]; then
  echo "FAILED: $fails case(s)"
  exit 1
fi
echo "all versionCode cases pass"
