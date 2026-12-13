# Acceptance, and how each item is proven

The spec's "Done means" paragraph, one row per clause, with the test or command that
proves it and when that was last seen. Nothing here is a claim about intent: each row
names something a person can run, or a CI run they can open.

| Clause | Proven by | Last observed |
| --- | --- | --- |
| All screens exist on both clients | Android: `ScreenSmokeTest` renders Connect, Files, Transfers, Shares, Webhooks, Trash and Settings (7 tests). Web: `scripts/verify-local.sh` renders Files, Shares, Trash, Connect, Webhooks and Settings in Ink and Files and Settings in Trove, and fails on a missing accessible name or a contrast failure | instrumented run [48976275874](https://github.com/74mdi/kokofiles/actions/runs/48976275874) on `9020302`: 16 executed, 0 skipped, 0 unverified. `verify-local.sh`: 18 of 18 on `09df7d3`, 2026-12-12 19:02Z |
| Both designs switch live | `design switch persists` in `server/test/api.test.ts`; both designs rendered from one running server in the a11y checks; `scripts/keyboard-sweep.mjs` walks every control in the active design | `verify-local.sh` 18 of 18, 2026-12-12 19:02Z |
| A bot uploads with one curl command | `one curl uploads a file inside the token's folder`; and the curl block from `docs/WEBHOOKS.md` run by hand, character for character apart from the host | 2026-12-12 19:07Z, against a server on a scratch data directory: the documented request returned `201` with `name: report.pdf` and a sha256; the documented `-F` multipart variant returned `201` with `deduped: true, saved_bytes: 45`; `?path=/etc` returned `403 out_of_scope`. `bun test server/test`: 46 tests, 0 fail, 19:02Z |
| ...and receives webhook events with verifiable signatures | `a file upload delivers a signed event that verifies` (HMAC checked in the test), `a 500 is retried, then delivered`, `a 400 is not retried`; and the three verification snippets in `docs/WEBHOOKS.md` run as written | 2026-12-12 20:35Z: a real delivery captured from a running server (webhook-id, timestamp, signature, 370-byte body), then the doc's Node, Python and shell code each printed `ok` on it and `bad signature` on the same body with one space appended |
| A phone pairs by QR | `a QR code pairs a device and the device token works`; Android side in `CameraBackupTest`; and the whole exchange run by hand | 2026-12-13 01:40Z against a scratch server: a pairing code was claimed, the device token listed files (`200`), deleting the device made the same token `401`, and reusing the claimed code returned `409`. Plus instrumented run 48976275874 |
| ...and camera backup works | `CameraBackupTest`, `CameraBackupScaleTest` (a folder past the page size backs up only what is new), `CameraBackupRaceTest`, `CameraBackupUpgradeTest` | instrumented run 48976275874, 16 executed, 0 skipped, and the gate named the scale test as run |
| An interrupted upload resumes | `an upload interrupted after two chunks resumes from those two and keeps the bytes intact`, `an upload interrupted by a server restart resumes and finishes`, and `python3 scripts/proof-resume.py` for a run outside the test harness | `verify-local.sh` 18 of 18 (the check runs `proof-resume.py`) |
| Export All and Backup All download correctly | `export-all is a zip with the index`, `backup-all estimates and streams`, `200 files: listing, zip, trash, restore and backup all keep working` | `bun test server/test`, 2026-12-12 19:02Z |
| FTP round-trips a file | `MKD, STOR, SIZE, RETR, LIST and DELE round-trip a real file`, `a transfer still works when every port in the configured passive window is taken` | same run |
| Every performance budget passes in `bun run bench` | **Not met.** 4 of 5 budgets pass. Idle RSS is 42.9 MB against a 40 MB budget on a 1 vCPU machine, where the runtime floor alone is 28.4 MB. The same run against the alpha.13 tag gives 43.2 MB, so this is not a regression | `bun run bench` on `09df7d3`, 2026-12-12 19:04Z. See "What the idle RSS number is made of" in `RUNBOOK.md` |

The spec also asks for tests of upload (resumable and raw), download with Range, dedup,
webhooks (inbound scope enforcement and outbound signature and retry), pairing, backup and
FTP. Those are the 46 tests in `server/test`, and the ranges they cover are:

- upload: `uploads a 10 MB file in chunks and commits it`, `resumes after an interrupted upload without resending chunks`, `rejects a chunk whose hash does not match`, `enforces the size cap before accepting the body`, `clears chunks when the assembled file fails its sha256`
- download: `downloads with Range and ETag`
- dedup: `dedupes identical bytes and reports the saving`, `two clients uploading the same bytes at once both succeed and store one blob`
- webhooks: `refuses a path outside the token's folder`, `private addresses are refused unless the config allows them`, `a file upload delivers a signed event that verifies`, `a 500 is retried, then delivered`
- pairing: `a QR code pairs a device and the device token works`
- backup: `backup-all estimates and streams`
- FTP: the two tests named above, plus `MKD`, `SIZE`, `LIST`, `DELE` in the same test

## One link in the chain that no green run has exercised yet

The evidence run pulls what the scale test measured out of the device
(`files/scale-result.txt`) so the numbers are a record rather than a green tick. That line,
and the gate line that names the scale test, arrived in `92d49be`, which is *after* the last
green emulator run (`48976275874` on `9020302`). That run's log ends at the gate and its
artifact has no `scale-result.txt`, because the code to write one did not exist yet.

So the numbers have never been produced by CI. The next capture run is the first that will,
and its artifact must contain a `scale-result.txt` with the measured counts. If that file is
missing or empty while the gate still passes, the gate is incomplete: it proves the test ran,
not that anyone can read what it measured.

Run all of it with:

```sh
bash scripts/verify-local.sh   # 19 checks, the ones that need no device
bun test server/test           # the 46 server tests on their own
bun run bench                  # the five budgets
```
