# KFiles for Android 0.1.0-alpha.8

Sideload only: this APK is signed with the Android debug key, so it installs on a
phone but is not a Play Store build, and it cannot upgrade a build signed with a
different key. It reports itself as 0.1.0-alpha.8, versionCode 8.

## What changed since alpha.6

**The Files list only builds the rows you can see.** alpha.6 composed every row of the
folder at once, so a thousand files meant a thousand composed rows. Files is a lazy
list now: the heading, the toolbar, the selection bar, the notice, the pinned cards,
the drop zone and each row are separate items, and Compose keeps only what is on
screen. Measured with the same harness before and after, over 1,000 files: memory
297 MB down to 84.7 MB, frame time at the median 550 ms down to 200 ms. The 60 fps
target is not something the test emulator can show either way, because it draws
through a software GPU, so treat the frame time as improved rather than proven.

**A folder tells you when it is showing only part of itself.** The listing used to
return the rows it had and call that the total, so a folder of five thousand files
and a folder of five hundred looked the same. The server counts files and folders and
returns both totals, the app carries them, and a folder holding more than one page
says so on screen: how many items are shown and how many exist.

**The app has the grid the site had, and both now show folders in it.** A toggle in
the toolbar switches Files between the list and a grid of two cards across, folders
first, each card a 4:3 tile with the file's thumbnail or its glyph. Copying the site's
grid found two defects in it, both fixed on both clients: the site's grid dropped
folders entirely, and the site redrew the whole page under itself on every refresh, so
a toggle, a sort or a search left two copies of the page and a drop uploaded the same
files twice.

**Files shared from another app land in KFiles.** The site's drop zone says drop files
here because a browser can be dragged onto; a phone cannot, so the app's zone says Tap
to upload and adds what a phone can do: anything with a share sheet, Gallery, Files,
Drive, can send a file to KFiles, which uploads it to the root folder and opens Files
so you can see it arrived.

**The details and the share rows match the site.** Tapping a file opens a sheet with
Size, Type, Path, Created, Modified and sha256, with both times absolute, the same six
rows the site shows; it used to show four, with a relative time where the site has
absolute. A share link's row now says when it expires and how many times it has been
downloaded, which the site showed and the app did not. And the site printed any link
expiring in the future as "just now left", which is fixed too.

**Smaller things.** The grid card is one surface with a hairline edge instead of a grey
panel with a white strip under it; the view toggle is framed like the button beside it;
sizes print the way the site prints them; a thumbnail that fails to load falls back to
the file glyph instead of a broken-image mark.

## What to check on your phone, because CI cannot

- Scan the QR from your laptop's Connect screen with the phone's camera. The CI
  emulator has a synthetic camera that cannot decode a real code.
- How the Files list feels with a thousand items in it.
- Both designs switched live, and the accent colour you pick reaching both clients.
- Share a photo from the gallery to KFiles and check it lands where you expect.
