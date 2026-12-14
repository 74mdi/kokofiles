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

# Committing straight onto main is how work lands under someone else's tip without
# anyone deciding it. Three streams build here, and a local main is a stale copy of a
# branch that has moved; a commit made on it is invisible until it is pushed at the
# wrong ref. The topic branch comes first, then the commit.
#
# Hooks cannot enforce this everywhere - this sandbox sets core.hookspath=/dev/null,
# which beats the repository config - so the guard lives in the script every commit is
# supposed to go through, and .githooks/pre-commit repeats it for clones where hooks run.
branch=$(git rev-parse --abbrev-ref HEAD)
if [ "$branch" = "main" ] || [ "$branch" = "master" ] || [ "$branch" = "HEAD" ]; then
  if [ "${KFILES_ALLOW_COMMIT_ON_MAIN:-0}" != "1" ]; then
    echo "safe-commit: you are on $branch. Make the topic branch first:" >&2
    echo "safe-commit:   git checkout -b <topic> origin/main" >&2
    echo "safe-commit: then stage and commit there. Set KFILES_ALLOW_COMMIT_ON_MAIN=1 for a deliberate exception." >&2
    exit 5
  fi
  echo "safe-commit: committing on $branch because KFILES_ALLOW_COMMIT_ON_MAIN=1" >&2
fi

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
