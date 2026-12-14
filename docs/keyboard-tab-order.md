# The tab order, as it actually runs

Captured by the app itself: `kfiles-desktop --tab-probe DIR --size 1280x860` walks the
focus chain with a real Tab event dispatched into the window (`WindowEvent::KeyPressed`)
and writes one PNG per stop through `take_snapshot`, the same path `--screenshot` uses.
Nothing outside the process touches the pixels, so what you see is the window's own
frame. The flag is a review tool; no normal launch reaches it.

Frames are in `docs/tab-order/`, one per stop, and `contact-sheet.png` shows all of them.

| Stop | What has focus | Frame |
| --- | --- | --- |
| 0 | nothing (the window opens unfocused) | `00-no-focus.png` |
| 1 | Files (rail) | `01-tab.png` |
| 2 | Shares | `02-tab.png` |
| 3 | Webhooks | `03-tab.png` |
| 4 | Connect phone | `04-tab.png` |
| 5 | Trash | `05-tab.png` |
| 6 | Settings | `06-tab.png` |
| 7 | Ink (rail footer, design) | `07-tab.png` |
| 8 | Trove | `08-tab.png` |
| 9 | Folder (page action) | `09-tab.png` |
| 10 | Upload | `10-tab.png` |
| 11 | the search field | `11-tab.png` |
| 12 | the sort menu (the current key) | `12-tab.png` |
| 13 | the view toggle | `13-tab.png` |
| 14 | the table's select-all checkbox | `14-tab.png` |
| 15 | the first row's checkbox | `15-tab.png` |
| 16 | the first row's download button | `16-tab.png` |
| 17 | the first row's more button | `17-tab.png` |
| 18 | the second row's checkbox | `18-tab.png` |
| 19 | the second row's download button | `19-tab.png` |
| 20 | the second row's more button | `20-tab.png` |

The last two frames are not stops: `21-sheet-open.png` is the share sheet opened by the
app itself, and `22-after-escape.png` is the same window after Escape was dispatched at
it. Until the sort control became one button the sheet frames were numbered one early,
so a row's more button was filed as `20-sheet-open.png`; the names are checked against
the frames now, not counted.

Each stop above was confirmed by diffing each frame against the one before it: the
changed region is the ring leaving one control and arriving at the next, and its
coordinates are the control's. That is how the table says "the sort menu" and not "a
button somewhere in the toolbar".

The order is the visual one: rail top to bottom, rail footer, then the page's toolbar
left to right, then the table header, then each row in turn. Nothing is reachable only
by mouse.

The sort control is one stop where it used to be two: it names the current key and opens
a menu of the four, so the second button that read Asc or Desc is gone. The menu's own
rows are not in this table because the menu does not exist while it is closed; walking
Tab inside it is the next thing to measure, not something this capture shows.

Two things the same capture shows, which is why this file exists rather than a sentence
in the audit:

- **Enter works.** An earlier run stopped on the Upload button, pressed Enter, and the
  file picker opened.
- **Escape closes a sheet.** The sheet is opened by calling the same callback the New
  link button calls, Escape is dispatched at it, and the frames show the sheet appear
  and go (`21-sheet-escaped.png`, `22-after-escape.png`).

  It took one diagnosis worth recording, because the same pattern applies to the row
  menu and the picker. The first version created the overlay only while a sheet was open
  (`if (State.sheet != SheetKind.none) : SheetOverlay {}`) and asked for focus from a
  change handler. Two frames came back byte-identical. The cause was the creation, not
  the key: a focus scope that does not exist yet cannot take focus, so the sheet appeared
  with its scope unfocused and Escape went to the control behind the scrim. The overlay is
  now instantiated always and hidden with `visible`, so the scope is in the tree before it
  is asked for, and the key lands.

What this does not prove: that the ring is visible at every stop to a person looking at
the screen (it is drawn and the frames show it), that the order matches what a user
expects beyond the Files screen (only Files was walked), the tab order inside the sort
menu or any sheet (neither is walked), and anything about a screen reader, which this
box cannot exercise.
