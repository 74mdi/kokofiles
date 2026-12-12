#!/usr/bin/env python3
"""Proof that an interrupted upload resumes, with numbers instead of a green tick.

Starts a server on 8902 with a throwaway data dir, opens a three-chunk upload, sends
two chunks, asks the server what it still needs, sends only that, finishes, downloads
and compares the bytes. The output is the evidence: which chunks the server had, which
it was missing, and whether the file that came back is the file that went up.

    python3 scripts/proof-resume.py

It is not part of `bun run bench` because it is a correctness proof, not a budget: bench
prints numbers against thresholds, this prints PASS or FAIL against the acceptance
item "an interrupted upload resumes".
"""

import hashlib, json, os, subprocess, time

B = "http://127.0.0.1:8902"
env = dict(os.environ, KFILES_DATA_DIR="/tmp/resumedata", KFILES_PASSWORD="respw",
           KFILES_SERVER_PORT="8902", KFILES_FTP_ENABLED="false")
subprocess.run(["pkill", "-f", "server/src/index.ts"])
time.sleep(1)
subprocess.Popen(["bun", "run", "server/src/index.ts"], env=env,
                 stdout=open("/tmp/resume.log", "w"), stderr=subprocess.STDOUT,
                 start_new_session=True)
for _ in range(60):
    code = subprocess.run(["curl", "-s", "-o", "/dev/null", "-w", "%{http_code}", B + "/api/health"],
                          capture_output=True, text=True).stdout
    if code == "200":
        break
    time.sleep(0.5)


def curl(*args, data=None):
    return subprocess.run(["curl", "-s"] + list(args), input=data, capture_output=True).stdout


login = subprocess.run(["curl", "-s", "-i", "-X", "POST", "-H", "content-type: application/json",
                        "-d", '{"password":"respw"}', B + "/api/auth/login"],
                       capture_output=True, text=True).stdout
C = [l for l in login.splitlines() if l.lower().startswith("set-cookie")][0].split(";")[0].split(": ", 1)[1]

data = os.urandom(700_000)
sha = hashlib.sha256(data).hexdigest()
init = json.loads(curl("-b", C, "-X", "POST", "-H", "content-type: application/json", "-d",
                       json.dumps({"path": "/", "name": "resume.bin", "size": len(data),
                                   "sha256": sha, "chunk_size": 262144}), B + "/api/upload/init"))
uid, n, size = init["id"], init["chunk_count"], init["chunk_size"]
print(f"init: id={uid} chunks={n} chunk_size={size} size={len(data)}")
pieces = [data[i * size:(i + 1) * size] for i in range(n)]

for i in range(n - 1):
    curl("-b", C, "-X", "PUT", "--data-binary", "@-",
         "-H", f"x-chunk-sha256: {hashlib.sha256(pieces[i]).hexdigest()}",
         f"{B}/api/upload/{uid}/{i}", data=pieces[i])

st = json.loads(curl("-b", C, f"{B}/api/upload/{uid}/state"))
have = st.get("received", [])
missing = [i for i in range(n) if i not in have]
print(f"after the interruption: server has {have}, still missing {missing}")

for i in missing:
    curl("-b", C, "-X", "PUT", "--data-binary", "@-",
         "-H", f"x-chunk-sha256: {hashlib.sha256(pieces[i]).hexdigest()}",
         f"{B}/api/upload/{uid}/{i}", data=pieces[i])

fin = json.loads(curl("-b", C, "-X", "POST", f"{B}/api/upload/{uid}/finish"))
f = fin.get("file", {})
print(f"finish: name={f.get('name')} size={f.get('size')} sha256={f.get('sha256')}")
back = subprocess.run(["curl", "-s", "-b", C, f"{B}/api/files/{f.get('id')}"], capture_output=True).stdout
same = hashlib.sha256(back).hexdigest() == sha
print(f"downloaded {len(back)} bytes, byte-identical to the upload: {same}")
ok = missing == [n - 1] and len(back) == len(data) and same
print("RESUME PROOF:", "PASS" if ok else "FAIL")
raise SystemExit(0 if ok else 1)
