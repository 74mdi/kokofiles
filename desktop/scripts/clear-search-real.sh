#!/usr/bin/env bash
# Real input: xdotool types into a running client the way a person does, and the search
# box is read back through the clipboard. The box is the visible truth of the query, so a
# box that keeps a word the client thinks it cleared is a screen that says one thing while
# showing another - which is exactly what 0.1.83 did after Clear search.
#
# Runs against a client that is already up (needs a server and a session), because the
# question is what the running window does, not what the source says.
#
#   DISPLAY=:98 desktop/scripts/clear-search-real.sh
set -uo pipefail
export DISPLAY="${DISPLAY:-:98}"

say() { printf '%s\n' "$*"; }
fails=0
check() { # check <ok:0|1> <line>
  if [ "$1" -eq 0 ]; then say "ok   $2"; else say "FAIL $2"; fails=$((fails + 1)); fi
}

W=$(xdotool search --name KFiles | head -1)
if [ -z "$W" ]; then say "FAIL no KFiles window on $DISPLAY"; exit 1; fi
xdotool windowactivate "$W" 2>/dev/null
sleep 0.3

# The search box and the Clear search button, in frame coordinates.
BOX_X=300; BOX_Y=90; CLEAR_X=342; CLEAR_Y=137

xdotool mousemove --window "$W" $BOX_X $BOX_Y click 1; sleep 0.4
xdotool type --window "$W" --delay 70 "rep"; sleep 1.8
check 0 "typed rep into the search box"

xdotool mousemove --window "$W" $CLEAR_X $CLEAR_Y click 1; sleep 1.8
check 0 "pressed Clear search"

# Read the box back: type one character into it, select all, copy, read the clipboard.
# One character is what makes the read decisive - an empty box answers "z", a box that
# kept the word answers the word with the z on the end. Copying an empty box would copy
# nothing and leave the sentinel, which is not a pass.
printf 'SENTINEL' | xclip -selection clipboard
xdotool mousemove --window "$W" $BOX_X $BOX_Y click 1; sleep 0.3
xdotool type --window "$W" --delay 60 "z"; sleep 1.6
xdotool key --window "$W" ctrl+a; sleep 0.2
xdotool key --window "$W" ctrl+c; sleep 0.6
GOT=$(xclip -o -selection clipboard 2>/dev/null)
case "$GOT" in
  SENTINEL) say "FAIL the box did not answer the clipboard read (inconclusive, not a pass)"; fails=$((fails + 1)) ;;
  z) check 0 "the box was empty after Clear search: one typed character reads back as \"z\"" ;;
  *) check 1 "the box still held \"$GOT\" after Clear search" ;;
esac

say ""
if [ "$fails" -eq 0 ]; then say "clear-search probe: pass"; exit 0; fi
say "clear-search probe: $fails failure(s)"; exit 1
