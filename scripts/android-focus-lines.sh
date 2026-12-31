#!/usr/bin/env bash
# What a `dumpsys window` dump says about the live screen.
#
# The dump opens with a "WINDOW MANAGER LAST ANR" section that repeats mCurrentFocus and
# mFocusedApp as they were at the moment of the last ANR. Reading focus from there made the
# launcher the answer for the rest of the run: on 2026-12-28 an ANR at 08:55:53 was followed
# by 51 "the app is not in front" verdicts while every frame in that run was the app's own
# screen (run 52258916119, 1-files.png, 08:47). A false "not in front" is not the safe
# direction: it reddens a good run, and it teaches everyone to ignore the sentence.
#
# Only the live section decides. Everything from the LAST ANR header to the next
# WINDOW MANAGER header is history and is dropped before anything is read.
#
#   android-focus-lines.sh            the live mCurrentFocus and mFocusedApp lines
#   android-focus-lines.sh section    the whole live section, for anything else in it
mode=${1:-focus}
live() {
  # The header is matched with its indentation allowed for. On 2026-12-31 the ANR block's
  # header came back indented, so `^WINDOW MANAGER LAST ANR` never matched, the history was
  # never dropped, and its launcher focus lines stayed in the live section: all 58 captures
  # in run 52969240519 reported "the app is not in front" and relaunched a perfectly healthy
  # app, which cost five seconds each, lost the one transient sentence in the batch, and left
  # the job at 64 of its 65 minutes.
  awk '
    /^[[:space:]]*WINDOW MANAGER LAST ANR/ { history = 1; next }
    history && /^[[:space:]]*WINDOW MANAGER/ { history = 0 }
    !history { print }
  '
}
if [ "$mode" = "section" ]; then
  live
else
  live | grep -E "mCurrentFocus|mFocusedApp"
fi
