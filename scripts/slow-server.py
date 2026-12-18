"""A server that answers, eventually.

Listens on 8799 and forwards every request to the real server on 8787, but waits before
sending each response, so the window can be photographed while a request is in flight.
"""
import http.server
import os
import socketserver
import time
import urllib.request
import sys

UPSTREAM = "http://127.0.0.1:8787"
DELAY = float(sys.argv[1]) if len(sys.argv) > 1 else 3.0
# A negative delay means "accept the connection and never answer", which is the server a
# person actually meets when a host is up but its process is wedged.
HANG = DELAY < 0
# Seconds to pause between pieces of a response body. Zero sends it in one go, which on
# loopback means the whole file lands inside a single 400 ms probe tick and no bar is ever
# seen moving; a body trickled over a few seconds is what a person on a bad line meets.
BODY = float(os.environ.get("KF_SLOW_BODY", "0"))
# Delay only requests whose path contains this text, so a probe can load the folder at full
# speed and then be watched waiting on one particular request.
ONLY = os.environ.get("KF_SLOW_ONLY", "")
# Answer every request with this status and a small body, to see what the window says when
# the server refuses. Zero forwards normally.
STUB = int(os.environ.get("KF_STUB_STATUS", "0"))


class Slow(http.server.BaseHTTPRequestHandler):
    protocol_version = "HTTP/1.1"

    def _forward(self, method):
        if STUB:
            body = b'{"error":"the stub server refused this"}'
            self.send_response(STUB)
            self.send_header("content-type", "application/json")
            self.send_header("content-length", str(len(body)))
            self.end_headers()
            self.wfile.write(body)
            return
        length = int(self.headers.get("content-length") or 0)
        body = self.rfile.read(length) if length else None
        req = urllib.request.Request(
            UPSTREAM + self.path, data=body, method=method
        )
        for k, v in self.headers.items():
            if k.lower() in ("host", "connection", "content-length"):
                continue
            req.add_header(k, v)
        try:
            with urllib.request.urlopen(req, timeout=30) as resp:
                payload = resp.read()
                status = resp.status
                headers = list(resp.headers.items())
        except urllib.error.HTTPError as err:
            payload = err.read()
            status = err.code
            headers = list(err.headers.items())
        except Exception as err:  # noqa: BLE001
            payload = str(err).encode()
            status = 502
            headers = [("content-type", "text/plain")]
        if HANG:
            while True:
                time.sleep(3600)
        if not ONLY or ONLY in self.path:
            time.sleep(DELAY)
        self.send_response(status)
        for k, v in headers:
            if k.lower() in ("content-length", "transfer-encoding", "connection"):
                continue
            self.send_header(k, v)
        self.send_header("content-length", str(len(payload)))
        self.end_headers()
        if BODY > 0 and payload:
            step = max(1, len(payload) // 8)
            for i in range(0, len(payload), step):
                self.wfile.write(payload[i : i + step])
                self.wfile.flush()
                if i + step < len(payload):
                    time.sleep(BODY)
        else:
            self.wfile.write(payload)

    def do_GET(self):
        self._forward("GET")

    def do_POST(self):
        self._forward("POST")

    def do_DELETE(self):
        self._forward("DELETE")

    def do_PATCH(self):
        self._forward("PATCH")

    def do_PUT(self):
        # Uploads go out as PUT. Without this the proxy answered 501 and the window said
        # "Request failed (501)", which is the proxy's fault, not the client's.
        self._forward("PUT")

    def do_HEAD(self):
        self._forward("HEAD")

    def log_message(self, *_args):
        pass


class Threaded(socketserver.ThreadingMixIn, http.server.HTTPServer):
    daemon_threads = True
    allow_reuse_address = True


if __name__ == "__main__":
    ThreadingServer = Threaded(("127.0.0.1", 8799), Slow)
    print(f"slow server on 8799, {DELAY}s behind {UPSTREAM}", flush=True)
    ThreadingServer.serve_forever()
