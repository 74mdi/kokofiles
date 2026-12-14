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
GREEN_FILE=ci/android-green-trees.txt
KOTLIN_OVERRIDE=${KFILES_ALLOW_UNVERIFIED_KOTLIN:-0}

fail() { echo "safe-push: $*" >&2; exit 1; }

# Whether this is the installed guard or a one-off run matters: the hook is what
# catches the mistake when nobody is thinking about it.
HOOKS_PATH=$(git config --get core.hooksPath || true)
# This sandbox sets GIT_CONFIG_PARAMETERS with core.hookspath=/dev/null, which beats
# the repository's own config: no hook can run here at all. Say that plainly rather
# than implying a guard that cannot fire.
if printf '%s' "${GIT_CONFIG_PARAMETERS:-}" | grep -q 'core.hookspath.*dev/null'; then
  echo "safe-push: this environment disables git hooks (core.hookspath=/dev/null), so the pre-push hook cannot fire" >&2
  echo "safe-push: the checks below still run because you invoked this script; make that the only way you push" >&2
fi
if [ "${KFILES_PRE_PUSH_HOOK:-0}" = "1" ]; then
  echo "safe-push: running from the pre-push hook" >&2
elif [ "$HOOKS_PATH" != ".githooks" ]; then
  echo "safe-push: WARNING this is a by-hand run and the pre-push hook is NOT installed" >&2
  echo "safe-push: WARNING run scripts/install-hooks.sh, or pushes will not be guarded" >&2
else
  echo "safe-push: running by hand, hook installed at $HOOKS_PATH" >&2
fi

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
BASE=$(git rev-parse --verify --quiet "refs/remotes/origin/main" \
    || git rev-parse --verify --quiet refs/heads/main \
    || fail "cannot find origin/main or a local main to diff against")
# Say out loud where the branch being pushed stands relative to origin/main. A local
# main that drifted ahead of origin while commits went out to a side branch is how a
# commit ends up on a branch nobody chose, and one printed line catches it.
LOCAL_MAIN=$(git rev-parse --verify --quiet refs/heads/main || echo "none")
echo "safe-push: origin/main $BASE"
echo "safe-push: local main  $LOCAL_MAIN"
if [ "$LOCAL_MAIN" = "$BASE" ]; then
  echo "safe-push: local main and origin/main are the same commit"
else
  echo "safe-push: local main is NOT origin/main; this push sends $LOCAL_REF, not local main"
fi
if ! git diff --quiet "$BASE" "$LOCAL_REF" -- android/ ; then
  # --verify, because a local branch that does not exist makes rev-parse echo the
  # argument back: "master:android" then reads as a tree hash and the guard refuses a
  # tree that is recorded, or worse, compares against a string nothing will ever match.
  TREE=$(git rev-parse --verify --quiet "$LOCAL_REF:android") \
    || fail "the local branch $LOCAL_REF does not exist, so there is no android tree to check"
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
