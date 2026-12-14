#!/bin/sh
# Composes the README hero and the release-page screens from the real client
# captures in screens-raw/ (see scripts/capture-screens.mjs). One hairline per
# panel, no shadow, no browser chrome, the app's own background.
#
#   sh scripts/imagery.sh                 # screens-raw/ -> docs/screens/
#   SCREENS=elsewhere sh scripts/imagery.sh
set -e
cd "$(dirname "$0")/.."
S=${SCREENS:-screens-raw}
O=docs/screens
BG='#FAFAF9'; LINE='#E7E5E4'
mkdir -p "$O" /tmp/kf-imagery

panel() { magick "$1" -resize "$2" -bordercolor "$LINE" -border 1 "$3"; }

# hero: the desktop Files screen beside the phone layout, both real captures
panel "$S/files-ink.png" 1400x /tmp/kf-imagery/desk.png
panel "$S/files-mobile-ink.png" 300x /tmp/kf-imagery/phone.png
magick -size 48x48 xc:none /tmp/kf-imagery/gap.png
magick /tmp/kf-imagery/desk.png /tmp/kf-imagery/gap.png /tmp/kf-imagery/phone.png \
  -background "$BG" -gravity center +append -bordercolor "$BG" -border 44 "$O/readme-hero.png"

panel "$S/files-ink.png" 1400x "$O/files-ink.png"
panel "$S/files-ink-dark.png" 1400x "$O/files-ink-dark.png"
panel "$S/files-trove.png" 1400x "$O/files-trove.png"
panel "$S/files-mobile-ink.png" 330x "$O/files-mobile-ink.png"
panel "$S/files-mobile-trove.png" 330x "$O/files-mobile-trove.png"
panel "$S/shares.png" 1400x "$O/shares.png"
panel "$S/settings.png" 1400x "$O/settings.png"
panel "$S/trash.png" 1400x "$O/trash.png"

ls -la "$O"
