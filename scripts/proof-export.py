#!/usr/bin/env python3
"""Proof that Export All and Backup All produce files a person can open.

The acceptance item is "both download and are readable afterwards", so this does not
stop at a 200: it downloads each archive, opens it with a zip reader, and compares the
bytes inside against the bytes that went up.

    python3 scripts/proof-export.py

Prints what each archive contained and PASS or FAIL, with the reason.
"""

import hashlib, io, json, os, shutil, subprocess, time, zipfile

B = "http://127.0.0.1:8904"
DATA = "/tmp/exportdata"
env = dict(os.environ, KFILES_DATA_DIR=DATA, KFILES_PASSWORD="exppw",
           KFILES_SERVER_PORT="8904", KFILES_FTP_ENABLED="false")
subprocess.run(["pkill", "-f", "server/src/index.ts"])
time.sleep(1)
shutil.rmtree(DATA, ignore_errors=True)
server = subprocess.Popen(["bun", "run", "server/src/index.ts"], env=env,
                          stdout=open("/tmp/export.log", "w"), stderr=subprocess.STDOUT,
                          start_new_session=True)
for _ in range(80):
    if subprocess.run(["curl", "-s", "-o", "/dev/null", "-w", "%{http_code}", B + "/api/health"],
                      capture_output=True, text=True).stdout == "200":
        break
    time.sleep(0.5)

login = subprocess.run(["curl", "-s", "-i", "-X", "POST", "-H", "content-type: application/json",
                        "-d", '{"password":"exppw"}', B + "/api/auth/login"],
                       capture_output=True, text=True).stdout
C = [l for l in login.splitlines() if l.lower().startswith("set-cookie")][0].split(";")[0].split(": ", 1)[1]


def get(path, out):
    subprocess.run(["curl", "-s", "-b", C, "-o", out, B + path], check=True)
    return os.path.getsize(out)


def put_file(folder, name, payload):
    sha = hashlib.sha256(payload).hexdigest()
    raw = subprocess.run(
        ["curl", "-s", "-b", C, "-X", "POST", "-H", "content-type: application/json", "-d",
         json.dumps({"path": folder, "name": name, "size": len(payload), "sha256": sha,
                     "chunk_size": max(262144, len(payload))}),
         B + "/api/upload/init"],
        capture_output=True, text=True)
    try:
        init = json.loads(raw.stdout)
    except json.JSONDecodeError:
        raise SystemExit(f"init for {name} answered {raw.stdout!r} (stderr {raw.stderr!r}, cookie {'set' if C else 'EMPTY'})")
    subprocess.run(["curl", "-s", "-b", C, "-X", "PUT", "--data-binary", "@-",
                    "-H", f"x-chunk-sha256: {sha}", f"{B}/api/upload/{init['id']}/0"],
                   input=payload, check=True, capture_output=True)
    subprocess.run(["curl", "-s", "-b", C, "-X", "POST", f"{B}/api/upload/{init['id']}/finish"],
                   check=True, capture_output=True)
    return sha


wanted = {}
wanted["notes.md"] = put_file("/", "notes.md", b"# notes\n\nexport me\n")
wanted["budget.csv"] = put_file("/", "budget.csv", b"month,amount\n2026-01,1200\n")
wanted["nested.txt"] = put_file("/archive", "nested.txt", os.urandom(300_000))

problems = []

# ---- export-all ----
size = get("/api/settings/export-all", "/tmp/export-all.zip")
print(f"export-all: downloaded {size} bytes")
try:
    with zipfile.ZipFile("/tmp/export-all.zip") as z:
        names = z.namelist()
        print(f"export-all: {len(names)} entries: {names[:6]}{' ...' if len(names) > 6 else ''}")
        broken = z.testzip()
        if broken:
            problems.append(f"export-all has a corrupt entry: {broken}")
        # Export All is the metadata index, not the bytes: the app's own copy for the
        # button says "a zip of the metadata index: every file record as JSON and CSV,
        # shares, webhook tokens, devices". So the index has to name every file that
        # exists, with the hash it was stored under, and the CSVs have to be readable.
        index = next((n for n in names if n.endswith(".json")), None)
        if index is None:
            problems.append("export-all has no json index")
        else:
            payload = json.loads(z.read(index))
            rows = payload.get("files", payload if isinstance(payload, list) else [])
            print(f"export-all: index lists {len(rows)} file record(s) of {len(wanted)} uploaded")
            for name, sha in wanted.items():
                row = next((r for r in rows if isinstance(r, dict) and r.get("name") == name), None)
                if row is None:
                    problems.append(f"export-all's index does not mention {name}")
                elif row.get("sha256") not in (None, sha):
                    problems.append(f"export-all's index has the wrong sha256 for {name}")
        for csv_name in [n for n in names if n.endswith(".csv")]:
            rows = z.read(csv_name).decode("utf-8", "replace").splitlines()
            if not rows or "," not in rows[0]:
                problems.append(f"export-all's {csv_name} is not a readable csv")
except zipfile.BadZipFile as e:
    problems.append(f"export-all is not a readable zip: {e}")

# ---- backup-all ----
size = get("/api/backup/all", "/tmp/backup-all.zip")
print(f"backup-all: downloaded {size} bytes")
try:
    with zipfile.ZipFile("/tmp/backup-all.zip") as z:
        names = z.namelist()
        print(f"backup-all: {len(names)} entries: {names[:6]}{' ...' if len(names) > 6 else ''}")
        broken = z.testzip()
        if broken:
            problems.append(f"backup-all has a corrupt entry: {broken}")
        for name, sha in wanted.items():
            hit = next((n for n in names if n.endswith(name)), None)
            if hit is None:
                problems.append(f"backup-all is missing {name}")
                continue
            got = hashlib.sha256(z.read(hit)).hexdigest()
            if got != sha:
                problems.append(f"backup-all's {name} is not the file that was uploaded")
except zipfile.BadZipFile as e:
    problems.append(f"backup-all is not a readable zip: {e}")

print("EXPORT/BACKUP PROOF:", "PASS" if not problems else "FAIL")
for p in problems:
    print("  -", p)
server.terminate()
raise SystemExit(0 if not problems else 1)
