#!/usr/bin/env bash
# Does this APK carry the signature the repository says it should?
#
#   scripts/check-apk-fingerprint.sh <apk> [expected-sha256]
#
# Exit 0 only when apksigner read a certificate and its digest matches the expected one. Every
# other outcome is a failure with its own sentence: no APK, no apksigner, apksigner refused the
# file, apksigner printed no digest, or the digest is a different key. A check that cannot read
# the signature must never report the APK as fine - "not found" and "cannot see" are different
# answers, and only one of them is safe to pass.
#
# The expected value is the second argument when given (that is how a control run points it at a
# wrong fingerprint on purpose), otherwise android/signing-key-sha256.txt in this repository.
set -uo pipefail

APK=${1:-}
EXPECTED=${2:-}
if [ -z "$APK" ]; then
  echo "usage: $0 <apk> [expected-sha256]" >&2
  exit 1
fi
if [ ! -f "$APK" ]; then
  echo "no APK at $APK" >&2
  exit 1
fi

if [ -z "$EXPECTED" ]; then
  fp="$(dirname "$0")/../android/signing-key-sha256.txt"
  if [ ! -f "$fp" ]; then
    echo "no $fp, so there is no fingerprint to check the APK against" >&2
    exit 1
  fi
  EXPECTED=$(grep -v '^#' "$fp" | tr -d '[:space:]:' | tr 'A-F' 'a-f')
fi
EXPECTED=$(printf '%s' "$EXPECTED" | tr -d '[:space:]:' | tr 'A-F' 'a-f')
if [ -z "$EXPECTED" ]; then
  echo "the expected fingerprint is empty, so there is nothing to compare against" >&2
  exit 1
fi

sdk="${ANDROID_HOME:-${ANDROID_SDK_ROOT:-/usr/local/lib/android/sdk}}"
apksigner=$(ls -d "$sdk"/build-tools/*/apksigner 2>/dev/null | sort -V | tail -1 || true)
if [ -z "$apksigner" ] || [ ! -x "$apksigner" ]; then
  echo "no apksigner under $sdk/build-tools, so the signature cannot be read" >&2
  exit 1
fi
echo "using $apksigner"

certs=$(mktemp)
if ! "$apksigner" verify --print-certs "$APK" > "$certs" 2>&1; then
  echo "apksigner refused $APK:" >&2
  tail -3 "$certs" >&2
  rm -f "$certs"
  exit 1
fi
# apksigner reads the v2 and v3 signature blocks, which is what AGP writes for a minSdk of 26.
# keytool -printcert -jarfile only reads the old v1 JAR signature, which is absent on such an
# APK, so it would reject a correctly signed build.
got=$(grep -m1 'certificate SHA-256 digest' "$certs" | sed 's/.*digest: *//' | tr -d '[:space:]:' | tr 'A-F' 'a-f')
rm -f "$certs"
if [ -z "$got" ]; then
  echo "apksigner printed no certificate digest for $APK, so this cannot say what signed it" >&2
  exit 1
fi

echo "expected SHA-256: $EXPECTED"
echo "APK      SHA-256: $got"
if [ "$got" != "$EXPECTED" ]; then
  echo "the APK is not signed with the KFiles release key" >&2
  exit 1
fi
echo "the APK is signed with the KFiles release key"
