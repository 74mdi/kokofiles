# KFiles 0.1.0-alpha.33

The dark theme now covers every screen the app has, and the build that runs the tests carries the
same version as the build that ships.

## What changed

- **The dark theme on the four screens it had never been photographed on.** "The app has a dark
  theme" had been measured on Files and Webhooks, two screens out of six. Shares, Trash, Settings and
  the Backups page had never been looked at in it, and a screen that stays light in a dark theme is a
  white flash in a dark room. Each of the four is now captured with the theme switched on, and each
  gets the same mean-luma check the first two get: the frame has to be dark, not merely present. All
  four are in the expected-frame list, so a run that stops producing one goes red instead of quieter.
- **The build under test is stamped with the version the tree will actually ship.** Every build the
  instrumented workflow produced used to call itself `0.1.0-alpha.14`, the default when no version is
  passed, so a log, a screenshot and a run summary named a version none of them was, and the upgrade
  check's attempt to compare versionCodes read `14 -> 14`. Both builds now read `android/version.txt`
  and carry that version and its code; the test build's name adds the commit, because the name does
  not gate installation. The number has one job, which is to be the number Android compares, so it is
  the release's number and not a run number: a phone holding a test build would otherwise be left
  unable to install the next release as a downgrade.
- **The release page's "what measured this" line is worked out from the tag, not typed.** The release
  job reads the tag's own `android` tree, finds the successful instrumented run that measured that
  tree, and writes the commit, the tree and the run link into the page. It refuses to publish if the
  notes name a different tree than the tag's, or if no green run measured the tag's tree at all.
  alpha.32's page carried a hand-written block naming a commit whose `android` tree was not the tag's:
  true when it was written, false by the time it published. The run also has to have measured the
  same harness as the tag - the android scripts and the instrumented workflow - because the frames
  come from there, and that changes without the app changing: on the day of this release three
  commits shared one `android` tree while their harnesses were three different hashes.
- **The release workflow refuses a tag that disagrees with `android/version.txt`**, so a release
  cannot go out under a version the build does not call itself.
- **The darkness check those frames are judged by now has a test that can fail.** The frame check
  had proofs for its bars and variety modes and none for darkness, so six frames were judged by a
  mode nothing had ever seen say no. A real dark frame is now a fixture next to the light one, and
  the test requires the dark screen to pass the dark check and fail the light one and the light
  screen to do the opposite. Making the check answer "dark" to everything turns it red.
- **The APK fingerprint check has a control run** that has to go red on a deliberately wrong
  fingerprint, so a passing check means the comparison happened rather than that nothing was
  compared.

## What this release proves

- **The dark theme on six screens.** Frames `files-dark`, `webhooks-dark`, `shares-dark`,
  `trash-dark`, `settings-dark` and `backups-dark`, each read by eye and each measured for darkness,
  plus `files-light-restored`, which puts the theme back to System and requires a light screen.
- **An update keeps the pairing and the files**, over the APK of the release named at the foot of this
  page: the previous release's published APK is installed on the emulator, this build is installed
  over it with nothing cleared, and the pairing, the files, the first-start screen and the crash
  buffer all have to survive. The identity of each build is checked by hashing the APK read back off
  the device, not by a versionCode.
- **Everything alpha.32 proved still runs**: the remembered view mode and its control that clears the
  app's data and requires the step to go red, the rail at 120%, 150% and 200% text, the 1000-file
  scroll numbers, the pair probe, the PDF and image proofs, the text sweep over every screen, and the
  instrumented tests.

The numbers this run printed are in the run summary the release page links to, not copied onto this
page.

## What is not tested

- **No physical phone.** Every run behind this was on an emulator, on API 34.
- **The dark theme is captured on the six screens, and nothing else.** The file preview, the PDF
  viewer, the image viewer and the dialogs are not photographed in it, and it is not compared against
  Android's own force-dark.
- **Nobody has installed this build over alpha.32 on a real phone by hand.** The instrumented run does
  it with the debug build over alpha.32's debug build, and the release workflow does it with the
  published APK under the APK it just signed; the by-hand step is the one this page cannot claim.
- **The rail on a real tablet panel** is still not captured; the wide window is an emulator at a
  forced density.
- **A folder's "changed" time is the server's `updated_at`**, so a folder whose contents changed
  without its own row changing can read older than the files inside it.
