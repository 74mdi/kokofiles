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
- **Trash rows and webhook log rows show the absolute time on hover**, the same as a file
  row. They said "just now" and nothing else.
- **The sign-in page has a main landmark**, and it no longer asks for the design tokens
  with a session it does not have: that request was answered 401 and logged a console
  error on every visit. `/api/design.json` now answers anonymously, which is what lets the
  sign-in screen paint in the server's design.
- **Lighthouse on the sign-in page, measured after those two fixes**: performance 100,
  accessibility 100, best practices 100, SEO 100, FCP 1.3 s, LCP 1.3 s, TBT 60 ms, CLS 0.

## Server

- **A multipart upload keeps its filename.** `curl -F "file=@report.pdf"` used to
  store the file as `upload-<timestamp>.bin` and throw the part's name away. The form
  part's filename is used unless `?name=` or `X-Filename` says otherwise.
- **A second request on the same upload no longer corrupts it.** Chunks sent in parallel
  each merged their number into the upload row they had read before streaming, so one of
  them was dropped, the server reported a chunk missing that it had on disk, and the
  upload could never finish. The merge now re-reads the row after the last await. And a
  repeated `finish`, which is what a phone sends when it loses the first response, now
  claims the upload with a compare-and-swap: the second call is answered with
  `409 in_progress` or `200 {already:true}`, and one upload commits one file.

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
- **The gate refuses a run with no numbers.** It requires the scale test by name and now
  also requires `files/scale-result.txt` to carry seeded, first_pass_uploaded and
  second_pass_uploaded as numbers. A run that passes its tests but cannot say what the
  scale test measured is refused, and the gate self-test covers the missing and the empty
  case.
- **The emulator evidence run uses the data directory it says it does.** It passed
  `KFILES_DATA` and `KFILES_PORT`, which the server does not read, so it had been running
  against the default directory on the default port.
- **Everything checkable without CI is one command**: `bash scripts/verify-local.sh`,
  nineteen checks in about 70 seconds. It covers typecheck, the server's 46 integration
  tests, the bundle budget, a resuming upload, the accessibility audit on every screen in
  both designs, the design-token contract, keyboard behaviour, table formatting, the
  sign-in limit, and route and setting documentation. `KF_DEEP=1` adds a sweep that
  presses Enter and Space on every control on every screen.
- **The server's integration suite is 48 tests**, run by that command, two of them for
  the parallel-chunk and repeated-finish races above.

## The APK is signed with a real key

- **The release APK is a release build, signed.** `release.yml` runs
  `assembleRelease`, which shrinks with R8, and signs the result with the project's own
  key instead of the Android debug key. The key is not in this repository: four
  repository secrets hold it, the workflow writes the keystore outside the checkout,
  signs, then reads the certificate out of the APK with `apksigner verify --print-certs` and
  fails the job unless its SHA-256 matches `android/signing-key-sha256.txt`. The first
  version of that check used `keytool -printcert -jarfile`, which reads only the old v1 JAR
  signature and would have rejected a correctly signed APK, and it matched the subject name,
  which proves some key called KFiles rather than this key.
- **A build with no keystore still compiles.** `app/build.gradle.kts` reads
  `KF_KEYSTORE_FILE`, `KF_KEYSTORE_PASSWORD`, `KF_KEY_ALIAS` and `KF_KEY_PASSWORD`; with
  none of them set the release variant is unsigned (`app-release-unsigned.apk`) rather
  than a failed build, so a contributor without the key can still run `assembleRelease`.
- **Updates must keep the same signature.** An APK signed with a different key cannot
  install over this one; replacing the key means uninstalling first, which takes the
  app's local database with it. Back the key up outside GitHub.
- **The signed APK is a different app from the debug alphas.** Debug builds carry
  `applicationIdSuffix = ".debug"`, so every alpha so far installed as
  `com.kokofiles.app.debug`. This one is `com.kokofiles.app`. It does not upgrade the debug
  copy, does not inherit its database or its pairing, and can be installed beside it: expect
  a fresh start and one new pairing. Uninstall the debug copy once you are happy.
- **versionCode now rises across every release shape.** It used to be the trailing number,
  which made `0.1.0-alpha.14` into 14 and the first stable `0.1.0` into 1, a downgrade
  Android refuses. It is now `major*10,000,000 + minor*100,000 + patch*1,000 + stage`, with
  the stage ranked alpha, beta, rc, final, so this release is 100114 and `0.1.0` will be
  100999. `scripts/android-version-code-test.sh` checks the ordering and `verify-local.sh`
  runs it.

## Documentation

- **SELF-HOST.md documents all 30 settings** with their defaults, checked against the
  code rather than recalled.
- **It also explains a locked sign-in**: eight failed passwords per address per ten
  minutes, that the right password is refused too, that there is no setting for it, and
  why the reverse proxy must pass `X-Forwarded-For` or one person locks out everybody.
- **API.md covers all 60 routes**, including the public auth-state probe a client asks
  before it paints.
- **The webhook page was run end to end** with its own curl and its own verification
  snippets in Node, Python and shell, which is how the multipart filename bug surfaced. The
  three snippets were then run against a real captured delivery and each rejects a tampered
  body.
- **`bun run dev` builds the client before it starts**, so a fresh clone serves the app on
  the first command instead of a page reading "not built yet".
- **`scripts/lighthouse.sh` sets the variables the server reads.** It used to set
  `KFILES_DATA` and `KFILES_PORT`, so `PORT=9000` left the server on 8787 and the audit ran
  against the default data directory.
- **The container and the documented no-Docker command run the same `--smol` mode the
  bench measures**, and the Dockerfile exposes the passive FTP range the config uses
  (30000-30100) rather than one nothing listens on.
- **README says 48 server tests**, which is what `bun test` prints.

## What was measured locally

```sh
bash scripts/verify-local.sh   # 19 of 19
bun run bench                  # 4 of 5 budgets
```

Measured 2026-12-12 on the machine the release was prepared on, not on a device:

- verify-local: 19 checks, all passing (typecheck, 46 server tests, bundle 49.3 KB js /
  17.0 KB css against the 120 KB budget, resuming upload, a11y on eight screen-and-design
  combinations, token-key parity, keyboard, table formatting, sign-in limit, route and
  setting documentation).
- bench: RSS growth during a 1 GB upload 14.6 MB (budget < 80), dedup saved 8 MB, resume
  resent 1 of 4 chunks, 1 GB download returned 200. Idle RSS 42.9 MB against a 40 MB
  budget, which does not pass and is recorded below rather than rounded away.
- Lighthouse on the sign-in page: 100 / 100 / 100 / 100.
- Keyboard sweep: 57 custom-interactive controls across six screens, every one answers
  Enter or Space.
- Hit targets at 360 px: no control under 44 px on any screen.

## Known and outstanding

- **The CI capture run is owed and unproven.** GitHub Actions has started no job since
  13:30 UTC on 2026-12-12: the guard run 49040800392, the android run 49040800481 and the
  container run 49040800431 on `59b979e` all failed with zero steps, with the annotation
  "The job was not started because recent account payments have failed or your spending
  limit needs to be increased." So the emulator evidence for this release has not been
  produced. It is required and it is not satisfied, so this release cannot be cut until
  Actions runs again and a capture run comes back green with sixteen tests, no skips and
  the scale numbers present.
- **The Docker image is published by the release workflow, and that has not run.** The
  tag builds the existing `Dockerfile`, pushes `ghcr.io/74mdi/kokofiles:0.1.0-alpha.14`
  and `:latest`, then pulls the image back, starts it, waits for the healthcheck and reads
  a file back through it before the job passes. None of that has been exercised: there is
  no Docker on the machine that prepared this release, so the workflow is parsed and
  reviewed rather than run, and no image exists in the registry yet. Until Actions runs,
  `docker pull ghcr.io/74mdi/kokofiles:latest` returns not found.
- **The signed release build has not been produced yet.** There is no Android SDK, JDK 17
  or Gradle on the machine that prepared this release, so the signing path is reviewed and
  parsed, not run. The first proof is the release workflow on the tag: it prints the
  certificate it found and refuses an APK that is unsigned or debug-signed. The release
  variant has been compiled in CI before (the instrumented workflow runs
  `assembleDebug assembleRelease`), but never with this key, and never installed.
- **The Android app has not been run on a physical phone**, and since the billing block it
  has not run on an emulator either.
- The idle RSS budget is still the number it was, and now it is the owner's decision: asked
  about the miss he said he does not mind, so the budget stays at 40 MB and the measurement
  keeps running rather than being rewritten to 45 to match the code. Last measured 41.0 MB
  median of five boots against a runtime floor of 28.4 MB.
