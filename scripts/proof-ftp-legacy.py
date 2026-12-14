#!/usr/bin/env python3
"""What survives from FTP uploads made before the hash fix.

Every FTP upload used to be recorded with `e3b0c442…`, the sha256 of an empty string,
and `ingestFile` keys the stored blob by that hash. So two different files uploaded over
FTP could collapse onto one blob: the second was treated as a duplicate of the first and
its record pointed at the first file's bytes.

This writes three files into a scratch store using the build from before the fix, then
starts the current build on the same store and compares what each record downloads
against the bytes that were sent. It repairs nothing and deletes nothing: it reports.

    python3 scripts/proof-ftp-legacy.py <path-to-a-worktree-of-aa5e0d7~1>
"""

import hashlib, io, json, os, shutil, subprocess, sys, time
from ftplib import FTP

LEGACY = sys.argv[1] if len(sys.argv) > 1 else "/tmp/kfiles-prefix"
DATA = "/tmp/ftplegacy-data"
HTTP = "http://127.0.0.1:8911"
FTP_PORT = 2123
env = dict(os.environ, KFILES_DATA_DIR=DATA, KFILES_PASSWORD="lgpw", KFILES_SERVER_PORT="8911",
           KFILES_FTP_ENABLED="true", KFILES_FTP_PORT=str(FTP_PORT), KFILES_FTP_USER="kfiles",
           KFILES_FTP_PASSWORD="lgpw", KFILES_FTP_PASV_HOST="127.0.0.1",
           KFILES_FTP_PASV_MIN="30400", KFILES_FTP_PASV_MAX="30460")


def boot(cwd):
    subprocess.run(["pkill", "-f", "server/src/index.ts"])
    time.sleep(1)
    proc = subprocess.Popen(["bun", "run", "server/src/index.ts"], cwd=cwd, env=env,
                            stdout=open("/tmp/ftplegacy.log", "a"), stderr=subprocess.STDOUT,
                            start_new_session=True)
    for _ in range(80):
        if subprocess.run(["curl", "-s", "-o", "/dev/null", "-w", "%{http_code}", HTTP + "/api/health"],
                          capture_output=True, text=True).stdout == "200":
            return proc
        time.sleep(0.5)
    raise SystemExit("the server did not come up")


shutil.rmtree(DATA, ignore_errors=True)
sends = [
    ("one.bin", os.urandom(200_000)),
    ("two.bin", os.urandom(200_000)),
    ("one.bin", os.urandom(150_000)),  # same name, different bytes
]

print("--- the build from before the fix writes the store")
boot(LEGACY)
ftp = FTP()
ftp.connect("127.0.0.1", FTP_PORT, timeout=20)
ftp.login("kfiles", "lgpw")
for name, payload in sends:
    ftp.storbinary(f"STOR {name}", io.BytesIO(payload))
    print(f"sent {name}: {len(payload)} bytes, sha256 {hashlib.sha256(payload).hexdigest()[:16]}...")
ftp.quit()
subprocess.run(["pkill", "-f", "server/src/index.ts"])
time.sleep(1)

print("--- the current build reads the same store")
boot(os.getcwd())
login = subprocess.run(["curl", "-s", "-i", "-X", "POST", "-H", "content-type: application/json",
                        "-d", '{"password":"lgpw"}', HTTP + "/api/auth/login"],
                       capture_output=True, text=True).stdout
C = [l for l in login.splitlines() if l.lower().startswith("set-cookie")][0].split(";")[0].split(": ", 1)[1]
listing = json.loads(subprocess.run(["curl", "-s", "-b", C, f"{HTTP}/api/files?path=/"],
                                    capture_output=True, text=True).stdout)
rows = listing.get("files", listing) if isinstance(listing, dict) else listing
print(f"the store lists {len(rows)} file record(s): {[r.get('name') for r in rows]}")

# What each name should hold: the last send of that name wins, which is what an
# overwrite means. A record is only intact if it holds ITS OWN file, not merely some file
# that was sent: two records pointing at one blob is the failure this exists to find.
expected = {}
for name, payload in sends:
    expected[name] = hashlib.sha256(payload).hexdigest()

survived, damaged = [], []
for row in rows:
    name = row.get("name")
    stored = row.get("sha256")
    body = subprocess.run(["curl", "-s", "-b", C, f"{HTTP}/api/files/{row['id']}"], capture_output=True).stdout
    got = hashlib.sha256(body).hexdigest()
    want = expected.get(name)
    if want == got:
        survived.append((name, len(body)))
        print(f"{name}: {len(body)} bytes — holds its own bytes")
        continue
    # Which of the sends is this, if any: an earlier send of the same name means an
    # overwrite that never took effect, another name's send means two records sharing one
    # blob.
    which = next(((i, n, len(p)) for i, (n, p) in enumerate(sends, start=1)
                  if hashlib.sha256(p).hexdigest() == got), None)
    damaged.append((name, len(body), which, stored))
    if which is None:
        why = "it holds bytes that were never sent"
    elif which[1] == name:
        why = f"it holds send #{which[0]} of {name} ({which[2]} bytes), so the later send never took effect"
    else:
        why = f"it holds send #{which[0]}, which was {which[1]} ({which[2]} bytes)"
    print(f"{name}: {len(body)} bytes — NOT its own bytes; {why} (recorded hash {str(stored)[:16]}...)")

# The same-name case is the interesting one: two sends of one.bin, one record.
same_name = [s for s in sends if s[0] == "one.bin"]
print()
print(f"same-name sends: {len(same_name)}, records with that name: {len([r for r in rows if r.get('name')=='one.bin'])}")
print("FTP LEGACY STORE:", "PASS (every record holds its own bytes)" if not damaged else "DAMAGED")
for name, size, which, stored in damaged:
    held = f"send #{which[0]} ({which[1]}, {which[2]} bytes)" if which else "bytes that were never sent"
    print(f"  - {name} ({size} bytes) holds {held}, recorded under hash {str(stored)[:16]}...")
if damaged:
    print("  Nothing was repaired or deleted: this reports the state of the store as it is.")
subprocess.run(["pkill", "-f", "server/src/index.ts"])
raise SystemExit(0 if not damaged else 1)
