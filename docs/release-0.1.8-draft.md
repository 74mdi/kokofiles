# Draft notes for the next desktop release

Not published. The release page is his.

## Fixed

- **The share dialog no longer stands 85 px taller than what it holds, and its list no longer
  covers a field.** The panel reserved room for an open list at the end of its body while the
  list was drawn under the field that owns it, so the space showed as a blank strip above the
  buttons and the list sat on top of the password field. The room is now the list's own height
  and sits directly under its field. Measured at 900x600 and 1280x860: with the list closed
  the last field ends 10 px above the buttons, and with it open the password field sits
  between the list and the buttons, still 10 px clear.

## How the next change gets checked

The machine this client is developed on can no longer link it - rustc peaks above the 2 GB
there - so a UI change is compiled on the desktop workflow and the binary is downloaded and
run locally. `docs/RUNBOOK.md` has the commands and the two image traps.
