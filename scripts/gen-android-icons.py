#!/usr/bin/env python3
"""Generate the app's icon drawables from the web client's own icon set.

web/src/ui.ts holds the site's icons as inline SVG path data on a 24x24 grid with
a 1.4 stroke. This reads that table and writes one Android vector drawable per
icon into android/app/src/main/res/drawable/kf_<name>.xml, so the two clients
draw the same shapes. Regenerate with:

    python3 scripts/gen-android-icons.py

Never edit the generated kf_*.xml by hand: the next run overwrites it and the two
clients drift apart. If the app needs an icon the site does not have, add it to
the site's ICONS table or draw it separately under a different name.
"""
import json
import os
import pathlib
import re

ROOT = pathlib.Path(__file__).resolve().parent.parent
src = (ROOT / 'web/src/ui.ts').read_text()
block = src[src.index('const ICONS: Record<string, string> = {'):src.index('export function icon')]
pairs = re.findall(r'(\w+):\s*\'(.*?)\',\n', block, re.S)

def circle_to_path(cx, cy, r):
    return (f"M{cx-r},{cy} a{r},{r} 0 1,0 {2*r},0 a{r},{r} 0 1,0 {-2*r},0")

def rect_to_path(x, y, w, h, rx):
    if rx and float(rx) > 0:
        r = float(rx)
        return (f"M{x+r},{y} h{w-2*r} a{r},{r} 0 0 1 {r},{r} v{h-2*r} a{r},{r} 0 0 1 {-r},{r} "
                f"h{-(w-2*r)} a{r},{r} 0 0 1 {-r},{-r} v{-(h-2*r)} a{r},{r} 0 0 1 {r},{-r} z")
    return f"M{x},{y} h{w} v{h} h{-w} z"

def to_paths(svg):
    out = []
    for m in re.finditer(r'<circle[^>]*cx="([\d.]+)"[^>]*cy="([\d.]+)"[^>]*r="([\d.]+)"', svg):
        out.append(circle_to_path(*map(float, m.groups())))
    for m in re.finditer(r'<rect[^>]*x="([\d.]+)"[^>]*y="([\d.]+)"[^>]*width="([\d.]+)"[^>]*height="([\d.]+)"(?:[^>]*rx="([\d.]+)")?', svg):
        g = m.groups(); out.append(rect_to_path(float(g[0]), float(g[1]), float(g[2]), float(g[3]), float(g[4] or 0)))
    for m in re.finditer(r'<path[^>]*d="([^"]+)"', svg):
        out.append(m.group(1))
    return out

dest = str(ROOT / 'android/app/src/main/res/drawable')
os.makedirs(dest, exist_ok=True)
made = []
for name, svg in pairs:
    paths = to_paths(svg)
    if not paths:
        print('SKIP', name); continue
    body = '\n'.join(
        f'    <path\n        android:pathData="{p}"\n        android:strokeColor="#FF000000"\n'
        f'        android:strokeWidth="1.4"\n        android:strokeLineCap="round"\n'
        f'        android:strokeLineJoin="round"\n        android:fillColor="#00000000" />' for p in paths)
    xml = ('<?xml version="1.0" encoding="utf-8"?>\n'
           '<!-- Ported from the web client\'s own icon set in web/src/ui.ts, same 24x24 grid\n'
           '     and the same 1.4 stroke, so the two clients draw the same glyph. -->\n'
           '<vector xmlns:android="http://schemas.android.com/apk/res/android"\n'
           '    android:width="24dp"\n    android:height="24dp"\n'
           '    android:viewportWidth="24"\n    android:viewportHeight="24">\n'
           + body + '\n</vector>\n')
    open(f'{dest}/kf_{name}.xml', 'w').write(xml)
    made.append(name)
print('made', len(made), made)
