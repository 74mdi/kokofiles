#!/usr/bin/env python3
"""Exercise the Android test gate without a device.

The gate lives inside scripts/android-emulator-evidence.sh: it reads the androidTest
results XML and refuses a run that executed too few tests, skipped one, or lost the
scale test. That is the thing standing between a green-looking run and a release, and
until now the only way to see it work was to spend twenty minutes on an emulator.

This extracts the gate from the script as written (so the two cannot drift) and runs it
against five synthetic runs:

  16 tests, scale test run, numbers present  -> must pass
  15 tests without the scale test            -> must fail on the count and the missing test
  the scale test skipped                     -> must fail on the skip
  the numbers file missing                   -> must fail on the numbers
  the numbers file present but empty         -> must fail on the numbers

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
    m = re.search(r"python3 - \"\$PWD/android/app/build/outputs/androidTest-results\" \"\$OUT/scale-result\.txt\" <<'PY'\n(.*?)\nPY\n", text, re.S)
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


NUMBERS = (
    "folder=/storage/emulated/0/Pictures/KFilesScale\n"
    "seeded=2041\n"
    "after_first_pass=2042\n"
    "first_pass_uploaded=1\n"
    "after_second_pass=2042\n"
    "second_pass_uploaded=0\n"
    "new_photo=kfiles-scale-1797080000.jpg\n"
    "new_photo_in_folder=true\n"
)


def numbers_file(where: pathlib.Path, body: str | None = NUMBERS) -> pathlib.Path:
    path = where / "scale-result.txt"
    path.write_text("" if body is None else body)
    return path


def run(gate: pathlib.Path, root: pathlib.Path, numbers: pathlib.Path | None) -> tuple[int, list[str]]:
    args = ["python3", str(gate), str(root)]
    if numbers is not None:
        args.append(str(numbers))
    r = subprocess.run(args, capture_output=True, text=True)
    return r.returncode, (r.stdout + r.stderr).strip().splitlines()


def main() -> int:
    gate = pathlib.Path(tempfile.mkdtemp()) / "gate.py"
    gate.write_text(extract_gate())
    print(f"gate extracted from {EVIDENCE.name}: {len(gate.read_text().splitlines())} lines")

    work = pathlib.Path(tempfile.mkdtemp())
    others = [f"someOtherTest{i}" for i in range(15)]
    failures = 0

    fixture(work / "full", others + [REQUIRED])
    code, out = run(gate, work / "full", numbers_file(work / "full"))
    print("16 tests, scale test, numbers ->", "passed" if code == 0 else "FAILED (should pass)")
    print("   ", out[-1])
    if code != 0:
        failures += 1

    fixture(work / "short", others)
    code, out = run(gate, work / "short", numbers_file(work / "short"))
    print("15 tests without the scale test ->", "refused" if code != 0 else "PASSED (should refuse)")
    print("   ", out[-1])
    if code == 0:
        failures += 1

    fixture(work / "skipped", others + [REQUIRED], skipped=(REQUIRED,))
    code, out = run(gate, work / "skipped", numbers_file(work / "skipped"))
    print("scale test skipped             ->", "refused" if code != 0 else "PASSED (should refuse)")
    print("   ", out[-1])
    if code == 0:
        failures += 1

    fixture(work / "no-numbers", others + [REQUIRED])
    code, out = run(gate, work / "no-numbers", None)
    print("numbers file missing           ->", "refused" if code != 0 else "PASSED (should refuse)")
    print("   ", out[-1])
    if code == 0:
        failures += 1

    fixture(work / "empty-numbers", others + [REQUIRED])
    code, out = run(gate, work / "empty-numbers", numbers_file(work / "empty-numbers", body=None))
    print("numbers file empty             ->", "refused" if code != 0 else "PASSED (should refuse)")
    print("   ", out[-1])
    if code == 0:
        failures += 1

    print()
    if failures:
        print(f"GATE SELFTEST FAILED: {failures} case(s) behaved wrongly")
        return 1
    print("the gate passes a full run, and refuses a short one, a skip, and a run with no numbers")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
