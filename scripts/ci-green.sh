#!/usr/bin/env bash
# Record the android tree that a green CI compile covered.
#
#   scripts/ci-green.sh check <sha>               # read-only: print what GitHub says, write nothing
#   scripts/ci-green.sh record <sha>              # verifies the android workflow went green
#   scripts/ci-green.sh record <sha> --assume-green  # records a hand check, and says so
#   scripts/ci-green.sh list
#
# safe-push.sh and the guard job on GitHub both refuse an android tree that is not in
# this record, which is what stops a partial cherry-pick from putting Kotlin on main
# that has never compiled. The record is a file in the repo so that it is visible and
# reviewable, and so that the server-side check reads the same list the local one does.
#
# The record is only worth anything if something checked it. `record` asks GitHub for the
# check runs on that commit and refuses unless the android workflow concluded success, so a
# green in this file means a green someone can point at. Without a token, or when the API
# cannot be reached, it refuses rather than guessing: a wrong green is the most expensive
# mistake this repository can make. --assume-green is the deliberate exception, and it leaves
# a line in the file saying the check was asserted by hand rather than verified.
set -u
cd "$(dirname "$0")/.." || exit 1
FILE=ci/android-green-trees.txt

usage() {
  echo "usage: scripts/ci-green.sh [record <sha> [--assume-green]|list]" >&2
  exit 1
}

# 0 = verified green, 1 = a run exists and it did not pass, 2 = could not check.
verify_ci() {
  local sha=$1 token=${GITHUB_TOKEN:-${GH_TOKEN:-}} repo url body
  repo=$(git remote get-url origin 2>/dev/null | sed -e 's#^git@github.com:##' -e 's#^https://github.com/##' -e 's#\.git$##')
  [ -n "$repo" ] || { echo "ci-green: no origin remote to ask" >&2; return 2; }
  if [ -z "$token" ]; then
    echo "ci-green: no GITHUB_TOKEN or GH_TOKEN, so the android workflow cannot be checked" >&2
    return 2
  fi
  url="https://api.github.com/repos/$repo/commits/$sha/check-runs?per_page=100"
  if ! body=$(curl -sS --max-time 20 -H "authorization: Bearer $token" \
      -H "accept: application/vnd.github+json" "$url" 2>/dev/null); then
    echo "ci-green: could not reach the GitHub API" >&2
    return 2
  fi
  case "$body" in
    *'"check_runs"'*) ;;
    *) echo "ci-green: the GitHub API did not answer with check runs: $(printf %s "$body" | head -c 200)" >&2; return 2 ;;
  esac
  # Any android workflow run that concluded success counts; a failing or pending one is a no.
  # The match is on the job's own name too: a check run is named after the job, and this
  # workflow's job is "emulator run and smoke tests", which contains neither "android" nor
  # the workflow's name. Matching only "android" made a green run invisible, and the way
  # out of that was --assume-green, which writes a record that says by hand what a check
  # could have said. Found on 2026-12-15 when a green dispatch on 43fdefd was reported as
  # "no successful android check run".
  if printf '%s' "$body" | jq -e '[.check_runs[] | select((.name | ascii_downcase) | (contains("android") or contains("emulator"))) | .conclusion] | any(. == "success")' >/dev/null 2>&1; then
    return 0
  fi
  # A workflow_dispatch run does not always attach its checks to the commit the way the
  # endpoint above reads them, and the way out of that used to be --assume-green, which
  # writes a record saying by hand what a check could have said. So ask the workflow runs
  # API as well, and keep the run id: the record then names what it accepted and why.
  # Found on 2026-12-15 with a green dispatch on c7d1f04 reported as "no successful
  # android check run".
  url="https://api.github.com/repos/$repo/actions/workflows/android.yml/runs?head_sha=$sha&per_page=50"
  if body=$(curl -sS --max-time 20 -H "authorization: Bearer $token" \
      -H "accept: application/vnd.github+json" "$url" 2>/dev/null); then
    RUN_ID=$(printf '%s' "$body" | jq -r '[.workflow_runs[] | select(.conclusion == "success")] | first | .id // empty' 2>/dev/null)
    if [ -n "$RUN_ID" ]; then
      echo "ci-green: accepted android.yml run $RUN_ID, which concluded success on $sha" >&2
      return 0
    fi
  fi
  echo "ci-green: no successful android check run and no successful android.yml run on $sha" >&2
  return 1
}

case "${1:-list}" in
  # The same question `record` asks, with nothing written and no token required: the check-runs
  # API answers unauthenticated on a public repository at 60 requests an hour, which is more
  # than a guard needs. This is how the success path is exercised against a real green.
  check)
    sha=${2:-}
    [ -n "$sha" ] || usage
    full=$(git rev-parse "$sha" 2>/dev/null) || { echo "ci-green: no such commit: $sha" >&2; exit 2; }
    repo=$(git remote get-url origin 2>/dev/null | sed -e 's#^git@github.com:##' -e 's#^https://github.com/##' -e 's#\.git$##')
    [ -n "$repo" ] || { echo "ci-green: no origin remote to ask" >&2; exit 2; }
    auth=()
    [ -n "${GITHUB_TOKEN:-${GH_TOKEN:-}}" ] && auth=(-H "authorization: Bearer ${GITHUB_TOKEN:-$GH_TOKEN}")
    if ! body=$(curl -sS --max-time 20 "${auth[@]}" -H "accept: application/vnd.github+json" \
        "https://api.github.com/repos/$repo/commits/$full/check-runs?per_page=100" 2>&1); then
      echo "ci-green: could not reach the GitHub API: $body" >&2
      exit 2
    fi
    if ! printf '%s' "$body" | jq -e '.check_runs' >/dev/null 2>&1; then
      echo "ci-green: the API did not answer with check runs: $(printf %s "$body" | head -c 300)" >&2
      exit 2
    fi
    printf '%s' "$body" | jq -r '.check_runs[] | select((.name | ascii_downcase) | (contains("android") or contains("emulator"))) | "  \(.name): \(.status)/\(.conclusion // "none")"'
    if printf '%s' "$body" | jq -e '[.check_runs[] | select((.name | ascii_downcase) | (contains("android") or contains("emulator"))) | .conclusion] | any(. == "success")' >/dev/null 2>&1; then
      echo "ci-green: $full has a successful android check run"
      exit 0
    fi
    echo "ci-green: $full has no successful android check run" >&2
    exit 1
    ;;
  record)
    sha=${2:-}
    assume=${3:-}
    [ -n "$sha" ] || usage
    # the API filters on a full object id, and a short sha matches nothing
    sha=$(git rev-parse "$sha" 2>/dev/null) || { echo "no such commit: ${2:-}" >&2; exit 1; }
    tree=$(git rev-parse "$sha:android" 2>/dev/null) || { echo "no such commit or no android/ in it: $sha" >&2; exit 1; }
    if verify_ci "$sha"; then
      # name what was accepted, so a recorded tree can be traced back to a run
      if [ -n "${RUN_ID:-}" ] && ! grep -q "run $RUN_ID" "$FILE" 2>/dev/null; then
        printf '# %s verified by android.yml run %s on %s\n' "$tree" "$RUN_ID" "$sha" >> "$FILE"
      fi
    elif [ "$assume" = "--assume-green" ]; then
      printf '# asserted by hand, not verified: %s for %s on %s\n' "$tree" "$sha" "$(date -u +%Y-%m-%dT%H:%M:%SZ)" >> "$FILE"
      echo "ci-green: recording $tree from $sha as a hand check, marked as such in $FILE" >&2
    else
      echo "ci-green: refusing to record $tree from $sha. Set GITHUB_TOKEN and retry, or pass --assume-green if you checked the workflow yourself." >&2
      exit 1
    fi
    grep -qx "$tree" "$FILE" 2>/dev/null || echo "$tree" >> "$FILE"
    echo "recorded android tree $tree (from $sha)"
    ;;
  list)
    [ -s "$FILE" ] && cat "$FILE" || echo "no green android trees recorded yet"
    ;;
  *)
    usage
    ;;
esac
