#!/usr/bin/env bash
# versionCode for a release version, monotonic across every release shape.
#
# Android refuses an install whose versionCode is not higher than the one already on the
# phone, so the number has to keep growing across prereleases and final releases alike.
# Taking the trailing number alone broke that: 0.1.0-alpha.14 became 14 and the first stable
# 0.1.0 became 1, which Android rejects as a downgrade. Encoding every part instead:
#
#   major * 10,000,000 + minor * 100,000 + patch * 1,000 + stage
#
# where stage is 100 * the stage's rank plus its number: alpha 1, beta 2, rc 3, and a final
# release 999. So 0.1.0-alpha.14 is 100114, 0.1.0-beta.1 is 100201, 0.1.0 is 100999, and
# 0.1.1-alpha.1 at 101101 is above all three. A final release always outranks its own
# prereleases, and so does a later stage: the number alone would have put alpha.14 above
# beta.1.
#
#   scripts/android-version-code.sh 0.1.0-alpha.14   -> 100014
set -euo pipefail

version=${1:-}
if [ -z "$version" ]; then
  echo "usage: android-version-code.sh <version, leading v allowed>" >&2
  exit 2
fi
version=${version#v}

if ! [[ $version =~ ^([0-9]{1,4})\.([0-9]{1,2})\.([0-9]{1,2})(-([A-Za-z]+)\.?([0-9]{1,2})?)?$ ]]; then
  echo "not a version: $version" >&2
  exit 2
fi

major=${BASH_REMATCH[1]}
minor=${BASH_REMATCH[2]}
patch=${BASH_REMATCH[3]}
pre=${BASH_REMATCH[5]:-}
prenum=${BASH_REMATCH[6]:-}

if [ -z "$pre" ]; then
  stage=999
else
  case "${pre,,}" in
    alpha) rank=1 ;;
    beta)  rank=2 ;;
    rc)    rank=3 ;;
    *) echo "unknown prerelease stage: $pre (alpha, beta or rc)" >&2; exit 2 ;;
  esac
  # The number is two digits at most, so a stage can never reach the next one's range.
  stage=$(( rank * 100 + ${prenum:-1} ))
fi

code=$(( major * 10000000 + minor * 100000 + patch * 1000 + stage ))
if [ "$code" -lt 1 ] || [ "$code" -gt 2100000000 ]; then
  echo "versionCode $code is out of range for $version" >&2
  exit 2
fi
printf '%s\n' "$code"
