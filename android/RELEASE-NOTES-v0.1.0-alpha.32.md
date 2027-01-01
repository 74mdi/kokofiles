# KFiles 0.1.0-alpha.32

The view you chose survives the app being killed, and an update keeps your files.

## What changed

- **The Files view mode is remembered across a cold start.** The list/grid toggle used to live only
  in the activity's saved state, which a force-stop throws away with the task: leave the app on the
  grid, kill it, open it again, and the list came back. The choice is now stored with the design and
  the theme, so what a person picked outlives the process. Rotation behaves as before.
- **A folder card says when it last changed**, in the slot a file card gives its size, instead of the
  word "folder" under a folder glyph. The web client puts the same fact in the same place. A folder
  with no timestamp says nothing rather than "changed".
- **The rail is checked at 120% and 150% text**, not only at 100% and 200%: two more frames, each
  with the same rail-shape and label-fit checks, because a column that fits six names at 200% is not
  automatically the one that fits at 150%.
- **The evidence harness installs the previous release over this build before it ships**, and the
  release workflow now refuses to publish a build that has not been installed over the last release
  on an emulator.

## A correction to alpha.31's notes

alpha.31 said the list's remembered view mode was "still blocked, not proven ... so it is not in
this build". That was wrong about the cause and it is out of date now. The step was measuring a real
defect - the toggle held its value in the activity's saved state, which a killed process loses - and
the step itself was also broken: it pressed the toggle to ask whether the app was already a grid, so
it turned the grid into the list and then waited for a grid that could no longer appear. Both are
fixed here. The mode is stored, the step reads the screen instead of pressing it, and the step has a
control that clears the app's data and requires it to go red.

## What this release proves

- **The view mode survives a cold start, and the check can fail.** The remembered-view step puts the
  app on the grid, kills the process, starts it again and requires the grid back: frame
  `files-view-remembered`, read by eye (two cards across) and confirmed by the dump taken with it
  (`Switch to list` present, no `Name` header). Its control clears the app's data between the kill
  and the start and requires the step to go RED, which it does.
- **Three instrumented tests hold the same contract without an emulator**: a stored grid is what the
  screen starts with; a phone with no stored view mode opens on the list; and the toggle leaves the
  grid in the store, read back through a fresh instance - the only thing a start with no saved state
  can see.
- **An update keeps the pairing and the files.** The run builds v0.1.0-alpha.31's APK from its own
  tag, installs it, pairs it, and installs this build over it with nothing cleared. The new build
  must keep the pairing, keep the files on the list, come up on the list, and log no crash: frames
  `upgrade-before` and `upgrade-first-start`, both read by eye. The two frames are byte-identical -
  two separate captures sixteen seconds apart that came out to the same file, because the screen is
  what must not change across an update - so the identity of the build is checked separately: the
  APK is read back off the device after each install and hashed, and it has to be the file that was
  installed. The versionCode cannot do that job here, because neither build in this workflow stamps
  a version; the run that tried it went red with "14 -> 14", which is why the bytes decide now.
- **The rail at 120% and 150% text**: frames `files-rail-120` and `files-rail-150`, each checked for
  the rail's shape and for every label fitting its column, and both read by eye.
- **The folder card's second line**: the grid frames carry `changed <when>` under a folder's name and
  the file's size under a file's, in the same slot.
- **Nothing else moved.** The phone frames, dark frames, large-text frames, the pair probe, the PDF
  viewer proofs and the text sweep run as they did in alpha.31.

## What the gate measured

The instrumented run printed these lines, and this page carries them as the gate printed them.

```
FRAMES expected=90 missing=0
TEXT SWEEP checked=86 skipped=0 failed=0 unreached=0 not-in-front=0
CAPTURES verified=63 unverified=none
TESTS executed=26 failures=0 errors=0 skipped=0 from 1 result file(s)
REMEMBERED VIEW OK: the list came back as a grid after the app was killed and started
REMEMBERED VIEW CONTROL OK: with the app's data cleared the view came back as the default, so the check can fail
UPGRADE CHECK OK: com.kokofiles.app.debug kept its pairing and its files across an install over the top, came up on the list, and logged no crash
previous release: v0.1.0-alpha.31
PDF MEMORY pages before=126096kB after=107833kB delta=-18263kB (twenty turns of long-doc.pdf)
PDF MEMORY open-close before=107833kB after=140582kB delta=32749kB (three times in and out of the viewer)
PDF WAIT SENTENCE OK: the screen named the file it was opening while it worked
IMAGE SENTENCE OK: an image that decodes into nothing visible says so
RESUME PROOF PASS: the bytes on the server are the bytes that were on the phone
```

Measured commit `19a0f19`, android tree `2084ed87d76a2c29c6ca6e2a590ca608f793df50`, by run
https://github.com/74mdi/kokofiles/actions/runs/53108441812. The tag sits on a commit whose
`android` tree is the same one, which `git rev-parse <tag>:android` shows.

## What is not tested

- **No physical phone.** Every run behind this was on an emulator, on API 34.
- **Nobody has installed this build over alpha.31 on a real phone by hand.** The instrumented run does
  it with the debug build over alpha.31's debug build, and the release workflow does it with the
  previous published APK under the APK it just signed; the hand-on-a-phone step is the one this page
  cannot claim.
- **The dark theme is still captured on Files and Webhooks only**, not on Settings, Shares, Trash,
  Transfers or Backups.
- **A folder's "changed" time is the server's `updated_at`**, so a folder whose contents changed
  without its own row changing can read older than the files inside it.
- **The rail on a real tablet panel** is still not captured; the wide window is an emulator at a
  forced density.
