# KFiles 0.1.0-alpha.14

Everything since alpha.13. The phone carries the design layer now, and the repo
carries the rule that a release cannot be built from Kotlin nothing compiled.

## Both clients

- **A design is data on the phone too.** The app reads `/api/design.json` and wears
  those tokens: colours, the three font stacks, radii, motion, row metrics. The
  Settings picker lists whatever designs the server sends, with each one's own name
  and description, instead of a hardcoded list of ids. A design made only of tokens
  renders on the phone with no code change.

## Phone

- **Settings says which design is in use.** The active design's card is outlined and
  carries an "in use" pill; the other is plain. Both designs show it, and the mark
  moves when you switch.
- **Accent is one control**, with its label, a swatch of the design's accent and the
  words "design default", rather than a lone black square.
- **Camera backup sees the whole folder.** One listing is a page, so a folder past
  the page size used to hide its older rows: those photos looked new on every pass,
  were attempted again, and could spend a pass's uploads before reaching a photo that
  really was new. It now walks the pages.

## Web

- **The site works with a thumb and with a keyboard.** At phone widths every control is
  at least 44 px on its short side, which it was not: 26 of 37 interactive elements were
  34 px, the row checkboxes were 13 px with nothing around them, and a folder's name was
  a 20 px tall link. The file-type glyph steps aside at that width so names still fit,
  and preview and download fold into the row menu, which took clipped names from 2 of 11
  to 0.
- **A sheet keeps the keyboard inside it.** Every sheet says `aria-modal="true"`, which
  tells a screen reader the page behind is inert, and that was not true: three of ten Tab
  presses landed behind the open sheet. Tab and Shift+Tab now cycle inside, and closing
  returns focus where it was.
- **A row opens with Enter or Space.** Rows were in the tab order and ignored both keys,
  so a keyboard user could focus a file and not open it.
- **Focus is visible everywhere**, including the search field, which used to cancel the
  focus ring and show only a one-pixel border colour change.
- **A folder row says when it was modified on hover**, the same as a file row.
- The Export All handler carries a note that Export All is the metadata index and Backup
  All is the bytes, so a later tidy-up does not merge two endpoints that are different on
  purpose.

## Server

- **A multipart upload keeps its filename.** `curl -F "file=@report.pdf"` used to
  store the file as `upload-<timestamp>.bin` and throw the part's name away. The form
  part's filename is used unless `?name=` or `X-Filename` says otherwise.

## Tests and the release path

- **The scale test proves its own setup.** It seeds a folder of 2,041 files through
  its own token, then asserts a new photo lands, the next pass uploads nothing, and
  the row count holds. It used to depend on a shell loop, which proved 2,000 rows in
  a folder while the test read 24 in another one.
- **Tests cannot leak into each other.** A `PrefsResetRule` snapshots the app's
  preferences before each test and puts them back after, including when a test fails.
- **The gate names the test that matters.** The count gate would have passed with the
  scale test missing entirely; it now requires 16 tests and requires that test by
  name in the results XML.
- **The scale numbers are in the artifact**, not just a green tick.
- **No Kotlin reaches main that a green build has not compiled.** The guard is a
  lookup in `ci/android-green-trees.txt`, which the android workflow appends to after
  a successful build on main, and the release waits for the same check.
- **Everything checkable without CI is one command**: `bash scripts/verify-local.sh`,
  eighteen checks in about 76 seconds. It covers typecheck, the server's 46 integration
  tests, the bundle budget, a resuming upload, the accessibility audit on every screen in
  both designs, the design-token contract, keyboard behaviour, table formatting, the
  sign-in limit, and route and setting documentation. `KF_DEEP=1` adds a sweep that
  presses Enter and Space on every control on every screen.
- **The server's integration suite is 46 tests**, run by CI and by that command.

## Documentation

- **SELF-HOST.md documents all 30 settings** with their defaults, checked against the
  code rather than recalled.
- **It also explains a locked sign-in**: eight failed passwords per address per ten
  minutes, that the right password is refused too, that there is no setting for it, and
  why the reverse proxy must pass `X-Forwarded-For` or one person locks out everybody.
- **API.md covers all 60 routes**, including the public auth-state probe a client asks
  before it paints.
- **The webhook page was run end to end** with its own curl and its own verification
  snippets in Node, Python and shell, which is how the multipart filename bug surfaced.

## Known

- The idle RSS budget is still the number it was. The measurement and the three
  options are with you; nothing here changes it.
