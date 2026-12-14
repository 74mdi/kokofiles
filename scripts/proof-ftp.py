#!/usr/bin/env python3
"""Proof that FTP round-trips a file through the server's own listener.

The acceptance item says "FTP round-trips a file, through the Bun.listen server, not a
mock", so this starts the real server with its FTP listener on, puts a file up over FTP,
reads it back over FTP, and then asks the HTTP API for the same file: if the two agree
byte for byte, the FTP path and the app's storage are the same store.

    python3 scripts/proof-ftp.py
"""

import hashlib, io, json, os, shutil, subprocess, time
from ftplib import FTP

B = "http://127.0.0.1:8905"
FTP_PORT = 2122
env = dict(os.environ, KFILES_DATA_DIR="/tmp/ftpdata", KFILES_PASSWORD="ftppw",
           KFILES_SERVER_PORT="8905", KFILES_FTP_ENABLED="true", KFILES_FTP_PORT=str(FTP_PORT),
           KFILES_FTP_USER="kfiles", KFILES_FTP_PASSWORD="ftppw",
           KFILES_FTP_PASV_HOST="127.0.0.1", KFILES_FTP_PASV_MIN="30200", KFILES_FTP_PASV_MAX="30260")
subprocess.run(["pkill", "-f", "server/src/index.ts"])
time.sleep(1)
shutil.rmtree("/tmp/ftpdata", ignore_errors=True)
server = subprocess.Popen(["bun", "run", "server/src/index.ts"], env=env,
                          stdout=open("/tmp/ftp.log", "w"), stderr=subprocess.STDOUT,
                          start_new_session=True)
for _ in range(80):
    if subprocess.run(["curl", "-s", "-o", "/dev/null", "-w", "%{http_code}", B + "/api/health"],
                      capture_output=True, text=True).stdout == "200":
        break
    time.sleep(0.5)
time.sleep(1)

problems = []
payload = os.urandom(300_000)
sha = hashlib.sha256(payload).hexdigest()

ftp = FTP()
ftp.connect("127.0.0.1", FTP_PORT, timeout=20)
ftp.login("kfiles", "ftppw")
print("ftp: logged in,", ftp.getwelcome())

ftp.mkd("/ftpdir")
print("ftp: made /ftpdir")
ftp.cwd("/ftpdir")
ftp.storbinary("STOR roundtrip.bin", io.BytesIO(payload))
print(f"ftp: stored roundtrip.bin, {len(payload)} bytes")
listing = ftp.nlst()
print("ftp: listing is", listing)
if "roundtrip.bin" not in listing:
    problems.append("the file is not in the FTP listing after STOR")

back = io.BytesIO()
ftp.retrbinary("RETR roundtrip.bin", back.write)
got = back.getvalue()
print(f"ftp: read back {len(got)} bytes, sha256 {hashlib.sha256(got).hexdigest()[:16]}...")
if hashlib.sha256(got).hexdigest() != sha:
    problems.append("the bytes read back over FTP are not the bytes sent")
ftp.quit()

# The same file through HTTP: one store, not two.
login = subprocess.run(["curl", "-s", "-i", "-X", "POST", "-H", "content-type: application/json",
                        "-d", '{"password":"ftppw"}', B + "/api/auth/login"],
                       capture_output=True, text=True).stdout
C = [l for l in login.splitlines() if l.lower().startswith("set-cookie")][0].split(";")[0].split(": ", 1)[1]
listing = json.loads(subprocess.run(["curl", "-s", "-b", C, f"{B}/api/files?path=/ftpdir"],
                                    capture_output=True, text=True).stdout)
rows = listing.get("files", listing) if isinstance(listing, dict) else listing
row = next((r for r in rows if r.get("name") == "roundtrip.bin"), None)
if row is None:
    problems.append("the file FTP stored is not in the API's listing for /ftpdir")
else:
    print(f"http: /ftpdir lists roundtrip.bin at {row.get('size')} bytes, sha256 {str(row.get('sha256'))[:16]}...")
    if row.get("sha256") not in (None, sha):
        problems.append("the API's record of the FTP upload has a different sha256")
    subprocess.run(["curl", "-s", "-b", C, "-o", "/tmp/ftp-back.bin", f"{B}/api/files/{row['id']}"], check=True)
    http_bytes = open("/tmp/ftp-back.bin", "rb").read()
    if hashlib.sha256(http_bytes).hexdigest() != sha:
        problems.append("the bytes the API serves for the FTP upload are not the bytes sent")

print("FTP PROOF:", "PASS" if not problems else "FAIL")
for p in problems:
    print("  -", p)
server.terminate()
raise SystemExit(0 if not problems else 1)
