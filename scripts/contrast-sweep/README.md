# contrast-sweep

The measurement behind the contrast and layout numbers in `docs/design-audit-web.md`.
Everything here reads a running client and reports what it painted; nothing in `web/` or
`server/` is changed by it.

## Run it

```bash
bash scripts/contrast-sweep/run.sh contrast scripts/contrast-sweep/spec-contrast.json /tmp/measure
```

That starts a server on port 8910 with a known set of files (six files including a
95-character name and two JPEGs, three folders, three shares, a webhook token, an endpoint
and one trashed file), signs in, starts headless Chrome on port 9223, measures, prints the
table and kills both. Needs `bun`, `curl`, `jq`, `node` and `python3` with Pillow, and
nothing outside `/tmp` is written.

`capture` mode takes the same arguments and records geometry instead of contrast:

```bash
bash scripts/contrast-sweep/run.sh capture scripts/contrast-sweep/spec-nav.json  /tmp/nav
bash scripts/contrast-sweep/run.sh capture scripts/contrast-sweep/spec-zoom.json /tmp/zoom
```

## What each file does

- `contrast.mjs` walks every visible element that owns text, screenshots the page, and
  records each element's box in device pixels. `contrast.py` crops each box out of the
  screenshot and takes the darkest pixel as the ink and the lightest as the paper, so the
  ratio is what the screen shows rather than what the stylesheet claims. Small text that
  never reaches its token colour because of antialiasing therefore scores as it reads.
- `capture.mjs` records geometry for one interaction state: viewport and zoom, horizontal
  overflow (`scrollWidth - innerWidth`) and the widest element, how the six phone tabs
  rendered (labels shown, hidden, truncated, named), the counts a state check needs
  (sheets, notices, toasts, rows) and the computed colours behind each probed element.
- `spec-contrast.json`, `spec-nav.json`, `spec-zoom.json` and `spec-dark.json` are the page
  sets the audit quotes. The dark one starts with a setup page that presses the app's own
  Dark button, because writing `data-theme` by hand is undone by the next appearance pass;
  its first item is that setup and is not part of the result. Add a page by adding an object: `{ "name", "path", "width", "height", "zoom" }`,
  plus `"script"` to run JavaScript in the page first or `"focusSelector"`/`"keys"` in
  capture mode to put a real focus ring on the screen.

## Reading the output

`contrast.py` prints, per page, how many text elements it measured, how many are under
4.5:1, and the five worst with size, weight, text and selector. A box that runs past the
viewport edge, or a crop that comes back a single flat colour, is counted as not
measurable instead of being reported as a failure: a button half below the fold is a
missing measurement, not a 1.00:1 label.
