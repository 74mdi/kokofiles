#!/usr/bin/env bash
# Prove the pixel check against two pictures whose answer is known.
#
# A check that has only ever been run by hand rots the first time someone edits it, and the
# way it rots is by passing everything. These two frames come from real runs and are kept in
# the repo for that reason:
#
#   scripts/frame-fixtures/banded-viewer.png  run 52241437337, the viewer that drew a light
#     sheet inside a dark frame: status band 96,96,96 against a screen of 248,248,248, and
#     an image area with one colour in it because nothing was drawn.
#   scripts/frame-fixtures/screen-ok.png      run 52241437337, an ordinary Files screen:
#     both bands are the screen's own 248,248,248 and the list is full of colours.
#   scripts/frame-fixtures/dark-files.png     run 53148148228, the Files screen with the dark
#     theme on: mean luma 23 in the measured region, against 248 for the light screen above.
#     The darkness check was used on six frames before anything proved it could fail - a
#     mode that answers "dark" to everything would have passed all six.
#
# The bars check reads the screen's colour from the middle of the picture rather than from a
# constant, so a dimmed dialog still passes and a dark theme is not a failure. Do not
# "simplify" it to a fixed expected colour.
set -u
cd "$(dirname "$0")/.." || exit 1
CHECK=scripts/android-frame-check.py
BAD=scripts/frame-fixtures/banded-viewer.png
GOOD=scripts/frame-fixtures/screen-ok.png
FAILED=0

expect() {  # expect <0|1> <what> <args...>
  local want=$1 what=$2
  shift 2
  python3 "$CHECK" "$@" >/tmp/frame-check.out 2>&1
  local got=$?
  if [ "$got" != "$want" ]; then
    echo "FRAME CHECK TEST FAILED: $what returned $got, expected $want"
    sed 's/^/    /' /tmp/frame-check.out
    FAILED=$((FAILED + 1))
  else
    echo "frame check test ok: $what"
  fi
}

expect 1 "the banded viewer must fail bars" bars "$BAD"
expect 0 "an ordinary screen must pass bars" bars "$GOOD"
expect 1 "an empty image area must fail variety" variety "$BAD" 40 300 680 1400 40
expect 0 "a full list must pass variety" variety "$GOOD" 40 300 680 1400 40

# The darkness check the dark-theme frames are measured with. It has to separate a dark screen
# from a light one in both directions, or "the screen is dark" is a sentence about nothing.
DARK=scripts/frame-fixtures/dark-files.png
expect 0 "a dark-theme screen must pass the dark check" darkness "$DARK" 0.06 0.15 0.94 0.75 dark 100
expect 1 "a dark-theme screen must fail the light check" darkness "$DARK" 0.06 0.15 0.94 0.75 light 150
expect 1 "a light screen must fail the dark check" darkness "$GOOD" 0.06 0.15 0.94 0.75 dark 100
expect 0 "a light screen must pass the light check" darkness "$GOOD" 0.06 0.15 0.94 0.75 light 150

if [ "$FAILED" != "0" ]; then
  echo "FRAME CHECK TEST FAILED: $FAILED of 8"
  exit 1
fi
echo "frame check test passed: 8 of 8"
