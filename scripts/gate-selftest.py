#!/usr/bin/env python3
"""Exercise the Android test gate without a device.

The gate lives inside scripts/android-emulator-evidence.sh: it reads the androidTest
results XML and refuses a run that executed too few tests, skipped one, or lost the
scale test. That is the thing standing between a green-looking run and a release, and
until now the only way to see it work was to spend twenty minutes on an emulator.

This extracts the gate from the script as written (so the two cannot drift) and runs it
against three synthetic result files:

  16 tests including the scale test  -> must pass
  15 tests without the scale test    -> must fail on the count and on the missing test
  the scale test skipped             -> must fail on the skip

    python3 scripts/gate-selftest.py
"""
import pathlib
import re
import subprocess
import sys
import tempfile

ROOT = pathlib.Path(__file__).resolve().parent.parent
EVIDENCE = ROOT / "scripts/android-emulator-evidence.sh"
REQUIRED = "aFolderPastThePageSizeStillBacksUpOnlyWhatIsNew"


def extract_gate() -> str:
    text = EVIDENCE.read_text()
    m = re.search(r"python3 - \"\$PWD/android/app/build/outputs/androidTest-results\" <<'PY'\n(.*?)\nPY\n", text, re.S)
    if not m:
        sys.exit("could not find the gate block in android-emulator-evidence.sh")
    return m.group(1)


def fixture(path: pathlib.Path, cases: list[str], skipped: tuple[str, ...] = ()) -> None:
    path.mkdir(parents=True, exist_ok=True)
    body = []
    for name in cases:
        if name in skipped:
            body.append(f'<testcase name="{name}" classname="com.kokofiles.app.X"><skipped/></testcase>')
        else:
            body.append(f'<testcase name="{name}" classname="com.kokofiles.app.X"/>')
    xml = (
        f'<testsuites><testsuite name="com.kokofiles.app" tests="{len(cases)}" failures="0" errors="0" '
        f'skipped="{len(skipped)}">' + "".join(body) + "</testsuite></testsuites>"
    )
    (path / "results.xml").write_text(xml)


def run(gate: pathlib.Path, root: pathlib.Path) -> tuple[int, list[str]]:
    r = subprocess.run(["python3", str(gate), str(root)], capture_output=True, text=True)
    return r.returncode, (r.stdout + r.stderr).strip().splitlines()


def main() -> int:
    gate = pathlib.Path(tempfile.mkdtemp()) / "gate.py"
    gate.write_text(extract_gate())
    print(f"gate extracted from {EVIDENCE.name}: {len(gate.read_text().splitlines())} lines")

    work = pathlib.Path(tempfile.mkdtemp())
    others = [f"someOtherTest{i}" for i in range(15)]
    failures = 0

    fixture(work / "full", others + [REQUIRED])
    code, out = run(gate, work / "full")
    print("16 tests with the scale test  ->", "passed" if code == 0 else "FAILED (should pass)")
    print("   ", out[-1])
    if code != 0:
        failures += 1

    fixture(work / "short", others)
    code, out = run(gate, work / "short")
    print("15 tests without the scale test ->", "refused" if code != 0 else "PASSED (should refuse)")
    print("   ", out[-1])
    if code == 0:
        failures += 1

    fixture(work / "skipped", others + [REQUIRED], skipped=(REQUIRED,))
    code, out = run(gate, work / "skipped")
    print("scale test skipped             ->", "refused" if code != 0 else "PASSED (should refuse)")
    print("   ", out[-1])
    if code == 0:
        failures += 1

    print()
    if failures:
        print(f"GATE SELFTEST FAILED: {failures} case(s) behaved wrongly")
        return 1
    print("the gate passes a full run, refuses a short one, and refuses a skip")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
