# KFiles for Android 0.1.0-alpha.6

Sideload only: this APK is signed with the Android debug key, so it installs on a
phone but is not a Play Store build, and it cannot upgrade a build signed with a
different key. Uninstall the older one first if Android refuses the install.

## What changed since alpha.4

**The Files list only builds the rows you can see.** alpha.4 composed every row of
the folder at once, so a folder of a thousand files meant a thousand composed rows
in memory and a scroll that stuttered. Files is a lazy list now: the heading, the
toolbar, the selection bar, the notice, the pinned cards, the drop zone and each
row are separate items, and Compose keeps only the ones on screen. The card's
hairline is drawn by its rows, so it scrolls with them instead of staying behind.

**A folder tells you when it is showing only part of itself.** The listing used to
return the rows it had and call that the total, so a folder of five thousand files
and a folder of five hundred looked the same to the client. The server now counts
both files and folders and returns those totals, the app carries them through, and
a folder holding more than one page says so on screen: how many items are shown
and how many exist. Nothing is silently missing from the list any more.

**The APK knows which build it is.** versionName and versionCode were constants, so
every alpha reported 0.1.0 to Android and there was no way to tell one from another
in the phone's own app list. Both now come from the tag the release was built from,
so this build says 0.1.0-alpha.6 and installs over an older alpha as an upgrade.

## What to check on your phone, because CI cannot

- Scan the QR from your laptop's Connect screen with the phone's camera. The CI
  emulator has a synthetic camera that cannot decode a real code.
- Cold start on your phone. The emulator's cold start number is not a phone's.
- How the Files list feels with a thousand items in it, now that it is lazy.
- Both designs switched live, and the accent colour you pick reaching both clients.
