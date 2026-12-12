#!/usr/bin/env bash
# Push through the checks instead of around them.
#
# This exists because of a real mistake: a cherry-pick of one commit out of a
# two-commit branch left main with Kotlin that could not compile, and nothing in the
# push path noticed. A resolution to check the tree next time decays at hour nine, so
# the check lives here.
#
# What it proves, locally and cheaply:
#   1. Nothing is left uncommitted (a fix in a working tree is not a fix).
#   2. The web and server typecheck and build.
#   3. If the push changes anything under android/, the android tree being pushed has
#      already compiled in CI. That is what the green record is for: CI compiles, and
#      `scripts/ci-green.sh record <sha>` writes the android tree hash it compiled.
#      A partial cherry-pick produces a tree hash nothing has ever compiled, and the
#      push stops.
#
# Usage: bash scripts/safe-push.sh [remote-and-refspec, default master:main]
set -u
cd "$(dirname "$0")/.." || exit 1
export PATH="$HOME/.bun/bin:$PATH"

REFSPEC=${1:-master:main}
GREEN_FILE=.git/kfiles-ci-green
KOTLIN_OVERRIDE=${KFILES_ALLOW_UNVERIFIED_KOTLIN:-0}

fail() { echo "safe-push: $*" >&2; exit 1; }

# 1. a clean tree, because work left uncommitted does not travel
if [ -n "$(git status --porcelain)" ]; then
  git status --short >&2
  fail "the working tree has uncommitted changes; commit them first"
fi

# 2. the parts that can be checked here
echo "safe-push: typecheck"
bun run typecheck >/tmp/safe-push-typecheck.log 2>&1 || {
  tail -20 /tmp/safe-push-typecheck.log >&2
  fail "typecheck failed"
}
echo "safe-push: build"
bun run build >/tmp/safe-push-build.log 2>&1 || {
  tail -20 /tmp/safe-push-build.log >&2
  fail "build failed"
}

# 3. Kotlin that CI has not compiled, on the branch that ships
LOCAL_REF=${REFSPEC%%:*}
REMOTE_REF=${REFSPEC##*:}
# A push to any other branch is how Kotlin gets compiled in the first place, so the
# rule only binds the branch people install from.
if [ "$REMOTE_REF" != "main" ]; then
  echo "safe-push: $REMOTE_REF is not main, so the android compile record does not apply"
  echo "safe-push: pushing $REFSPEC"
  git -c credential.helper='!/tmp/gh-cred.sh' push "https://github.com/74mdi/kokofiles.git" "$REFSPEC"
  exit $?
fi
BASE=$(git rev-parse --verify --quiet "refs/remotes/origin/main" || git rev-parse master)
if ! git diff --quiet "$BASE" "$LOCAL_REF" -- android/ ; then
  TREE=$(git rev-parse "$LOCAL_REF:android")
  if ! grep -qx "$TREE" "$GREEN_FILE" 2>/dev/null; then
    echo "safe-push: the android tree being pushed is $TREE" >&2
    echo "safe-push: no CI compile of that exact tree is recorded in $GREEN_FILE" >&2
    [ -s "$GREEN_FILE" ] && sed 's/^/  green: /' "$GREEN_FILE" >&2
    if [ "$KOTLIN_OVERRIDE" != "1" ]; then
      fail "refusing to push Kotlin that has never compiled (run scripts/ci-green.sh record <sha> after a green android.yml run, or set KFILES_ALLOW_UNVERIFIED_KOTLIN=1 for a deliberate exception)"
    fi
    echo "safe-push: pushing anyway, KFILES_ALLOW_UNVERIFIED_KOTLIN=1 was set" >&2
  else
    echo "safe-push: android tree $TREE compiled in CI"
  fi
fi

echo "safe-push: pushing $REFSPEC"
git -c credential.helper='!/tmp/gh-cred.sh' push "https://github.com/74mdi/kokofiles.git" "$REFSPEC"
