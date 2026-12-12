# KFiles 0.1.0-alpha.11 (Android, debug)

What changed since alpha.10.

## Camera backup

Tap "Back up now" and the screen answers. While the run is going it says
"Backing up now". If Wi-Fi only is on and the phone is on mobile data it says
"Queued, waiting to start" instead of pretending to work. When the run finishes,
the counts and the last-run line update where they are, without leaving the
screen and coming back. Before this, the line was written once when the screen
opened, so a run you started and watched showed nothing at all.

The paragraph under the counts is two sentences now: photos are compared by
content, so a photo is skipped only when the server already holds those exact
bytes, and two photos with the same name are both backed up. The longer
explanation of what older builds did lives here rather than on a screen you will
look at every day.

## Since alpha.10, for the record

Photos an older build passed over are picked up on the next run without you doing
anything. That is what content comparison gives you: alpha.9 and earlier decided
what to skip by name and by a saved date, so a photo could be passed over and
never looked at again. The mark only moves after a pass that finished cleanly now,
and a failed upload is counted and shown instead of being swallowed.
