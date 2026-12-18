#!/bin/sh
# Keyboard activation, with real input.
#
# A synthetic key dispatched into the window (slint's dispatch_event) reaches the window and
# the window's own handlers, but not the focused control: only Tab arrives at a control,
# because the window handles Tab itself after delivery. So activation cannot be tested that
# way - this drives a real X server with xdotool and reads what the app logs.
#
# Usage: scripts/keys-real.sh <binary>
# Exits non-zero if no focus and no key reach a control.
set -e
BIN=${1:?binary}
DISPLAY_NUM=:97
DIR=$(mktemp -d)
Xvfb $DISPLAY_NUM -screen 0 1400x1000x24 >"$DIR/xvfb.log" 2>&1 &
XVFB=$!
sleep 3
# nohup, a full ten seconds, and keys sent with --window: without all three the keys go to
# whatever X focus happens to be, which under Xvfb with no window manager is often nothing.
DISPLAY=$DISPLAY_NUM KF_KEYS_LISTEN=1 HOME=$DIR nohup "$BIN" --server http://127.0.0.1:9 --keys-probe "$DIR" >"$DIR/app.log" 2>&1 &
APP=$!
sleep 10
WID=$(DISPLAY=$DISPLAY_NUM xdotool search --name KFiles | head -1)
if [ -z "$WID" ]; then
  echo "FAIL no window"; kill $APP $XVFB 2>/dev/null; exit 1
fi
DISPLAY=$DISPLAY_NUM xdotool windowfocus --sync "$WID"
sleep 2
DISPLAY=$DISPLAY_NUM xdotool key --window "$WID" --clearmodifiers Tab Tab Tab Tab
sleep 1
DISPLAY=$DISPLAY_NUM xdotool key --window "$WID" --clearmodifiers Return
sleep 3
kill $APP $XVFB 2>/dev/null || true
FOCUS=$(grep -c '^focus ' "$DIR/app.log" || true)
KEYS=$(grep -c '^key ' "$DIR/app.log" || true)
echo "focus events: $FOCUS, key events: $KEYS"
grep -E '^(focus|key) ' "$DIR/app.log" || true
if [ "$FOCUS" -lt 1 ] || [ "$KEYS" -lt 1 ]; then
  echo "FAIL real input did not reach a control"
  exit 1
fi
echo "ok real input reached a control and was logged"
