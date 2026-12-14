#!/usr/bin/env python3
"""Proof that two clients sending the same chunk of one upload do not break it.

The app can have two uploads of the same file in flight: the share intake starts one and
the queue re-enqueues the same task on launch. With a shared `n.part` per chunk the first
rename wins and the second throws ENOENT, which reached the phone as "The server hit an
error handling that request". This sends the same chunk twice, at the same time, and then
finishes the upload and compares the bytes.

    python3 scripts/proof-concurrent-chunks.py
"""

import hashlib, json, os, shutil, subprocess, threading, time

B = "http://127.0.0.1:8910"
env = dict(os.environ, KFILES_DATA_DIR="/tmp/concurrentdata", KFILES_PASSWORD="ccpw",
           KFILES_SERVER_PORT="8910", KFILES_FTP_ENABLED="false")
subprocess.run(["pkill", "-f", "server/src/index.ts"])
time.sleep(1)
shutil.rmtree("/tmp/concurrentdata", ignore_errors=True)
server = subprocess.Popen(["bun", "run", "server/src/index.ts"], env=env,
                          stdout=open("/tmp/concurrent.log", "w"), stderr=subprocess.STDOUT,
                          start_new_session=True)
for _ in range(80):
    if subprocess.run(["curl", "-s", "-o", "/dev/null", "-w", "%{http_code}", B + "/api/health"],
                      capture_output=True, text=True).stdout == "200":
        break
    time.sleep(0.5)

login = subprocess.run(["curl", "-s", "-i", "-X", "POST", "-H", "content-type: application/json",
                        "-d", '{"password":"ccpw"}', B + "/api/auth/login"],
                       capture_output=True, text=True).stdout
C = [l for l in login.splitlines() if l.lower().startswith("set-cookie")][0].split(";")[0].split(": ", 1)[1]

data = os.urandom(600_000)
sha = hashlib.sha256(data).hexdigest()
init = json.loads(subprocess.run(
    ["curl", "-s", "-b", C, "-X", "POST", "-H", "content-type: application/json", "-d",
     json.dumps({"path": "/", "name": "twice.bin", "size": len(data), "sha256": sha, "chunk_size": 262144}),
     B + "/api/upload/init"], capture_output=True, text=True).stdout)
uid = init["id"]
chunk = data[:262144]
results = []

def put():
    r = subprocess.run(["curl", "-s", "-o", "/dev/null", "-w", "%{http_code}", "-b", C, "-X", "PUT",
                        "--data-binary", "@-", "-H", f"x-chunk-sha256: {hashlib.sha256(chunk).hexdigest()}",
                        f"{B}/api/upload/{uid}/0"], input=chunk, capture_output=True)
    results.append(r.stdout.decode().strip())

threads = [threading.Thread(target=put) for _ in range(2)]
for t in threads: t.start()
for t in threads: t.join()
print("two simultaneous writes of chunk 0 answered:", results)

rest = [data[i:i + 262144] for i in range(262144, len(data), 262144)]
for i, piece in enumerate(rest, start=1):
    subprocess.run(["curl", "-s", "-b", C, "-X", "PUT", "--data-binary", "@-",
                    "-H", f"x-chunk-sha256: {hashlib.sha256(piece).hexdigest()}",
                    f"{B}/api/upload/{uid}/{i}"], input=piece, capture_output=True)

fin = json.loads(subprocess.run(["curl", "-s", "-b", C, "-X", "POST", f"{B}/api/upload/{uid}/finish"],
                                capture_output=True, text=True).stdout)
back = subprocess.run(["curl", "-s", "-b", C, f"{B}/api/files/{fin['file']['id']}"], capture_output=True).stdout
same = hashlib.sha256(back).hexdigest() == sha
print(f"finished {len(back)} bytes, byte-identical: {same}")
ok = all(r == "200" for r in results) and same
print("CONCURRENT CHUNK PROOF:", "PASS" if ok else "FAIL")
server.terminate()
raise SystemExit(0 if ok else 1)
