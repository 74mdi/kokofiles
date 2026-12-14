// Design audit capture: screenshot a page at a given viewport, zoom and interaction
// state, and dump the geometry and painted colours a contrast or focus check needs.
//
//   node capture.mjs <base> <cookie> <outdir> <spec.json>
//
// spec item: {
//   name, path, width, height?, zoom?, wait?,
//   keys?: n        real Tab presses, so :focus-visible applies like it does to a person
//   script?: "js"   run in the page before measuring
//   nocookie?: true start signed out
// }
// Zoom is real browser zoom: the layout viewport shrinks by the factor and the render
// scale rises, which is what Ctrl+plus does to the page. `mobile` stays off whenever the
// zoom is not 1, or Chrome adds a visual-viewport scale and the rects stop mapping onto
// the screenshot.
import { writeFileSync, mkdirSync, readFileSync } from "node:fs";
import { join } from "node:path";

const [base, cookie, outdir, specPath] = process.argv.slice(2);
const spec = JSON.parse(readFileSync(specPath, "utf8"));
mkdirSync(outdir, { recursive: true });

const tab = await (await fetch("http://127.0.0.1:9223/json/new?about:blank", { method: "PUT" })).json();
const ws = new WebSocket(tab.webSocketDebuggerUrl);
let id = 0;
const pending = new Map();
const send = (m, p = {}) =>
  new Promise((res) => {
    const i = ++id;
    pending.set(i, res);
    ws.send(JSON.stringify({ id: i, method: m, params: p }));
  });
await new Promise((r) => ws.addEventListener("open", r));
ws.addEventListener("message", (e) => {
  const m = JSON.parse(e.data);
  if (m.id && pending.has(m.id)) {
    pending.get(m.id)(m.result);
    pending.delete(m.id);
  }
});

// The tab is created in the background, where requestAnimationFrame is throttled: a route
// transition's 180 ms cross-fade never advances, so the outgoing page stays painted under
// the new one and a screenshot of a failed screen showed the previous screen behind it.
await send("Page.bringToFront");
await send("Page.enable");
await send("Runtime.enable");
await send("Network.enable");

const setCookie = async () => {
  const [n, ...r] = cookie.split("=");
  await send("Network.setCookie", { name: n, value: r.join("="), domain: "127.0.0.1", path: "/" });
};

const measure = `(() => {
  const out = { width: innerWidth, height: innerHeight, dpr: devicePixelRatio, items: [], focused: null,
    overflowX: Math.max(0, document.documentElement.scrollWidth - innerWidth),
    widest: (() => { let w = 0, tag = ''; for (const el of document.querySelectorAll('body *')) { const r = el.getBoundingClientRect(); if (r.right > w) { w = r.right; tag = el.tagName.toLowerCase() + '.' + (typeof el.className === 'string' ? el.className.split(/\s+/).slice(0,2).join('.') : ''); } } return { right: Math.round(w), el: tag }; })(),
    nav: (() => {
      const spans = [...document.querySelectorAll('.kf-mobile-link span')];
      return {
        count: spans.length,
        hidden: spans.filter((el) => el.getClientRects().length === 0).length,
        truncated: spans.filter((el) => el.scrollWidth > el.clientWidth + 1).map((el) => el.textContent),
        labelled: [...document.querySelectorAll('.kf-mobile-link')].filter((a) => a.getAttribute('aria-label')).length,
        titles: [...document.querySelectorAll('.kf-mobile-link')].filter((a) => a.title).length,
      };
    })(),
    rows: document.querySelectorAll('.kf-row[data-file]').length,
    folderRows: document.querySelectorAll('.kf-row a[href^="/files/"]').length,
    probe: (() => {
      const sel = __PROBE__;
      if (!sel) return null;
      const el = document.querySelector(sel);
      if (!el) return { missing: true };
      return { text: (el.textContent || '').trim().slice(0, 90), hidden: el.getClientRects().length === 0 };
    })(),
    sheets: document.querySelectorAll('.kf-sheet').length,
    notices: document.querySelectorAll('.kf-notice').length,
    toasts: document.querySelectorAll('.kf-toast').length,
    shareButton: (() => { const b = [...document.querySelectorAll('.kf-card button')].find((el) => (el.textContent || '').trim() === 'Share');
      return b ? { disabled: b.disabled, describedBy: b.getAttribute('aria-describedby') || '', hint: (document.getElementById(b.getAttribute('aria-describedby') || '') || {}).textContent || '' } : null; })() };
  const rgb = (s) => {
    const m = s.match(/rgba?\\(([^)]+)\\)/);
    if (!m) return null;
    const p = m[1].split(",").map((x) => parseFloat(x));
    return { r: p[0], g: p[1], b: p[2], a: p.length > 3 ? p[3] : 1 };
  };
  const paintBehind = (el) => {
    let node = el;
    while (node && node !== document.documentElement) {
      const cs = getComputedStyle(node);
      const bg = rgb(cs.backgroundColor);
      if (bg && bg.a > 0.05) return { color: bg, from: node.tagName.toLowerCase() + (node.className && typeof node.className === 'string' ? '.' + node.className.split(/\\s+/)[0] : '') };
      node = node.parentElement;
    }
    const body = getComputedStyle(document.body).backgroundColor;
    return { color: rgb(body) || { r: 255, g: 255, b: 255, a: 1 }, from: 'body' };
  };
  const probe = (label, el) => {
    if (!el) return;
    const r = el.getBoundingClientRect();
    if (r.width < 1 || r.height < 1) return;
    const cs = getComputedStyle(el);
    out.items.push({
      label,
      rect: { x: Math.round(r.x), y: Math.round(r.y), w: Math.round(r.width), h: Math.round(r.height) },
      text: (el.textContent || '').trim().slice(0, 60),
      color: rgb(cs.color),
      size: parseFloat(cs.fontSize),
      weight: cs.fontWeight,
      behind: paintBehind(el),
      outline: { style: cs.outlineStyle, width: cs.outlineWidth, color: rgb(cs.outlineColor), offset: cs.outlineOffset },
    });
  };
  const byLabel = (sel, label) => probe(label, document.querySelector(sel));
  byLabel('h1', 'page title');
  byLabel('.kf-label', 'label');
  byLabel('.kf-mono', 'mono');
  byLabel('.kf-btn-primary', 'primary button label');
  byLabel('.kf-btn:not(.kf-btn-primary)', 'button label');
  byLabel('.kf-input', 'input text');
  byLabel('.kf-badge', 'badge');
  byLabel('nav[aria-label="Breadcrumb"] a', 'breadcrumb');
  byLabel('.kf-eyebrow', 'eyebrow');
  byLabel('.kf-stat-grid .kf-mono', 'stat value');
  byLabel('.kf-stat-grid .kf-label', 'stat label');
  byLabel('.kf-rail a', 'rail item');
  byLabel('.kf-bottomnav a', 'bottom nav item');
  byLabel('.col-mod', 'modified column');
  byLabel('.col-size', 'size column');
  byLabel('.kf-pair', 'pairing code');
  byLabel('.kf-toast', 'toast');
  byLabel('.kf-row', 'row');
  byLabel('.kf-sheet', 'sheet');
  byLabel('.kf-scrim', 'scrim');
  byLabel('.kf-drop', 'drop zone');
  byLabel('.kf-grid-card', 'grid card');
  byLabel('[data-design-quick]', 'design quick switch');
  const active = document.activeElement;
  if (active && active !== document.body) {
    const r = active.getBoundingClientRect();
    const cs = getComputedStyle(active);
    out.focused = {
      tag: active.tagName.toLowerCase(),
      label: (active.getAttribute('aria-label') || active.textContent || '').trim().slice(0, 50),
      rect: { x: Math.round(r.x), y: Math.round(r.y), w: Math.round(r.width), h: Math.round(r.height) },
      outline: { style: cs.outlineStyle, width: cs.outlineWidth, color: rgb(cs.outlineColor), offset: cs.outlineOffset },
      background: rgb(cs.backgroundColor),
      color: rgb(cs.color),
      visible: active.matches(':focus-visible'),
    };
  }
  for (const el of document.querySelectorAll('p, span, a, button, label, td, th, div.kf-mono')) {
    const r = el.getBoundingClientRect();
    if (r.width < 1 || r.height < 1) continue;
    const cs = getComputedStyle(el);
    if (parseFloat(cs.fontSize) > 13) continue;
    if (!el.textContent || !el.textContent.trim()) continue;
    if (el.children.length > 0 && el.textContent.trim().length > 60) continue;
    if (out.items.length > 240) break;
    probe('small text', el);
  }
  return out;
})()`;

const results = [];
for (const item of spec) {
  const zoom = item.zoom ?? 1;
  await send("Emulation.setDeviceMetricsOverride", {
    width: Math.round(item.width / zoom),
    height: Math.round((item.height ?? 900) / zoom),
    deviceScaleFactor: zoom,
    mobile: item.width < 700 && zoom === 1,
  });
  if (item.nocookie) await send("Network.clearBrowserCookies");
  else await setCookie();
  await send("Page.navigate", { url: base + item.path });
  await new Promise((r) => setTimeout(r, item.wait ?? 1500));
  if (item.script) {
    await send("Runtime.evaluate", { expression: item.script, awaitPromise: true });
    await new Promise((r) => setTimeout(r, 600));
  }
  if (item.focusSelector) {
    // A Tab first makes the keyboard the last input modality, so the focus the script
    // sets next draws the same ring a person sees, not the no-ring variant.
    await send("Input.dispatchKeyEvent", { type: "rawKeyDown", key: "Tab", code: "Tab", windowsVirtualKeyCode: 9, nativeVirtualKeyCode: 9 });
    await send("Input.dispatchKeyEvent", { type: "keyUp", key: "Tab", code: "Tab", windowsVirtualKeyCode: 9, nativeVirtualKeyCode: 9 });
    await send("Runtime.evaluate", { expression: `document.querySelector(${JSON.stringify(item.focusSelector)})?.focus()` });
    await new Promise((r) => setTimeout(r, 250));
  }
  for (let k = 0; k < (item.keys ?? 0); k++) {
    for (const type of ["rawKeyDown", "keyDown", "keyUp"]) {
      await send("Input.dispatchKeyEvent", { type, key: "Tab", code: "Tab", windowsVirtualKeyCode: 9, nativeVirtualKeyCode: 9 });
    }
    await new Promise((r) => setTimeout(r, 120));
  }
  // An item may name one selector to read back, which is how a state change (a badge that
  // A route transition's cross-fade is a compositor animation, and in a headless tab it can
  // stop advancing: the outgoing page then stays painted under the new one and the shot shows
  // a screen that no longer exists. Finishing every animation first makes the shot show the
  // page as it settles, which is what every reader of these pictures assumes it is.
  await send("Runtime.evaluate", { expression: "document.getAnimations().forEach((a) => { try { a.finish(); } catch {} })" });
  await new Promise((r) => setTimeout(r, 150));

  // should flip, a code that should change, a row that should disappear) is measured
  // rather than assumed.
  const probe = JSON.stringify(item.probe ?? null);
  const expr = measure.replace("__PROBE__", probe);
  const m = await send("Runtime.evaluate", { expression: expr, returnByValue: true });
  const shot = await send("Page.captureScreenshot", { format: "png", captureBeyondViewport: false });
  const file = join(outdir, `${item.name}.png`);
  writeFileSync(file, Buffer.from(shot.data, "base64"));
  results.push({ ...item, file, measured: m.result?.value ?? null });
  console.log(item.name, (m.result?.value?.focused?.label ?? "-").slice(0, 40));
}
writeFileSync(join(outdir, "measure.json"), JSON.stringify(results, null, 1));

// The geometry was written and read by nobody, so a page that scrolls sideways was a number
// in a file rather than a failure. At any width a captured screen is meant for, the document
// scrolling horizontally is a defect: the reader has to drag the page to see the edge of it.
const over = results.filter((r) => (r.measured?.overflowX ?? 0) > 0);
if (over.length) {
  console.log(`OVERFLOW: ${over.length} of ${results.length} screen(s) scroll sideways`);
  for (const r of over) console.log(`  ${r.name}: ${r.measured.overflowX} px past the viewport (${r.measured.widest?.el})`);
  process.exitCode = 1;
} else {
  console.log(`geometry: ${results.length} screen(s), none scrolls sideways`);
}
ws.close();
