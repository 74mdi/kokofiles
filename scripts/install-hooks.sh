#!/usr/bin/env bash
# Install the repository's git hooks. Run this at the start of every session: hooks
# live in .git/hooks (or in the path this sets), they are not cloned, and a fresh
# workspace has none.
set -eu
cd "$(dirname "$0")/.."
git config core.hooksPath .githooks
echo "hooks installed: core.hooksPath=$(git config --get core.hooksPath)"
ls -1 .githooks
