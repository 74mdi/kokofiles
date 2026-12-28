# KFiles 0.1.0-alpha.22

A text file of any size opens now, and the viewer says how much of it you are looking at.

## What changed

- **A big text file opens.** alpha.21 did not merely show a big file slowly: it hung on it.
  A 5 MB log sat on `Loading the file...` and never finished, in two runs in a row (52260693545
  and 52270283525, both frames kept), because the whole file was read and every character laid
  out at once. The viewer now reads the first 256 KB, at most 2000 lines, cuts at a character
  boundary so half a character is never drawn, and puts
  `Showing the first 256 KB of 5.0 MB. Download the file to see all of it.` above the text,
  because a limit with no next step is a dead end.
- **An empty file says it is empty.** It used to draw nothing at all, which reads as a
  load that failed.

## What the gate measured

- `TEXT SWEEP checked=55 skipped=0 failed=0 unreached=0 not-in-front=0`
- `CAPTURES verified=34`
- `TEST GATE PASSED`, 19 tests, 0 failed.
- Run: https://github.com/74mdi/kokofiles/actions/runs/52338776293

Both new steps were red before the fix and are green after it. On the code that shipped
alpha.21 the 5 MB log opened and stayed on `Loading the file...`, and the empty file opened
as a blank screen; those two frames are kept beside this run's.

## Also fixed in the gate

The evidence harness read the foreground from the top of a `dumpsys window` dump, and that
dump opens with the last ANR's own focus lines. One launcher ANR was enough to make every
later check read the launcher: run 52258916119 came back with `checked=0 not-in-front=51`
and a sweep failure while its own frames were the app's Files screen. It now reads only the
live section, `scripts/android-focus-parse-test.sh` proves the reader says both yes and no
against three dumps whose answer is known, and a capture whose screen showed the right words
while the app was behind another window is kept as unverified and named instead of counting
as a verified capture.

## What is not tested

- **Pinch zoom has still not been pinched on a phone.** The gesture is in the build and
  the emulator capture shows the fitted image.
- **No PDF, video or audio preview.** Those files still open the facts sheet.
- **The cut lands where the size says, not where a line ends.** A 256 KB read of a file
  whose lines are longer than that will stop mid-line, with the notice above it.
- **The dark theme was not captured in this run.**
- **Six screens are unverified in this build, and the reason matters.** A file's facts sheet,
  the text viewer, the grid view, the folder trail and their two Trove equivalents were
  verified at alpha.21. The steps that verify them then stopped producing frames without
  saying anything - they were written as a tap with no else, so a missed tap skipped the
  whole block and no counter moved - and this build changes the code behind all six (the
  Files list gained the pinned selection bar, the text viewer gained the size notice). They
  are not claimed here. The steps are restored in this build's tooling, and the run that
  follows it re-verifies them.
- **The cut is by size, not by line.** A file whose lines are longer than 256 KB stops
  mid-line, with the notice above it saying so.
