#!/usr/bin/env bash
# Record the android tree that a green CI compile covered.
#
#   scripts/ci-green.sh record <sha>   # after android.yml came back green for <sha>
#   scripts/ci-green.sh list
#
# safe-push.sh and the guard job on GitHub both refuse an android tree that is not in
# this record, which is what stops a partial cherry-pick from putting Kotlin on main
# that has never compiled. The record is a file in the repo so that it is visible and
# reviewable, and so that the server-side check reads the same list the local one does.
set -u
cd "$(dirname "$0")/.." || exit 1
FILE=ci/android-green-trees.txt

case "${1:-list}" in
  record)
    sha=${2:-}
    [ -n "$sha" ] || { echo "usage: scripts/ci-green.sh record <sha>" >&2; exit 1; }
    tree=$(git rev-parse "$sha:android" 2>/dev/null) || { echo "no such commit or no android/ in it: $sha" >&2; exit 1; }
    grep -qx "$tree" "$FILE" 2>/dev/null || echo "$tree" >> "$FILE"
    echo "recorded android tree $tree (from $sha)"
    ;;
  list)
    [ -s "$FILE" ] && cat "$FILE" || echo "no green android trees recorded yet"
    ;;
  *)
    echo "usage: scripts/ci-green.sh [record <sha>|list]" >&2
    exit 1
    ;;
esac
