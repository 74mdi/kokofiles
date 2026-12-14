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
| 12 | Name (sort) | `12-tab.png` |
| 13 | Asc / Desc | `13-tab.png` |
| 14 | the view toggle | `14-tab.png` |
| 15 | the table's select-all checkbox | `15-tab.png` |
| 16 | the first row's checkbox | `16-tab.png` |
| 17 | the first row's download button | `17-tab.png` |
| 18 | the first row's more button | `18-tab.png` |
| 19 | the second row's checkbox | `19-tab.png` |
| 20 | the second row's download button | `20-sheet-open.png` |

The order is the visual one: rail top to bottom, rail footer, then the page's toolbar
left to right, then the table header, then each row in turn. Nothing is reachable only
by mouse.

Two things the same capture shows, which is why this file exists rather than a sentence
in the audit:

- **Enter works.** An earlier run stopped on the Upload button, pressed Enter, and the
  file picker opened.
- **Escape does not close a sheet yet.** `21-sheet-escaped.png` and
  `22-after-escape.png` are byte-identical: the sheet is opened by calling the same
  callback the New link button calls, Escape is dispatched at it, and nothing happens.
  The sheet's own `FocusScope` was added for this and does not receive the key, so the
  next attempt has to check `has-focus` inside the sheet rather than assume that
  `focus()` from a property-change handler is enough.

What this does not prove: that the ring is visible at every stop to a person looking at
the screen (it is drawn and the frames show it), that the order matches what a user
expects beyond the Files screen (only Files was walked), and anything about a screen
reader, which this box cannot exercise.
