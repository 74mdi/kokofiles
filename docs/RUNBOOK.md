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

## Cutting an Android build

Tags are the trigger:

```sh
git tag -a v0.1.0-alpha.2 -m "KFiles 0.1.0-alpha.2"
git push origin v0.1.0-alpha.2
```

`.github/workflows/release.yml` builds `assembleRelease` on that commit, signs it with the
project's own key and attaches `app-release.apk` to a **prerelease**. Update
`android/RELEASE-NOTES-0.1.0-alpha.1.md` or add a new notes file and point the
workflow at it, so the release body describes that build.

The signing key is not in this repository. Four repository secrets hold it, and the
workflow is the only thing that reads them:

| Secret | What it is |
| --- | --- |
| `KF_KEYSTORE_BASE64` | the keystore, base64 encoded |
| `KF_KEYSTORE_PASSWORD` | the store password |
| `KF_KEY_ALIAS` | the key alias inside the keystore |
| `KF_KEY_PASSWORD` | that key's password |

The job decodes the keystore to `$RUNNER_TEMP`, exports `KF_KEYSTORE_FILE` and the other
three, runs `gradle assembleRelease`, then reads the certificate out of the built APK with
`apksigner verify --print-certs` and fails unless its SHA-256 equals the one in
`android/signing-key-sha256.txt`. It deletes the keystore afterwards. Nothing is written
into the tree, and no log prints a password.

Two notes on that check, both of which were wrong in its first version. It uses
`apksigner`, not `keytool -printcert -jarfile`: keytool reads the old v1 JAR signature, and
AGP does not write one for a `minSdk` of 26, so it would reject a correctly signed APK. And
it compares a **fingerprint**, not the subject name: `CN=KFiles` only says some key calls
itself that, while the digest says this key and no other. The fingerprint is in the
repository on purpose; it identifies a key and cannot sign with it.

The first push also creates the package **private**, whatever the repository's visibility,
so a reader who is not signed in to ghcr.io is refused until it is switched to public in
Packages, the package, Package settings, Change visibility. That is a one-time setting and
the workflow cannot make it.

### versionCode

Android refuses an install whose versionCode is not higher than the one already on the
phone, so the number has to rise across prereleases and final releases alike. It is
computed by `scripts/android-version-code.sh` from the tag:

```
versionCode = major*10,000,000 + minor*100,000 + patch*1,000 + stage
stage = 100 * rank + prerelease number   (alpha 1, beta 2, rc 3, final 999)
```

So `0.1.0-alpha.14` is 100114, `0.1.0-beta.1` is 100201, `0.1.0` is 100999, and
`0.1.1-alpha.1` is 101101: a final release outranks its own prereleases, a later stage
outranks an earlier one whatever its number, and the next patch outranks the previous
release. The first version of this took the trailing number alone, which made
`0.1.0-alpha.14` into 14 and the first stable `0.1.0` into 1, a downgrade Android would
refuse. The scheme's test (`scripts/android-version-code-test.sh`) checks both the
individual codes and the ordering of fifteen release shapes, and `verify-local.sh` runs it.

### Which app the APK is

The debug build carries `applicationIdSuffix = ".debug"`, so it installs as
`com.kokofiles.app.debug`; the release build is `com.kokofiles.app`. They are two different
apps to Android. The signed release therefore does not upgrade a debug alpha that is already
installed, and it does not inherit that app's database or its pairing: installing it is a
fresh start that has to pair again. The two can sit side by side, which is what makes the
first signed release safe to try.

**To watch an upload, slow the link, not the app.** 20 MB over the emulator's loopback
finishes in a fraction of a second, which is too fast to see a progress row. `tc` has no
`tbf` qdisc on this kernel's loopback (`RTNETLINK answers: No such file or directory`), so the
throttle is a relay: a small Bun server that listens on 8789, forwards to the server on 8787,
and holds each 4 MiB chunk `PUT` for 1.6 s, with `adb reverse tcp:8787 tcp:8789` so the app
keeps its pairing and nothing in the app knows the link is slow. Measured both ways with a
4 MiB PUT: 1.63 s through the relay against 0.0004 s straight at the server.

Changing that mapping is not enough on its own. The app holds a pooled keep-alive connection to
the old mapping, so the first upload after the switch goes straight through at full speed and
the row reads "00:00". Force-stop the app after changing the mapping, then upload.

**A CI debug build cannot install over the previous one.** Every CI run generates its own
debug keystore, so two debug APKs from two runs are signed with two different debug keys and
`adb install -r` refuses the second with `INSTALL_FAILED_UPDATE_INCOMPATIBLE: signatures do not
match`. Installing a fresh debug build therefore means `adb uninstall com.kokofiles.app.debug`
first, which also throws away the app's database and its pairing, so the device has to pair
again. Do not read the refusal as a broken APK; it is two debug keys disagreeing.

**The first signed APK has to be installed and opened before anyone is pointed at it.**
A green workflow proves the APK carries the release key; it proves nothing about whether
the app runs. The release variant shrinks with R8, which has never been exercised on a
device, and the instrumented tests cover the debug variant. Install the first one, open it,
sign in to a server, and only then treat the artifact as shippable.

Two consequences worth knowing before the first signed release: an APK signed with a
different key cannot upgrade over one signed with this key, so replacing the key means
users uninstall first and lose the app's local database; and losing the key entirely means
every future release is a new app to Android. Keep a copy outside GitHub.

The same run publishes the container image to `ghcr.io/74mdi/kokofiles`, under the
version without its `v`, and under `latest` only when that version is not a prerelease:
`latest` should mean the newest real release, not the newest alpha, so an alpha tag is
published on its version alone. It signs in to the registry with the
workflow's own `GITHUB_TOKEN` and `packages: write`, so there is no registry account and
no extra secret. After pushing, the job pulls the image back, starts it, waits for the
healthcheck, and uploads and reads back a file through it, so a tag whose image does not
run fails the run instead of leaving a broken tag in the registry. That pull line is what
`docs/SELF-HOST.md` prints.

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

`bun run bench:rss` prints that walk step by step on your machine, so the numbers can be
reproduced rather than taken from here. Its last run on this box: routes +4.0 MB,
Bun.serve +2.2 MB, the argon2id login hash +0.6 MB, starting the server +2.7 MB, idle 42.9 MB.

The bench reports the median of five boots, which lands a little higher (42.9 MB). The
same bench run against the alpha.13 tag gives 43.2 MB, so the number has moved by noise,
not by change. The floor the bench measures for an empty `Bun.serve` plus a SQLite index
is 28.4 MB, so two thirds of the budget is the runtime before KFiles runs a line of code.
Bun's own RSS also steps in chunks, which is why the budget is checked as a median.

Nothing here is worth trading correctness for. If the number matters, the honest lever is
the budget, not the code: 40 MB is below what this stack costs on one vCPU.

**The owner's decision, 2026-12-13.** Asked about this miss directly, he said he does not
mind. So the budget stays at 40 MB and the measurement keeps running: a real regression
still shows up as a bigger number, and a target moved to 45 to meet the code would pass
and tell nobody anything. A budget quietly raised is worse than a budget missed.

**Measured again, 2026-12-14**, by booting the same command the bench uses and reading
`/proc/<pid>/status`, to answer "where does it actually go" rather than assume:

```
bun floor, Bun.serve and no KFiles code   24.8 MB
all modules imported, nothing served      32.2 MB
  of that: design.ts tokens               +1.6
           util, zip, thumbs              +1.4
           db.ts (SQLite open + schema)   +0.4
           app.ts (routes, storage, ...)  +0.3
full boot, FTP off                        42.0 MB
full boot, FTP on                         42.0 MB
full boot, --smol                         42.0 MB
full boot, request-body cap 100 MB        39.9 MB
full boot, request-body cap 5 GB          42.0 MB
```

So the FTP listener and `--smol` cost nothing measurable, and the one lever that moves
the number at all is the request-body cap: Bun holds memory against `maxRequestBodySize`,
and "unlimited" (the default, which becomes `Number.MAX_SAFE_INTEGER`) costs about 2 MB
more than a 100 MB cap. Capping uploads at 100 MB to save 2 MB of idle RSS would trade a
feature for a number, so it was not done. The rest of the gap between 32.2 MB and 42.0 MB
is the listener, the prepared statements and the jobs the server starts at boot, none of
which is one thing to trim.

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

## Running the layout audit against a dev server

The audit needs a server and a session cookie. On a machine where a process started in one
shell command does not survive that command (this sandbox kills detached children when the
call returns), the server and the audit have to go in the same command, or the audit starts
against a closed port and prints nothing at all - which reads like a broken binary rather
than a missing server. One command, server first, killed at the end:

```sh
cd desktop
KFILES_DATA_DIR=/tmp/kfaudit KFILES_FTP_ENABLED=false \
  bun run ../server/src/index.ts > /tmp/srv.log 2>&1 &
SRV=$!
sleep 6
ss -ltn | grep -q 8787 && echo 'server up'
HOME=/tmp/kfhome-audit xvfb-run -a -s '-screen 0 1400x1000x24' \
  ./kfiles-desktop --server http://127.0.0.1:8787 \
  --screenshot /tmp/shot --size 900x600 --audit-fixture
kill $SRV; wait $SRV
```

`--audit-fixture` makes its own rows and removes exactly those afterwards, so it needs a
disposable data directory (`KFILES_DATA_DIR=/tmp/kfaudit` here), never one holding anything
worth keeping. The audit refuses to run if something else already listens on 8787, because
two servers in one data directory is how a probe once measured the wrong one.

## The desktop client

`desktop/` is the native client: Rust and Slint, no webview. It talks to the same server
over the same API, so a server upgrade is an API question, not a desktop one.

```sh
cd desktop
cargo build --release
cargo test
```

**Building it.** Linux needs fontconfig's development files (`libfontconfig1-dev` on
Debian, `fontconfig-devel` on Fedora), which Slint's text stack links against. Without
them the build stops in `fontique`; `RUST_FONTCONFIG_DLOPEN=1` is the way round a machine
that has the runtime library but not the headers. Windows builds from the same source with
the MSVC toolchain, and CI builds and tests it on `windows-latest` (run 49131848011, both
jobs green).

**When the small machine cannot link it.** rustc peaks above 2 GB on the crate that
carries Slint's generated code, and on a 2 GB box the kernel kills it: `cargo check` passes
and `cargo build` never finishes. Do not spend a run fighting it. Build on a runner and
display here:

```sh
git push origin <branch>
TOKEN=$(cat <token file>)
curl -X POST -H "Authorization: Bearer $TOKEN" -H 'content-type: application/json' \
  -d '{"ref":"<branch>"}' \
  https://api.github.com/repos/74mdi/kokofiles/actions/workflows/desktop.yml/dispatches
# then, once the Linux job is green:
curl -L -H "Authorization: Bearer $TOKEN" -o art.zip \
  https://api.github.com/repos/74mdi/kokofiles/actions/artifacts/<artifact id>/zip
unzip art.zip && chmod +x kfiles-desktop && ./kfiles-desktop --options-probe /tmp/out
```

The workflow must be dispatched on the branch, not pushed to it: it triggers on `main`
and on dispatch. The Linux job runs on ubuntu-22.04 for a reason - a binary from
ubuntu-latest needs a newer glibc than this machine has, and it fails on GLIBC_2.39 before
printing anything - and its cache step carries a key naming that image, because
rust-cache's default key does not include the runner image and a 22.04 runner restored
with 24.04 artifacts fails in clippy with "can't find crate for `slint`".

**Building it on a small machine.** The crate that carries Slint's generated code peaks
around 1.7 GB of RSS while rustc compiles it, and on a 2 GB box the kernel kills the
compiler rather than the linker: `dmesg` says "Out of memory: Killed process (rustc)
total-vm:3492140kB, anon-rss:1717604kB". What works there is
`CARGO_PROFILE_DEV_OPT_LEVEL=1 CARGO_PROFILE_DEV_DEBUG=0 CARGO_BUILD_JOBS=1 cargo build`:
unoptimized IR is what makes the peak, and `opt-level=1` cuts it below the line (7m17s for
a full tree, under a minute for the client alone afterwards). `ld.gold` is on that box and
does not fix it by itself; nothing in the manifest needs changing, and CI builds with the
default profile, so this is a machine limit rather than a code one. Run the gate on a
machine that can take the default profile - CI is that machine.

**Checking a change without a display.** `cargo run -- --screenshot /tmp/shots` walks the
six screens, waits for each one to load against the server it is pointed at, and writes a
PNG per screen plus the sheets. Read the PNGs rather than trusting that it compiled: the
layout rules Slint applies are not the ones the browser applies, and a panel that compiles
can still sit 8 px off its column. `cargo run -- --upload FILE --path /dir` sends one file
through the same chunked path the window uses, which is how the upload is proved on a box
with no pointer.

**The look is data.** `desktop/src/theme.rs` writes `/api/design.json` into the Slint
`Theme` global. If a design looks wrong on the desktop but right on the web, the tokens
are not the problem; check that the client is reading the design the settings row says it
is. Adding a design needs no desktop change.

**Icons.** `python3 scripts/gen-desktop-icons.py` regenerates `desktop/assets/icons/` from
`web/src/ui.ts`. Run it whenever an icon changes in the web client; `--check` fails on a
stale file.

## The emulator, and KVM on a hosted runner

GitHub's `ubuntu-latest` runners do have KVM. Measured on 2026-12-14 with a throwaway
job that printed three things: `/dev/kvm` exists (`crw-rw---- root kvm 10,232`), the
`vmx` flag is present and the `kvm` and `kvm_intel` modules are loaded, and the runner
user is **not** in the `kvm` group, so opening the node fails with `PermissionError:
[Errno 13]`. The device is there and the default user cannot use it.

That is why `android-instrumented.yml` carries an "Enable KVM" step that writes a udev
rule giving the node mode 0666. With it, the emulator runs with hardware acceleration,
which is the difference between a capture that finishes and one that times out.

So an emulator run is not infrastructure this repository lacks. It runs on every push to
main that touches `android/`, on every tag, and by hand, and its own gate fails the build.

**A screen the sweep could not reach is a screen it did not check.** Until 2026-12-28 the
harness printed `sweep: could not ...` and carried on, so the run of 2026-12-14 that never
opened a file's details and never made its empty folder ended green with `checked=47
failed=0`. Those misses now count into `SWEEP_FAIL`, the summary line prints `unreached=`,
and the gate fails the run when it is not zero. The same run showed the other half of it:
after the app had been left, five tab screens were rectangle-checked against a picture of
the launcher, because Back at the launcher does nothing and nothing asked which app was in
front. The bar recovery now starts the app when it is not in front, and a screen checked
while the app is not in front is counted as `not-in-front=` and fails the run instead of
passing as that screen.

## Pushing

Every push goes through `bash scripts/safe-push.sh master:main`. It refuses a dirty
tree, a failed typecheck or build, and any android tree on main that CI has never
compiled; `bash scripts/ci-green.sh record <sha>` stores the android tree of a
commit whose android workflow came back green.

Work from a topic branch and push that branch at main: `bash scripts/safe-push.sh
my-branch:main`. Three people build in this repo at once, so a local `main` is a copy
of a branch that has moved since you last looked, and committing onto it puts your work
under someone else's tip without anyone deciding that. `safe-push` prints three lines
before it pushes, and they are the check:

    safe-push: origin/main <sha>
    safe-push: local main  <sha>
    safe-push: local main is NOT origin/main; this push sends <ref>, not local main

The first two are the same commit only when nothing has moved; when they differ, the
third line names what is actually being sent, which is the line to read. The script
checks the ref you named, not the branch you happen to be standing on.

There is a `.githooks/pre-push` hook that runs the same script, installed with
`bash scripts/install-hooks.sh`. Do not rely on it alone: hooks are not cloned, and
some build environments disable them outright (this one sets
`core.hookspath=/dev/null` in `GIT_CONFIG_PARAMETERS`, which beats the repository
config). That is why the same check also runs on GitHub: `.github/workflows/guard.yml`
fails a push to main whose android tree no successful android build has compiled, and
the release workflow will not build an APK until that job passes.

**A proof that stops at its first success leaves the rest unproven.** The interrupted
upload check tries its rungs in order - does it finish by itself, then after a reload,
then after the file is chosen again - and prints which rung finished it and how long it
took. That is deliberate. The first version of the same proof passed while the upload had
never been interrupted at all, and a later run that stopped at "it finished by itself"
would have answered the reload question with silence. When a check has more than one way
to succeed, it has to say which way it went, and the note that goes to a person has to
name the rungs still untested. The same trap produced the vacuous 3 MiB probe and the ink
column: a test that cannot fail is not evidence, and a test that stops early is evidence
about one rung only.

Two rules that came from real mistakes, and the reason the guard exists:

- Cherry-pick a range, not one commit out of a multi-commit branch. Picking the
  second commit of a two-commit branch put Kotlin on main that could not compile.
- Check the tree before the push, not after it.

## Running against a server that answers slowly

A slow answer is its own screen: what the window shows while a request is in flight is not
visible in any of the fast-server frames. `scripts/slow-server.py <seconds>` is a proxy that
accepts the connection and sleeps that long before every response, forwarding to the dev server
on 8787. Point the client at it and use any probe:

    (python3 scripts/slow-server.py 3 &) ; sleep 2
    HOME=/tmp/kfhome-slow xvfb-run -a kfiles-desktop --server http://127.0.0.1:8799 --search-probe /tmp/stall

The session file is per server, so copy the signed-in `~/.config/kfiles/session.json` into the
`HOME` you run with and change its `server` field to the proxy's address; otherwise the client
correctly shows its sign-in page and the probe measures nothing.

## Photographing a screen while its request is out

`--slow-walk DIR` visits Shares, Webhooks, Connect, Trash and Settings, shoots each one half a
second after the navigation, then waits for the loading flag to actually change before shooting
the loaded state, printing what it saw at each shot. Run it through the proxy above. A screen
that never stops loading is named rather than waited on (20 s), and the loaded shot is only
taken when the client itself says it is loaded - a frame on a timer measures the timer.

`--token-double-probe DIR` opens the token sheet, presses its button twice half a second apart,
and prints how many tokens the server holds afterwards; it deletes the ids it made, and only
those. Against the proxy this is the check that a second press cannot quietly create a second
token, which is what it did before `bd0bf1f`.
