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

- Nothing visual changed. The Export All handler carries a note that Export All is
  the metadata index and Backup All is the bytes, so a later tidy-up does not merge
  two endpoints that are different on purpose.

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

## Known

- The idle RSS budget is still the number it was. The measurement and the three
  options are with you; nothing here changes it.
