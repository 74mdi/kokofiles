# Driving the KFiles desktop window on :98 (harness notes)

Facts that cost runs, so they are written down once.

## Focus is not the problem
`xdotool getwindowfocus` reports the app window (2097155) before and after a click on an
empty area of the page, and clicks that land still do nothing on some controls. So the
"first click only activates the window" theory does not explain missed presses here: there
is no window manager on :98, the input focus is the app's window, and the pointer events
are delivered to it.

## What does go wrong
1. Several app instances stack. `xdotool search --name KFiles` then returns several windows
   at 0,0 and `/tmp/wcap2.sh` may capture a different one from the one being clicked.
   Before trusting a frame, check that exactly one window exists and that
   `xdotool getwindowpid <win>` is the pid you started.
2. The app sets its own size to 800x600 shortly after start, overriding an earlier
   `xdotool windowsize`. Read the size off the capture (`wcap2.sh` prints geometry) and use
   coordinates for that size; do not assume 1280x860.
3. `pkill -f <pattern>` kills the calling shell when the pattern appears in its own command
   line. Kill by pid from `ps -eo pid,cmd`.
4. Background processes started with `setsid nohup ... &` survive only if the bash call ends
   with exit 0. A call that exits non-zero has its detached children killed, which leaves a
   window that still answers `xdotool` and still captures, but is a dead client: every press
   goes nowhere and the frames are identical. This is the trap that produced six "inert"
   presses on a Revoke button. Before any press-and-compare sequence, assert the process is
   alive and not `Z`:
   `ps -o pid,stat -p $(xdotool getwindowpid <win>)` must show `S`/`Ssl`, not `Zs`.
5. Some controls ignore the first press and take the second. Press twice, with a capture in
   between, before concluding a control is dead.

## The zombie window, which is what produced a false "inert button" report
A window that still answers `xdotool getwindowgeometry` and still captures a frame can belong
to a client that is already dead: the shell that started it exited non-zero and the runtime
killed its detached children, leaving the X window and its last frame behind. Every press
then goes nowhere and every frame is identical. Before any press-and-compare sequence:

    PID=$(xdotool getwindowpid "$(xdotool search --name '^KFiles$' | head -1)")
    ps -o pid,stat,cmd -p "$PID"     # must be S or Ssl, never Z or Zs

## Two more ways a press goes to the wrong place
- A control that opens a link spawns the desktop's opener (`xdg-open` here), and the browser
  it starts maps its own window above the app. Every press after that lands in the browser
  while the app's frame stays frozen: it reads exactly like a dead UI. Before pressing
  anything else, check for the browser and close it:
  `ps -eo pid,cmd | grep '[f]irefox-esr'` then kill it and `xdotool windowfocus <app win>`.
- Read the icon coordinates off a fresh frame instead of carrying them between runs. On the
  Shares page the row's three icons sit at x=652, 686 and 740 in an 800x600 window; a press
  at 720 lands between the chevron and the trash, and reads as an inert control.

## What a press proves
A changed frame proves the press landed; an identical frame proves nothing unless a control
press in the same session, immediately before, changed something. The strongest available
form: the same sequence on the previous release binary (kept in /downloads/rel1NN/), where
the difference in outcome is the evidence.
