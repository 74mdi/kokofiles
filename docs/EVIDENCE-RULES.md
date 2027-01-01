# Evidence rules

The rules the emulator harness learned the hard way. Every one of them cost a run, and most
of them cost two. Read this before writing the next helper: the harness decides whether
anything else in this repo is true, and on 2026-12-28 it produced five red runs in a row
while the app underneath it did not change at all.

`scripts/android-emulator-evidence.sh` is the harness. The run ids below are
`gh run view <id>` on this repo.

---

**A measured block is generated, never typed.** alpha.32 published with a block naming a commit whose
android tree was not the tag's: it was true when the notes were written and false by the time the
page appeared, because the tree had moved under the notes. The release job now works the block out
from the tag - `git rev-parse <tag>:android` is the fact - looks up the successful instrumented run
that measured that tree, and refuses to publish when the notes name a different tree. If you find
yourself typing a commit hash into a release note, stop: that value belongs in the job.

**One version series, or a test build blocks a release.** The versionCode has exactly one job: to
be the number Android compares when installing over something. A build under test stamped with
anything from outside the release numbering - a run number, a build counter, a timestamp - sits
above or below the release series, and a phone holding it refuses the next release as a downgrade.
So the instrumented workflow stamps the version the tree will ship, read from `android/version.txt`,
and the name carries the commit instead (`0.1.0-alpha.33+test.abc1234`) because a versionName gates
nothing. Before this, every build under test called itself `0.1.0-alpha.14`, the default in
`build.gradle.kts` when no `-PkfVersion` is passed, so a log or a screenshot named a version that
none of them was - and that is what made a versionCode-based identity check in the upgrade proof
look reasonable right up until it printed `14 -> 14` (53114827795). An identity check wants the
bytes: the upgrade check reads the installed APK back and hashes it.

**A scroll helper never taps.** `scroll_to_label` pressed the control it was looking for, so
every caller that then tapped it was double-tapping: the first tap opened the sheet, the
second could not find the row it had already opened, and the run said "could not open the
storage row" (52408133643, losing `font200-settings-storage`). A helper that scrolls returns
when the thing is on screen and presses nothing: `scroll_until_label`, `scroll_until_desc`.
If a step wants a tap it does the tap itself, on the next line, where the order is visible.

**A marker has to be unique to the screen you think you are on.** A filename is on every
screen that concerns the file: the list row, the facts sheet, the viewer. The list frame was
required to show `photo-of-the-roof-broken.jpg` and it passed on the file's own facts sheet
(52363197535). The image viewer dumps the list behind it, so "More about design-notes.md" is
in the viewer's own dump, and a Back guard believed it was already on the list and pressed no
Back at all (52382618485). What a screen *lacks* is as good a marker as what it has: the
list is the screen with rows, no `Close`, and no `Move to trash`. Assert both directions.

**Before adding a wait, name the other screens that could satisfy it.** A wait passes on the
first screen that carries the words, and the dump it keeps is that screen's. So a requirement
that two screens can satisfy is not a requirement: it is a coin flip that reports a pass. On
2026-12-31 three runs in a row were lost to this one shape. `capture file-pdf-opening "Opening
long-doc.pdf"` waited for a sentence that was over before the first dump (53001577943). The
truncated-image capture waited for `truncated-photo.png`, which is also a row on the list behind
the viewer, so the poll succeeded on the list, the dump kept was the list, and the sentence check
failed against a screen that was never the viewer (53011011785) - while the frame beside it showed
the open viewer with an empty body, which is what a screenshot a moment before the decode fails
looks like. The rule, in the form a person can check a new capture against: write the wait, then
name every screen that could show those words. If the answer is more than one, the wait is wrong.
Ask for something only the intended screen says - the sentence itself, not the filename - and let
the poll run until it says it.

**A frame proves what is drawn, not that it responds.** The desktop client's "Raw error" label
in the Webhooks log was drawn exactly where it belonged, in the right font, under the right
row - and clicking it closed the sheet instead of opening the error, because a bare Text
beside a bare TouchArea left the touch area with no width and the press fell through to the
sheet's scrim. No picture could have caught it: the defect was invisible by construction. So
click every control you photograph and assert the result the click was supposed to produce.
A control that looks right and does nothing is worse than one that looks wrong, because a
reviewer signs it off. Its companion from the same batch: a row that grew to hold the
disclosure printed its line through the next row's title, and that one the frame caught at a
glance. A frame catches what is drawn wrong; a click catches what is drawn right and does not
work, and neither alone is enough. On the phone side the same shape appears as a press that
lands on the wrong element, which is exactly what the Back findings were.

**A check that cannot fail is not a check, and neither is one a good frame cannot pass.** A
run reported `checked=0`, `not-in-front=51` and then `TEST GATE PASSED` with thirty captures
"verified" (52319668603): it could not have failed. Its mirror: `trove-files-grid` was kept
as unverified while being a good picture of the grid, because the capture demanded the name of
the row that had just been tapped and a grid puts that file below the fold (52390851805). Both
turn a picture into a word. Prove every new assertion red on the tree that is missing the fix
before you trust it green.

**Nothing presses Back without looking first.** A Back pressed at the app's root closes the
app, and every step after it runs on the launcher: three steps in 52372999102, the Trove grid
frame in 52382618485. `press_back` dumps, refuses when the app is not in front, presses, then
checks the app is still there and starts it again if the press closed it, saying so.

**A tool that can only produce one answer is not a measurement.** Without ffmpeg the server
answers every thumbnail request 503, so the probe measured the missing tool and the image
cards drew glyphs (52363197535); on the web the same absence produced a grid frame of six
glyphs that reads exactly like a grid that renders nothing (52400098799). The run aborts at
startup when ffmpeg is missing, and the web capture fails when no card holds a thumbnail,
because an empty well and an absent tool are the same picture.

**A capture path you have not validated cannot support a colour claim.** The desktop client
read its pixels big-endian where the format said LSBFirst and spent weeks describing a
monochrome app as having a blue accent. Our frame checks read PNGs with a hand-written
decoder, the same class of code. `android-frame-check.py selftest` builds pictures with known
values through every filter type, decodes them with the same code, and refuses on a mismatch.
Structure, text and geometry survive that bug; colour does not.

**A clone that fails fsck is not a clone to push from.** The whole method here is "the tree
the run measured is the tree that shipped", and a corrupt object breaks that chain quietly, in
the direction of looking fine: on 2026-12-29 a working clone carried two bad objects, the
rebase and push failed, and the fix was a fresh clone whose trees verified identical to the
run's. Run `git fsck --full` before trusting a working tree, and when it reports anything,
throw the clone away rather than repairing it. A clone costs a minute; a commit nobody can
reproduce costs the record.

**Every frame the run promises is asserted by name.** A step that silently does nothing
shrinks the evidence while every counter stays at zero: 52329588824 came back green with two
of its four selection frames missing. `EXPECTED_FRAMES` is the list, and a missing frame is a
red run.

**Order the steps so every assertion is downstream of everything it depends on.** A check
placed above the thing it checks reports a finding about the product (52372999102).

**The app has to be in front before a press, a scroll or a capture, and the dump is the
authority.** `dumpsys window` opens with the last ANR's focus lines and lags the screen; a
uiautomator dump names the package it came from. A step that scrolls whatever is in front is
not a finding about the app: `scroll_until_*` say "the app was not in front while looking
for …" and hand that sentence back to the caller.

**A run that measured nothing is red.** `checked=0` is a failure, not a pass, and a sweep
step that cannot reach its screen fails the run with a sentence naming it rather than
counting zero.
**A threshold is a claim too, so measure it against a frame that must fail.** The viewer's
drawn check counted distinct colours in the region where the photo should be and asked for at
least 40. Run 52441205867's failed viewer measured 42: a blank screen passing a check written
to catch blank screens, by one colour. The drawn frame of the same screen measured 776. The
number now comes from those two frames instead of a round figure, and the selftest builds a
flat picture and a gradient and proves the counter separates them before any run uses it.

**The app tree is not the whole evidence: the harness is part of what a run measured.** The
release page names the run that measured the tree it ships, and until now it looked for a run
whose `android` tree matched. But the frames are taken by the android harness, and that changes
without the app changing: on 2026-01-01 three commits - the alpha.32 landing, the dark-theme
branch and main - all carried android tree `688ab612` while their harnesses were three different
hashes. A page pointing at the first of them would have claimed the dark frames as measured by a
run that never took one. The lookup now requires the `android` tree and a harness fingerprint to
match, and the page prints the fingerprint.

**The harness is named, not "all of `scripts/`".** The first version of that check hashed the
whole `scripts` tree, and it was wrong in the other direction: a desktop commit touching
`scripts/desktop-probe.sh` moved the tree and invalidated an android run that never read it, so
the only ways out would have been a pointless re-run or a page that refuses to publish. The
fingerprint covers `scripts/android-*`, `scripts/nav-parity.py` (the evidence script calls it)
and `.github/workflows/android-instrumented.yml`: the files that decide what a frame is and what
is asked of it.
