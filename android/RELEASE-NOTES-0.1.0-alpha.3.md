# KFiles 0.1.0-alpha.3

This build is for sideloading only. It carries the Android debug key, so it is not
a Play Store artefact. Everything below is in this one APK.

## The Android app now has two real designs

Both are switchable in the app's own Settings, live, and both are complete on
every screen.

**Ink** is the editorial one. Files is a table: a mono "home server - connected"
line where Trove has its card, NAME / TYPE / MODIFIED labels over a full-weight
rule, a count line carrying New folder and Upload, then single-line 44 dp rows
with the type in the mono column and a hairline between rows. Shares is a
NAME / LINK table, Backups is a SETTING / STATE table.

**Trove** is the card one: status card with Connected, All files header with
Upload and + New, folder outlines, two-line rows, type badges on files, a card
for camera backup.

Same screen, two designs, measured on the same 1080x2400 captures: Files RMSE
38.0, Shares 15.4, Backups 21.8, Settings 29.1. Before this pass the same screens
measured 7 to 9, which is one layout in two typefaces.

## Screens

All seven are reachable and captured in both designs: Files, Shares, Backups,
Settings, plus Webhooks, Trash and Connect phone from Settings. Back from one of
those three returns to Settings instead of closing the app.

Empty states exist where a list can be empty: Files, Shares, Webhooks (with the
one action that creates a token, and the token is shown once) and Trash (with the
server's own retention line). Files' empty state states the fact and offers the
upload.

Buttons take the token radius; the last capsule in the app, Pair this phone, is
gone. The folder glyph is drawn, so no multi-megabyte icon pack.

## Since alpha.2

- the token port to Compose finished: every Material role pinned, nothing purple
- nav reads Files / Shares / Backups / Settings, and Webhooks, Trash and Connect
  are reachable from Settings
- the three defects from the capture pass: the chip for the design in use is the
  filled one, the Backups screen is titled Backups, Shares explains an empty list
- the Settings screen no longer clips its last row, and nothing solid sits on the
  scroll fold

## Known and measured honestly

- The APK is debug-signed. Install with `adb install -r app-debug.apk`.
- Cold start and frame rate cannot be measured on the CI emulator, which is
  software rendered. Do not read those numbers from CI as device numbers.
- Memory on that emulator: PSS 76.7 MB, RSS 146.7 MB. That is not comparable to a
  desktop budget.
