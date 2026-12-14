#!/usr/bin/env python3
"""Proof that one curl uploads a file and the webhook it fires verifies.

The acceptance item is "one curl uploads a file and the outbound event verifies its
signature". So this starts the real server with a local listener as the webhook
endpoint, uploads a file with a single curl, catches the delivery, and checks the
signature with an implementation that is not the server's: HMAC-SHA256 over
"{id}.{timestamp}.{body}" with the whsec_ secret, base64. A tampered body must fail the
same check, or the check proves nothing.

    python3 scripts/proof-webhook.py
"""

import base64, hashlib, hmac, http.server, json, os, shutil, subprocess, threading, time

B = "http://127.0.0.1:8906"
PORT = 8907
received = []


class Catcher(http.server.BaseHTTPRequestHandler):
    def do_POST(self):
        length = int(self.headers.get("content-length", 0))
        body = self.rfile.read(length).decode()
        received.append({
            "id": self.headers.get("webhook-id", ""),
            "timestamp": self.headers.get("webhook-timestamp", ""),
            "signature": self.headers.get("webhook-signature", ""),
            "body": body,
        })
        self.send_response(200)
        self.end_headers()
        self.wfile.write(b"ok")

    def log_message(self, *a):
        pass


# Port 0: the OS picks a free one. A fixed port collides with whatever the last killed
# run left listening, and that failure looks like a webhook problem when it is not.
catcher = http.server.ThreadingHTTPServer(("127.0.0.1", 0), Catcher)
PORT = catcher.server_address[1]
threading.Thread(target=catcher.serve_forever, daemon=True).start()

env = dict(os.environ, KFILES_DATA_DIR="/tmp/hookdata", KFILES_PASSWORD="hookpw",
           KFILES_SERVER_PORT="8906", KFILES_FTP_ENABLED="false",
           KFILES_WEBHOOKS_ALLOW_PRIVATE_TARGETS="true")
subprocess.run(["pkill", "-f", "server/src/index.ts"])
time.sleep(1)
shutil.rmtree("/tmp/hookdata", ignore_errors=True)
server = subprocess.Popen(["bun", "run", "server/src/index.ts"], env=env,
                          stdout=open("/tmp/hook.log", "w"), stderr=subprocess.STDOUT,
                          start_new_session=True)
for _ in range(80):
    if subprocess.run(["curl", "-s", "-o", "/dev/null", "-w", "%{http_code}", B + "/api/health"],
                      capture_output=True, text=True).stdout == "200":
        break
    time.sleep(0.5)

login = subprocess.run(["curl", "-s", "-i", "-X", "POST", "-H", "content-type: application/json",
                        "-d", '{"password":"hookpw"}', B + "/api/auth/login"],
                       capture_output=True, text=True).stdout
C = [l for l in login.splitlines() if l.lower().startswith("set-cookie")][0].split(";")[0].split(": ", 1)[1]

made = json.loads(subprocess.run(
    ["curl", "-s", "-b", C, "-X", "POST", "-H", "content-type: application/json", "-d",
     json.dumps({"name": "proof", "url": f"http://127.0.0.1:{PORT}/hook", "events": ["file.uploaded"]}),
     B + "/api/webhooks/endpoints"], capture_output=True, text=True).stdout)
secret = made.get("secret", "")
print("endpoint created, secret", secret[:12] + "..." if secret else "MISSING")

# One curl, one file: the whole upload in a single request.
payload = b"one curl, one webhook\n"
open("/tmp/one-curl.txt", "wb").write(payload)
sha = hashlib.sha256(payload).hexdigest()
res = subprocess.run(
    ["curl", "-s", "-b", C, "-X", "POST", "-F", "file=@/tmp/one-curl.txt", f"{B}/api/files/raw"],
    capture_output=True, text=True)
print("curl upload answered", res.stdout[:120])
try:
    uploaded_id = json.loads(res.stdout)["file"]["id"]
except Exception:
    uploaded_id = ""

deadline = time.time() + 30
while time.time() < deadline and not received:
    time.sleep(0.5)

problems = []
if not received:
    problems.append("no webhook delivery arrived within 30 seconds")
else:
    d = received[0]
    body = d["body"]
    print(f"delivery: id={d['id']} ts={d['timestamp']} signature={d['signature'][:18]}...")
    print(f"delivery body: {body[:160]}")
    event = json.loads(body)
    # The envelope is {type, timestamp, data}: the type names the event, and data names
    # the file the upload created, which is what a bot acts on.
    if event.get("type") != "file.uploaded":
        problems.append(f"the delivery is not a file.uploaded event, it is {event.get('type')!r}")
    data = event.get("data") or {}
    print(f"delivery names file {data.get('fileId')} in folder {data.get('path', data.get('folderId'))}")
    if uploaded_id and data.get("fileId") != uploaded_id:
        problems.append(f"the delivery names {data.get('fileId')} but the upload created {uploaded_id}")
    if not data.get("fileId"):
        problems.append("the delivery does not name a file")

    # The independent check: HMAC over "{id}.{timestamp}.{body}" with the whsec_ secret.
    raw = secret[len("whsec_"):] if secret.startswith("whsec_") else secret
    key = base64.b64decode(raw)
    mac = hmac.new(key, f"{d['id']}.{d['timestamp']}.{body}".encode(), hashlib.sha256).digest()
    expected = "v1," + base64.b64encode(mac).decode()
    ok = any(part.strip() == expected for part in d["signature"].split(" "))
    print("independent signature check:", "PASS" if ok else "FAIL")
    if not ok:
        problems.append("the signature does not verify with an independent HMAC implementation")

    tampered = hmac.new(key, f"{d['id']}.{d['timestamp']}.{body} + tampered".encode(), hashlib.sha256).digest()
    tampered_sig = "v1," + base64.b64encode(tampered).decode()
    if tampered_sig == d["signature"]:
        problems.append("a tampered body produced the same signature, so the check proves nothing")
    else:
        print("tampered body gives a different signature: PASS")

print("WEBHOOK PROOF:", "PASS" if not problems else "FAIL")
for p in problems:
    print("  -", p)
server.terminate()
catcher.shutdown()
raise SystemExit(0 if not problems else 1)
