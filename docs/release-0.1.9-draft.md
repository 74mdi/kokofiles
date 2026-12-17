# Draft notes for the next desktop release

Not published. The release page is his.

## KFiles desktop 0.1.9

## Added

- **The layout audit now looks for a control a container cuts off.** It knew about controls
  past the window's edge, controls drawn over each other, and a sheet body taller than its
  viewport; it did not know about a control cut by the card, cell or panel that holds it. It
  does now, and it names both the control and the box that cut it, for example
  `TEXT-name at 108,285 180x17 is cut by the FileCell it sits in (100,100 200x190)`.

## What the check caught on the way

- **The share sheet's password field, cut by the panel's bottom edge** at a reduced panel
  height, with the audit reporting 0 on all nine screens. That is the case that found the gap:
  the body now takes the larger of its arithmetic and its layout's preferred height.
- **A reservation left behind in the arithmetic.** The share dialog stood 85 px taller than
  what it held, because the room for an open list was still being added after the list had
  moved under its field. The number was right, its position was not, and the space showed as a
  blank strip above the buttons.
- **The file tiles.** The grid cell clips its tile and reported nothing at all, so a name or a
  badge cut by a cell was outside every check. The cell now reports itself and `files-grid`
  reports 63 controls where it reported 53 before.

## What was not tested

- **The probe covers three container kinds on some of their instances, not every instance.**
  Cards, grid cells and sheet panels are each proven: the probe draws a control past one and
  the audit reports it by name, and the same build without the probe reports 0 problems on all
  twelve screens at 900x600 and 1280x860. A shares card or a settings card could still cut a
  control with nothing proving the rule catches it, and those two cannot hold a probe at all:
  `Card` places its children in a `VerticalLayout`, so a child's position belongs to the layout
  and Slint refuses to set it. That is stated here rather than papered over.
- **The probe flags are not in this build.** `--card-clip-probe` and the rest are compiled out
  of a release build and refused as unknown arguments, which is checked on the published
  binary before this page goes up.
- Windows: the same source builds and its tests run on `windows-latest`. Nobody has opened the
  window on Windows.
- A real wheel or trackpad: the scroll offsets in the screenshots were set by the client's own
  review property, not by fingers.
