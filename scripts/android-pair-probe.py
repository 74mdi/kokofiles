#!/usr/bin/env python3
"""What the device list says a device is.

The server used to fill the platform in with "android" for every claim that did not send one,
so every device read Android - including a row somebody had named iPhone - and the web showed
the same wrong word. The app now sends the field, and the server records "unknown" when a
client says nothing instead of guessing.

This prints both rows: the one the app's own pairing made, and the one a claim that omits the
platform leaves behind. It refuses when the silent claim comes back labelled "android", which
is the guess this exists to stop.

    python3 scripts/android-pair-probe.py http://127.0.0.1:8787 'kf_session=...'
"""
import json
import sys
import urllib.request

SILENT = "claim with no platform"


def call(url, cookie, method="GET", body=None):
    data = json.dumps(body).encode() if body is not None else None
    req = urllib.request.Request(url, data=data, method=method)
    if cookie:
        req.add_header("cookie", cookie)
    if data is not None:
        req.add_header("content-type", "application/json")
    with urllib.request.urlopen(req, timeout=15) as r:
        return json.loads(r.read().decode())


def main(argv):
    if len(argv) < 3:
        print(__doc__)
        return 2
    base, cookie = argv[1], argv[2]
    problems = []
    try:
        code = call(base + "/api/pair/qr", cookie, "POST", {})["code"]
        call(base + "/api/pair/claim", "", "POST", {"code": code, "name": SILENT})
        devices = call(base + "/api/devices", cookie)["devices"]
    except Exception as e:  # noqa: BLE001 - the sentence is the point
        print(f"PAIR PLATFORM FAILED: the probe could not run ({e}), so there is no evidence for what a device row says")
        return 1

    for d in devices:
        print(f"device row: {d['name']} platform={d['platform']}")

    silent = [d for d in devices if d["name"] == SILENT]
    if not silent:
        problems.append("the claim that sent no platform left no device row")
    else:
        got = silent[0]["platform"]
        print(f"claim without a platform recorded: platform={got}")
        if got == "android":
            problems.append('a claim that sent no platform was recorded as "android", which is the guess this exists to stop')
    if not [d for d in devices if d["name"] != SILENT]:
        problems.append("the app's own pairing left no device row, so nothing here shows what the app sends")

    if problems:
        print("PAIR PLATFORM FAILED: " + "; ".join(problems))
        return 1
    print("PAIR PLATFORM OK: the app's row and the silent claim's row are both in the list")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))
