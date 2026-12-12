# Runbook

Day-two operations: upgrading, cutting an Android build, and what to check when
something looks wrong.

## Upgrading a running server

The data directory is the only state. Everything else can be replaced.

```sh
# docker compose
docker compose pull          # or: git pull && docker compose build
docker compose up -d
docker compose logs -f kfiles

# bare process
git pull && bun install && bun run build
sudo systemctl restart kfiles
```

The index is SQLite and migrates forward on boot. Back up before a big jump
anyway:

```sh
curl -OJ -H "Authorization: Bearer $TOKEN" https://files.example.com/api/backup/all
```

### Stale files in a browser after an upgrade

Should not happen. The client bundle is content-hashed (`/assets/app-<hash>.js`),
the stylesheet is inlined into `index.html`, and `index.html` is served
`no-cache`. If you put a CDN in front of KFiles, do not cache `/` or
`/index.html` beyond the deploy.

## Cutting a release

**What a release needs now.** A release rests on local verification, because GitHub
Actions has not started a job since 13:30 UTC on 2026-12-12: every run fails in under two
seconds with "The job was not started because recent account payments have failed or your
spending limit needs to be increased." Until that is fixed, a tag needs three things:

1. `bash scripts/verify-local.sh` passing on the exact commit being tagged, all 18 checks.
2. `bun run bench` measured on that same commit, with the numbers written into the notes.
   The idle-RSS budget is still the one budget that does not pass; record the measurement
   rather than the wish.
3. A line in the release notes saying the CI capture run is owed and unproven, naming the
   last attempt that failed with zero steps.

Nothing is deleted from the old rule: the capture run is recorded as outstanding, not
dropped.

**What a tag does today.** Pushing a tag starts `.github/workflows/release.yml`, which is
the only thing that builds `assembleDebug` and creates the prerelease with `app-debug.apk`
attached (signed with the Android debug key: sideload only, not for the Play Store). While
Actions starts no jobs, a pushed tag produces **a tag and nothing else**: no release page,
no APK. That is not a failure state to hide; it means the release is created later, when CI
returns, by running the same workflow by hand against the existing tag:

```sh
gh workflow run release.yml -f tag=v0.1.0-alpha.14
```

or Actions -> release -> Run workflow with the tag name typed in. The job's first step is
the guard that the tag's android tree is in `ci/android-green-trees.txt`; the tree for
alpha.14 was recorded from a green branch build before the billing block, so it passes.

**The tag itself.**

```sh
git tag -a v0.1.0-alpha.14 -m "KFiles 0.1.0-alpha.14: <one line, plus the verification summary>"
git push origin v0.1.0-alpha.14
```

Add `android/RELEASE-NOTES-<version>.md` first and the release body uses it; without it the
workflow falls back to the alpha.1 notes, which is how a release once described the wrong
build.

The full keyboard sweep is opt-in because it presses every control on every screen:

```sh
KF_DEEP=1 bash scripts/verify-local.sh
```

`scripts/keyboard-sweep.mjs` focuses every element that carries a tabindex or an ARIA
interactive role, plus every native button and link, presses Enter and then Space, and
reports any that produced no mutation, no dialog, no navigation and no click. It skips
what it must not press: anything whose name says delete, trash, empty, wipe, revoke,
sign out, and anything that opens a file picker. It also skips controls that are already
in the state they would set, because those correctly do nothing. Proven by disabling the
row key handler and watching it report the row.

The Android test gate can be exercised without a device:

```sh
python3 scripts/gate-selftest.py
```

It pulls the gate out of `scripts/android-emulator-evidence.sh` as written, so the two
cannot drift, and runs it against five synthetic runs: a full run of sixteen with the scale
test and its numbers, a short run of fifteen without it, a run where the scale test
skipped itself, and two runs whose numbers file is missing and empty. The first must
pass and the other four must be refused. That is the check
standing between a green-looking emulator run and a release, and it no longer needs
twenty minutes of emulator to see it work.

Everything that can be proven without CI, in one command:

```sh
bash scripts/verify-local.sh
```

Fourteen checks, about a minute: typecheck, the server's integration suite, the web
build and its bundle budget, an interrupted upload resuming, the accessibility audit on
every screen in both designs, and the route and setting documentation checks. It exits
non-zero and names what failed. CI is still the authority; this is what to run when CI
is not available and what the next person can trust on a fresh clone.

Measure the web client at a phone width before calling a screen done:

```sh
bash scripts/a11y-audit.sh /          # hit targets, accessible names, focus ring, clipped names
```

It starts its own server and headless Chrome and prints numbers, not a verdict. The
bar is 0 elements with no accessible name, 0 smaller than 44 px on the short side, 0
clipped names, and a focused control that draws a real outline after a Tab press.

What proves the container actually serves, and when it last did:

`.github/workflows/container.yml` does not only run the tests. It builds the image,
starts it with compose, waits for the healthcheck to report healthy, uploads a 200 KB
file through the API and downloads it back comparing sha256, then restarts the
container and checks the file is still there. So "the Dockerfile builds and serves" is
a fact from a run, not a reading of the file. Last green: run 48979654162 on `c9f9a84`
(2026-12-12 13:26Z). A web-client change after that commit changes what is inside the
image, so re-read that run rather than assume it still holds.

Write the notes from the record, not from memory:

```sh
bash scripts/unreleased.sh      # rewrites docs/UNRELEASED.md from git
```

`docs/UNRELEASED.md` lists every commit since the newest `v*` tag. If a change is in
that list it is in the release; if it is not, it is not, whatever anyone remembers.

A release can also run by hand: Actions -> release -> Run workflow, and type the
tag name.

## Checking a deploy

```sh
curl -s https://files.example.com/api/health      # {"ok":true,...}
curl -sI https://files.example.com/               # cache-control: no-cache
```

Budgets and audits, from the repo root:

```sh
bun run build             # prints gzipped JS and CSS against the 120 KB budget
./scripts/lighthouse.sh   # performance, accessibility, best practices, SEO
```

### What the idle RSS number is made of

`bun run bench` fails its idle-RSS budget on a 1 vCPU machine, and has done since
alpha.13. It is not a regression and it is not one piece of code to trim. Measured on
this sandbox, booting the server and reading `/proc/<pid>/status` after each step:

```
bare bun process                    25.0 MB
config, db and app modules          +5.4
SQLite open and schema              +5.0
route handlers                      +3.7
Bun.serve                           +0.7
background jobs                     +0.4
                                    = 40.5 MB at boot
```

The bench reports the median of five boots, which lands a little higher (42.9 MB). The
same bench run against the alpha.13 tag gives 43.2 MB, so the number has moved by noise,
not by change. The floor the bench measures for an empty `Bun.serve` plus a SQLite index
is 28.4 MB, so two thirds of the budget is the runtime before KFiles runs a line of code.
Bun's own RSS also steps in chunks, which is why the budget is checked as a median.

Nothing here is worth trading correctness for. If the number matters, the honest lever is
the budget, not the code: 40 MB is below what this stack costs on one vCPU.

Last measured on the login page, Lighthouse 12, mobile emulation, 2026-12-12: performance
100, accessibility 100, best practices 100, SEO 100, FCP 1.3 s, LCP 1.3 s, TBT 60 ms,
CLS 0. Re-measure after touching the client.

Two defects that measurement found, both now fixed: the sign-in page had no `main`
landmark, and it asked for `/api/design.json` before anyone was signed in, so every visit
logged a 401 in the console. That endpoint now answers anonymously, since the token sets it
returns are what the sign-in screen paints with and carry no user data.

## When a screen is blank

The router catches a failed view and shows "This screen could not load" with the
error and a retry, so a blank content area means the shell itself did not boot.
Check the browser console and `/api/health`, then:

```sh
docker compose logs --tail=200 kfiles
```

Usual causes: the data volume is not writable by uid 1000 (see
[SELF-HOST.md](SELF-HOST.md)), or the web client was never built (`bun run build`),
in which case `/` answers with a plain-text note saying so.

## Rotating secrets

- **Owner password**: `KFILES_PASSWORD` only matters on first start; change it in
  Settings. Changing it does not revoke paired devices, so revoke them on Connect
  phone if you think they are compromised.
- **Webhook signing secrets**: shown once per endpoint. Delete and recreate the
  endpoint to rotate.
- **API tokens**: listed in Settings; revoke and create a new one.

## What the logs contain

Startup (ports, uid, data dir), FTP binds, webhook delivery failures with the
endpoint id, and job loop errors. File contents, tokens and passwords are never
logged.

## Pushing

Every push goes through `bash scripts/safe-push.sh master:main`. It refuses a dirty
tree, a failed typecheck or build, and any android tree on main that CI has never
compiled; `bash scripts/ci-green.sh record <sha>` stores the android tree of a
commit whose android workflow came back green.

There is a `.githooks/pre-push` hook that runs the same script, installed with
`bash scripts/install-hooks.sh`. Do not rely on it alone: hooks are not cloned, and
some build environments disable them outright (this one sets
`core.hookspath=/dev/null` in `GIT_CONFIG_PARAMETERS`, which beats the repository
config). That is why the same check also runs on GitHub: `.github/workflows/guard.yml`
fails a push to main whose android tree no successful android build has compiled, and
the release workflow will not build an APK until that job passes.

Two rules that came from real mistakes, and the reason the guard exists:

- Cherry-pick a range, not one commit out of a multi-commit branch. Picking the
  second commit of a two-commit branch put Kotlin on main that could not compile.
- Check the tree before the push, not after it.

