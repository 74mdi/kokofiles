// Contrast sweep: measure every piece of small text on a page from the pixels that were
// actually painted, not from the CSS values.
//
//   node contrast.mjs <base> <cookie> <outdir> <spec.json>
//   python3 contrast.py <outdir>/contrast.json      # prints the per-page table
//
// spec item: { name, path, width, zoom?, wait?, script? }
// For each page this writes <name>.png and records, for every visible text element, its
// box in device pixels. contrast.py crops each box out of the screenshot, takes the
// darkest pixel inside it as the ink and the lightest as the paper, and computes the
// WCAG ratio from those two. Small text that never reaches its own colour because of
// antialiasing therefore measures as it looks, which is the point.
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

// Same two steps as capture.mjs, and they matter more here: a ratio measured while a route
// transition is mid-fade reads text through a wash of the previous page, so the number is
// about a frame nobody sees. Front the tab, and settle every animation before measuring.
await send("Page.bringToFront");
await send("Page.enable");
await send("Runtime.enable");
await send("Network.enable");

const collect = `(() => {
  const out = [];
  const seen = new Set();
  const path = (el) => {
    const bits = [];
    let n = el;
    while (n && n.nodeType === 1 && bits.length < 3) {
      let s = n.tagName.toLowerCase();
      const cls = typeof n.className === 'string' ? n.className.trim().split(/\\s+/).filter(Boolean).slice(0, 2) : [];
      if (cls.length) s += '.' + cls.join('.');
      bits.unshift(s);
      n = n.parentElement;
    }
    return bits.join(' > ');
  };
  for (const el of document.querySelectorAll('body *')) {
    if (el.closest('svg')) continue;
    const r = el.getBoundingClientRect();
    if (r.width < 4 || r.height < 4) continue;
    if (r.bottom < 0 || r.top > innerHeight) continue;
    const cs = getComputedStyle(el);
    if (cs.visibility === 'hidden' || parseFloat(cs.opacity) < 0.05) continue;
    const own = [...el.childNodes].filter((n) => n.nodeType === 3 && n.textContent.trim()).map((n) => n.textContent.trim()).join(' ');
    if (!own) continue;
    const key = path(el) + '|' + own.slice(0, 30) + '|' + Math.round(r.x) + ',' + Math.round(r.y);
    if (seen.has(key)) continue;
    seen.add(key);
    out.push({
      sel: path(el),
      text: own.slice(0, 48),
      size: parseFloat(cs.fontSize),
      weight: cs.fontWeight,
      color: cs.color,
      current: el.closest('[aria-current="page"]') ? true : false,
      clipped: r.bottom > innerHeight || r.right > innerWidth,
      rect: { x: Math.round(r.x), y: Math.round(r.y), w: Math.round(r.width), h: Math.round(r.height) },
    });
  }
  return out;
})()`;

const pages = [];
for (const item of spec) {
  const zoom = item.zoom ?? 1;
  await send("Emulation.setDeviceMetricsOverride", {
    width: Math.round(item.width / zoom),
    height: Math.round((item.height ?? 900) / zoom),
    deviceScaleFactor: zoom,
    mobile: item.width < 700 && zoom === 1,
  });
  const [n, ...r] = cookie.split("=");
  await send("Network.setCookie", { name: n, value: r.join("="), domain: "127.0.0.1", path: "/" });
  await send("Page.navigate", { url: base + item.path });
  await new Promise((res) => setTimeout(res, item.wait ?? 1500));
  if (item.script) {
    await send("Runtime.evaluate", { expression: item.script, awaitPromise: true });
    await new Promise((res) => setTimeout(res, 600));
  }
  await send("Runtime.evaluate", { expression: "document.getAnimations().forEach((a) => { try { a.finish(); } catch {} })" });
  await new Promise((res) => setTimeout(res, 150));
  const m = await send("Runtime.evaluate", { expression: collect, returnByValue: true });
  const shot = await send("Page.captureScreenshot", { format: "png", captureBeyondViewport: false });
  const file = join(outdir, `${item.name}.png`);
  writeFileSync(file, Buffer.from(shot.data, "base64"));
  pages.push({ name: item.name, path: item.path, width: item.width, zoom, file, scale: zoom, elements: m.result?.value ?? [] });
  console.log(item.name, pages.at(-1).elements.length, "text elements");
}
writeFileSync(join(outdir, "contrast.json"), JSON.stringify(pages, null, 1));
ws.close();
