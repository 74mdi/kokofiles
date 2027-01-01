#!/bin/sh
# What CI checks first, checked here instead: a push whose desktop tree is not formatted.
#
# Twice in one day a commit went up with `cargo fmt --check` failing and CI's format step was
# the first thing to see it. Remembering is not a gate; this is. Installed as
# .git/hooks/pre-push, so `git push` refuses rather than reporting it later.
set -eu

root=$(cd "$(dirname "$0")/.." && pwd)
cd "$root/desktop"
# A hook runs with the shell's environment, and cargo is installed under the home directory
# here, which is not on a non-interactive PATH.
PATH="$HOME/.cargo/bin:$PATH"
export PATH

if ! command -v cargo >/dev/null 2>&1; then
    echo "pre-push: cargo is not on PATH, so the format check cannot run." >&2
    echo "pre-push: refusing the push rather than letting CI find it." >&2
    exit 1
fi

if ! cargo fmt --check; then
    echo "pre-push: desktop/ is not formatted. Run 'cargo fmt' in desktop/ and commit it." >&2
    exit 1
fi
echo "pre-push: desktop/ is formatted"
