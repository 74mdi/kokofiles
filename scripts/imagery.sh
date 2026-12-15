#!/bin/sh
# Composes the screens the docs use from the real client captures in
# screens-raw/ (see scripts/capture-screens.mjs). One hairline per
# panel, no shadow, no browser chrome, the app's own background.
#
#   sh scripts/imagery.sh                 # screens-raw/ -> docs/screens/
#   SCREENS=elsewhere sh scripts/imagery.sh
set -e
cd "$(dirname "$0")/.."
S=${SCREENS:-screens-raw}
O=docs/screens
LINE='#E7E5E4'
mkdir -p "$O" /tmp/kf-imagery

panel() { magick "$1" -resize "$2" -bordercolor "$LINE" -border 1 "$3"; }

# readme-hero.png, release.png and social.png are not made here: they are composed
# from the app's own mark, type and hairlines around these captures. Composing a
# hero here would overwrite it on the next run.

panel "$S/files-ink.png" 1400x "$O/files-ink.png"
panel "$S/files-ink-dark.png" 1400x "$O/files-ink-dark.png"
panel "$S/files-trove.png" 1400x "$O/files-trove.png"
panel "$S/files-mobile-ink.png" 330x "$O/files-mobile-ink.png"
panel "$S/files-mobile-trove.png" 330x "$O/files-mobile-trove.png"
panel "$S/shares.png" 1400x "$O/shares.png"
panel "$S/settings.png" 1400x "$O/settings.png"
panel "$S/trash.png" 1400x "$O/trash.png"

ls -la "$O"
