#!/usr/bin/env bash
# Commit with a guard: the message has to match what is staged.
#
# A commit whose message claims a change the commit does not contain is the one
# commit problem that cannot be fixed by adding another commit, so this refuses
# to write one. Name the files the message is about; if any of them is not
# staged, nothing is committed.
#
#   scripts/safe-commit.sh "Android: the flat bar" android/app/src/main/java/.../App.kt
set -euo pipefail

if [ $# -lt 2 ]; then
  echo "usage: safe-commit.sh \"message\" path [path ...]" >&2
  exit 2
fi

msg=$1
shift

staged=$(git diff --cached --name-only)
if [ -z "$staged" ]; then
  echo "safe-commit: nothing is staged" >&2
  exit 3
fi

missing=""
for path in "$@"; do
  if ! printf '%s\n' "$staged" | grep -qxF -- "$path"; then
    missing="$missing $path"
  fi
done

if [ -n "$missing" ]; then
  echo "safe-commit: the message is about these paths, which are not staged:$missing" >&2
  echo "safe-commit: staged files are:" >&2
  printf '%s\n' "$staged" >&2
  exit 4
fi

git commit -m "$msg"
