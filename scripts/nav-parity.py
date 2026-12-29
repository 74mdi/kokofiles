#!/usr/bin/env python3
"""The two clients' bars have to agree, and a difference has to be written down.

The app's bar was a hand-written list of five while the web's nav had six, and the comment
explaining the gap asserted something about the web that the web's source contradicted:
"the site keeps Webhooks behind Settings" (App.kt:102-104) against
`{ href: "/webhooks", ... }` in web/src/main.ts. Nothing checked, so nothing noticed, and a
comment that explains a decision by asserting a fact about another client expires quietly.

This reads both lists out of the source, prints them, and refuses when they differ. A
deliberate difference has to be listed in scripts/nav-exceptions.json with a reason; an
exception without one is refused too, because an unexplained exception is the comment again.

    python3 scripts/nav-parity.py [--repo DIR]
"""
import json
import os
import re
import sys

WEB = "web/src/main.ts"
APP = "android/app/src/main/java/com/kokofiles/app/ui/App.kt"
STRINGS = "android/app/src/main/res/values/strings.xml"
EXCEPTIONS = "scripts/nav-exceptions.json"


def web_bar(root):
    """(key, label) for each nav item, in order."""
    path = os.path.join(root, WEB)
    src = open(path, encoding="utf-8").read()
    block = re.search(r"const NAV = \[(.*?)\];", src, re.S)
    if not block:
        raise SystemExit(f"NAV not found in {WEB}: the parse is stale, fix it before trusting this check")
    items = []
    for href, label in re.findall(r'\{\s*href:\s*"/([^"]*)",\s*label:\s*"([^"]*)"', block.group(1)):
        items.append((href, label))
    return items


def app_bar(root):
    """(key, label) for each bar item, in order."""
    path = os.path.join(root, APP)
    src = open(path, encoding="utf-8").read()
    block = re.search(r"val items = listOf\((.*?)\n\s*\)", src, re.S)
    if not block:
        raise SystemExit(f"the bar's listOf( not found in {APP}: the parse is stale, fix it before trusting this check")
    keys = re.findall(r"Triple\(\s*Tab\.(\w+)", block.group(1))
    labels = {}
    strings_path = os.path.join(root, STRINGS)
    if os.path.exists(strings_path):
        strings = open(strings_path, encoding="utf-8").read()
        for k, v in re.findall(r'<string name="tab_(\w+)">([^<]*)</string>', strings):
            labels[k] = v
    return [(k.lower(), labels.get(k.lower(), k)) for k in keys]


def exceptions(root):
    path = os.path.join(root, EXCEPTIONS)
    if not os.path.exists(path):
        return []
    data = json.load(open(path, encoding="utf-8"))
    out = []
    for e in data.get("allowed", []):
        if not e.get("key") or not e.get("reason", "").strip():
            raise SystemExit(f"{EXCEPTIONS}: an entry has no key or no reason: {e}")
        out.append(e)
    return out


def main(argv):
    root = "."
    if "--repo" in argv:
        root = argv[argv.index("--repo") + 1]
    web = web_bar(root)
    app = app_bar(root)
    allowed = exceptions(root)

    print(f"web  ({len(web)}): " + ", ".join(f"{k}" for k, _ in web))
    print(f"app  ({len(app)}): " + ", ".join(f"{k}" for k, _ in app))

    problems = []
    web_keys = [k for k, _ in web]
    app_keys = [k for k, _ in app]
    for key in web_keys:
        if key in app_keys:
            continue
        ok = [e for e in allowed if e["key"] == key and e.get("where", "web") == "web"]
        if ok:
            print(f"allowed: {key} is on the web bar and not the app's - {ok[0]['reason']}")
        else:
            problems.append(f"{key} is in the web bar and not in the app's")
    for key in app_keys:
        if key in web_keys:
            continue
        ok = [e for e in allowed if e["key"] == key and e.get("where", "app") == "app"]
        if ok:
            print(f"allowed: {key} is on the app bar and not the web's - {ok[0]['reason']}")
        else:
            problems.append(f"{key} is in the app bar and not in the web's")
    # Order matters too: the bars are read in the same direction by the same person.
    shared_web = [k for k in web_keys if k in app_keys]
    shared_app = [k for k in app_keys if k in web_keys]
    if shared_web != shared_app:
        problems.append(f"the shared items are in a different order: web {shared_web}, app {shared_app}")

    if problems:
        print("NAV PARITY FAILED: " + "; ".join(problems))
        print("  a deliberate difference belongs in " + EXCEPTIONS + " with a reason")
        return 1
    print(f"NAV PARITY OK: {len(shared_web)} shared item(s) in the same order")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))
