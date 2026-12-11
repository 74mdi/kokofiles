# KFiles for Android 0.1.0-alpha.4

Sideload only: this APK is signed with the Android debug key, so it installs on a
phone but is not a Play Store build, and it cannot upgrade a build signed with a
different key. Uninstall the older one first if Android refuses the install.

## What changed since alpha.3

**The app looks like the mobile site now, screen for screen.** Files, Shares,
Trash, Webhooks, Connect and Settings are all built from the same primitives the
site's stylesheet defines: a 34dp button, a 34dp input, a hairline card with its
radius, a 44dp row inside it, the mono caps label, the dashed upload zone. Both
designs, Ink and Trove. The measurements against the site at the phone's own
1080x2400 are in the release evidence, not in this note.

**The four Settings controls the app was missing are real.** Neutral scale (Zinc,
Stone, Neutral, Slate), Accent (eight presets or a hex value), Density and Motion.
Density was a control that did nothing on the site as well: it is now wired on
both clients, one row height and one row padding per mode. Scale and accent are
generated from the server's design tokens, so the app has no second copy of the
palette to drift.

**The app has motion.** Rows stagger in at 25ms a step, screens cross-fade with a
short slide, and the selection bar slides in. Motion follows the phone's own
animation setting by default and the Motion row turns it off.

**Thumbnails.** Files rows show the server's thumbnail for a file that has one,
through the authenticated thumb route, and fall back to the file glyph.

**QR pairing.** Connect now has Scan QR: CameraX preview, zxing decode, camera
permission with its reason on screen, and a message that says which failure it was
if the camera is missing, refused, or finds no code in 25 seconds. The decoded
code goes into the same pairing call the typed field uses.

**Webhooks is a real screen.** Inbound tokens with their on/off state, the curl the
server itself hands back, the hit log, the enable toggle and delete; outbound
endpoints with Test, the delivery log and delete; both create flows.

## What to check on your phone, because CI cannot

- Scan the QR from your laptop's Connect screen with the phone's camera. The CI
  emulator has a synthetic camera that cannot decode a real code.
- Cold start on your phone. The emulator's cold start number is not a phone's.
- How the Files list feels with a thousand items in it.
- Both designs switched live, and the accent colour you pick reaching both clients.
