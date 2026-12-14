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

import hashlib, json, os, shutil, socket, subprocess, time

B = "http://127.0.0.1:8902"
env = dict(os.environ, KFILES_DATA_DIR="/tmp/resumedata", KFILES_PASSWORD="respw",
           KFILES_SERVER_PORT="8902", KFILES_FTP_ENABLED="false")
subprocess.run(["pkill", "-f", "server/src/index.ts"])
time.sleep(1)
# A fresh data directory every run: the first run of this script left a file called
# resume.bin behind, and the next run stored "resume (2).bin", so the printed name was
# not the name the proof sent.
shutil.rmtree("/tmp/resumedata", ignore_errors=True)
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

# The acceptance item says "kill the connection mid-upload", so that is what happens:
# chunk 0 goes up whole, then chunk 1's request is announced at its full length and the
# socket is closed after half the body. A server that recorded a chunk it only half
# received would finish with a corrupt file, and the sha256 at the end would say so.
curl("-b", C, "-X", "PUT", "--data-binary", "@-",
     "-H", f"x-chunk-sha256: {hashlib.sha256(pieces[0]).hexdigest()}",
     f"{B}/api/upload/{uid}/0", data=pieces[0])

killed = 1
half = pieces[killed][: len(pieces[killed]) // 2]
head = (
    f"PUT /api/upload/{uid}/{killed} HTTP/1.1\r\n"
    f"Host: 127.0.0.1:8902\r\n"
    f"Cookie: {C}\r\n"
    f"x-chunk-sha256: {hashlib.sha256(pieces[killed]).hexdigest()}\r\n"
    f"Content-Length: {len(pieces[killed])}\r\n"
    "Connection: close\r\n\r\n"
).encode() + half
sock = socket.create_connection(("127.0.0.1", 8902))
sock.sendall(head)
sock.close()  # the connection dies with half of chunk 1 written
print(f"killed the connection after {len(half)} of {len(pieces[killed])} bytes of chunk {killed}")
time.sleep(1)

st = json.loads(curl("-b", C, f"{B}/api/upload/{uid}/state"))
have = st.get("received", [])
missing = [i for i in range(n) if i not in have]
print(f"after the interruption: server has {have}, still missing {missing}")
if killed in have:
    # The server took a chunk it never fully read. That is the failure this proof
    # exists to catch, so it is said out loud before the file comparison runs.
    print(f"WARNING: the server recorded chunk {killed} although only half of it arrived")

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
# A reloaded client asks what is missing and sends only that, which is what the loop
# above does: nothing here remembers the bytes it already sent.
ok = missing == [killed, n - 1] and killed not in have and len(back) == len(data) and same
print("RESUME PROOF:", "PASS" if ok else "FAIL")
raise SystemExit(0 if ok else 1)
