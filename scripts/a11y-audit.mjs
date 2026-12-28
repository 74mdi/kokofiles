// Measure the web client at a phone width, over the DevTools protocol.
//
// The three things the spec asks of every interactive element: a visible focus state,
// a 44 px minimum hit target on mobile, and an accessible name. This prints what it
// found rather than a verdict, so the output is the evidence. Run it through
// scripts/a11y-audit.sh, which starts the server and Chrome for you.
//
//   node scripts/a11y-audit.mjs <url> <cookie> <out.png>
const [,, url, cookie, out] = process.argv;
const WIDTH = Number(process.env.WIDTH || 360);
const HEIGHT = Number(process.env.HEIGHT || 800);

const t = await (await fetch("http://127.0.0.1:9222/json/new?about:blank", { method: "PUT" })).json();
const ws = new WebSocket(t.webSocketDebuggerUrl);
let id = 0;
const pending = new Map();
const send = (m, p = {}) => new Promise((res) => { const i = ++id; pending.set(i, res); ws.send(JSON.stringify({ id: i, method: m, params: p })); });
await new Promise((r) => ws.addEventListener("open", r));
ws.addEventListener("message", (e) => { const m = JSON.parse(e.data); if (m.id && pending.has(m.id)) { pending.get(m.id)(m.result); pending.delete(m.id); } });

await send("Page.enable");
await send("Runtime.enable");
await send("Network.enable");
await send("Emulation.setDeviceMetricsOverride", { width: WIDTH, height: HEIGHT, deviceScaleFactor: 2, mobile: true });
if (cookie && cookie !== "-") {
  const [n, ...r] = cookie.split("=");
  await send("Network.setCookie", { name: n, value: r.join("="), domain: "127.0.0.1", path: "/" });
}
await send("Page.navigate", { url });
await new Promise((r) => setTimeout(r, 2200));

// Two optional states, because the frame this prints is evidence for a screen and not only
// for the page as it loads: GRID=1 clicks the view toggle, SCROLL_TEXT brings the card whose
// text contains that string into the middle of the viewport. Without them this measures the
// list, which is what it did before.
const GRID = process.env.GRID === "1";
const SCROLL_TEXT = process.env.SCROLL_TEXT || "";
if (GRID) {
  const clicked = await send("Runtime.evaluate", {
    expression: `(() => { const b = document.querySelector('[aria-label="Switch to grid"]'); if (b) { b.click(); return true; } return false; })()`,
    returnByValue: true,
  });
  console.log(`grid toggle: ${clicked?.result?.value ? "clicked" : "NOT FOUND"}`);
  await new Promise((r) => setTimeout(r, 1200));
}
if (GRID) {
  // A grid of glyphs and a grid whose server cannot make thumbnails are the same picture, and
  // the first frame this produced was the second: six cards, six glyphs, no ffmpeg on the
  // runner. The count is the difference between a measurement and a plausible frame.
  const counts = await send("Runtime.evaluate", {
    expression: `({ cards: document.querySelectorAll('.kf-grid-card').length, thumbs: document.querySelectorAll('.kf-grid-card img').length })`,
    returnByValue: true,
  });
  const c = counts?.result?.value || { cards: 0, thumbs: 0 };
  console.log(`grid: ${c.cards} card(s), ${c.thumbs} thumbnail(s)`);
  if (c.cards > 0 && c.thumbs === 0) {
    console.log("GRID WITHOUT A PICTURE: no card in this frame holds a thumbnail, so it cannot show what a well with a picture in it looks like. The server makes thumbnails with ffmpeg; check that it is installed before reading anything into the glyphs.");
    process.exitCode = 1;
  }
}
if (SCROLL_TEXT) {
  const scrolled = await send("Runtime.evaluate", {
    expression: `(() => {
      const t = ${JSON.stringify(SCROLL_TEXT)};
      const card = [...document.querySelectorAll('.kf-grid-card')].find((e) => e.textContent.includes(t));
      if (!card) return "not found";
      card.scrollIntoView({ block: "center" });
      return "scrolled";
    })()`,
    returnByValue: true,
  });
  console.log(`scroll to ${SCROLL_TEXT}: ${scrolled?.result?.value}`);
  await new Promise((r) => setTimeout(r, 700));
}

const expr = `(() => {
  const out = { width: innerWidth, height: innerHeight, total: 0, unnamed: [], small: [], noFocus: [], sample: [] };
  const sel = 'a[href], button, input, select, textarea, [role="button"], [role="tab"], [tabindex]:not([tabindex="-1"])';
  const els = [...document.querySelectorAll(sel)].filter((el) => {
    const r = el.getBoundingClientRect();
    const cs = getComputedStyle(el);
    return r.width > 0 && r.height > 0 && cs.visibility !== 'hidden' && cs.display !== 'none';
  });
  out.total = els.length;
  const nameOf = (el) => {
    const label = el.getAttribute('aria-label');
    if (label && label.trim()) return label.trim();
    const by = el.getAttribute('aria-labelledby');
    if (by) { const t = by.split(/\\s+/).map((i) => document.getElementById(i)?.textContent || '').join(' ').trim(); if (t) return t; }
    if (el.id) { const l = document.querySelector('label[for="' + el.id + '"]'); if (l && l.textContent.trim()) return l.textContent.trim(); }
    const txt = (el.textContent || '').trim();
    if (txt) return txt;
    const alt = el.getAttribute('alt') || el.querySelector('img')?.getAttribute('alt');
    if (alt && alt.trim()) return alt.trim();
    const title = el.getAttribute('title');
    if (title && title.trim()) return title.trim();
    const ph = el.getAttribute('placeholder');
    if (ph && ph.trim()) return ph.trim();
    const svgTitle = el.querySelector('svg title')?.textContent;
    if (svgTitle && svgTitle.trim()) return svgTitle.trim();
    return '';
  };
  for (const el of els) {
    const r = el.getBoundingClientRect();
    const name = nameOf(el);
    const desc = el.tagName.toLowerCase() + (el.className && typeof el.className === 'string' ? '.' + el.className.split(/\\s+/).slice(0, 2).join('.') : '');
    if (!name) out.unnamed.push({ el: desc, w: Math.round(r.width), h: Math.round(r.height), html: el.outerHTML.slice(0, 120) });
    // The hit target is the thing the finger lands on: a checkbox inside a label row
    // is toggled by the row, so the row is what has to be 44 px, not the 13 px box.
    const label = el.closest('label');
    const box = label ? label.getBoundingClientRect() : r;
    const smallest = Math.min(box.width, box.height);
    if (smallest < 44) out.small.push({ el: desc, name: name.slice(0, 30), w: Math.round(box.width), h: Math.round(box.height), viaLabel: !!label });
    if (out.sample.length < 6) out.sample.push({ el: desc, name: name.slice(0, 40), w: Math.round(r.width), h: Math.round(r.height) });
  }
  // Names that do not fit their column. A phone row has one thing to say, and if the
  // name is clipped the row says nothing.
  out.names = [...document.querySelectorAll('.col-name p, a.col-name')].map((el) => ({
    text: (el.textContent || '').trim(),
    truncated: el.scrollWidth > el.clientWidth + 1,
    width: Math.round(el.getBoundingClientRect().width),
  }));
  out.namesTruncated = out.names.filter((n) => n.truncated).length;

  // The spec's table rules: tabular numerals, right-aligned sizes, relative dates with
  // the absolute time available on hover. The last column only exists at desktop width.
  // Only cells that carry a size. A folder row has an empty size cell, and counting it as
  // "not right-aligned" made the table check fail on a page that was right: 5 of 6 when the
  // sixth row was a folder with nothing to align.
  const sizes = [...document.querySelectorAll('.col-size:not(.kf-label)')]
    .filter((el) => (el.textContent || '').trim().length > 0)
    .map((el) => ({
    align: getComputedStyle(el).textAlign,
    numeric: getComputedStyle(el).fontVariantNumeric,
  }));
  const dates = [...document.querySelectorAll('.col-mod:not(.kf-label)')].map((el) => ({
    text: (el.textContent || '').trim(),
    title: el.getAttribute('title') || '',
  }));
  out.format = {
    sizes: sizes.length,
    sizesRight: sizes.filter((x) => x.align === 'right').length,
    sizesTabular: sizes.filter((x) => (x.numeric || '').includes('tabular-nums')).length,
    dates: dates.length,
    datesWithAbsolute: dates.filter((d) => d.title.length > 0).length,
    sample: dates.slice(0, 3),
  };
  return out;
})()`;

const res = await send("Runtime.evaluate", { expression: expr, returnByValue: true });
const r = res.result.value;
console.log(`viewport ${r.width}x${r.height}, ${r.total} interactive element(s) on ${url}`);
console.log("sample:", JSON.stringify(r.sample));
console.log(`no accessible name: ${r.unnamed.length}`);
for (const u of r.unnamed.slice(0, 10)) console.log("   ", JSON.stringify(u));
if (WIDTH >= 768) {
  // The spec asks for a 44 px hit target on mobile. A desktop pointer is not a thumb,
  // and the 34 px density above is deliberate, so this line is reported but not a bar.
  console.log(`smaller than 44 px on the short side: ${r.small.length} (desktop width: the 44 px line does not apply here)`);
} else {
  console.log(`smaller than 44 px on the short side: ${r.small.length}`);
}
for (const s of r.small.slice(0, 12)) console.log("   ", JSON.stringify(s));
console.log(`names truncated: ${r.namesTruncated} of ${r.names.length}`);
if (r.format) {
  const f = r.format;
  console.log(`table: ${f.sizesRight}/${f.sizes} sizes right-aligned, ${f.sizesTabular}/${f.sizes} tabular, ${f.datesWithAbsolute}/${f.dates} dates with an absolute time on hover`);
  if (f.sample.length) console.log("   date sample:", JSON.stringify(f.sample));
}
for (const n of r.names) if (n.truncated) console.log("   clipped:", JSON.stringify(n));

// A real Tab press, not el.focus(): :focus-visible only draws for keyboard focus, so
// calling focus() in script and reading the outline tests nothing.
// Up to six presses, and stop as soon as a control has focus: on a freshly loaded page the
// first Tab sometimes lands on the document body, and a verdict read at that moment said
// "no focus ring" about a page whose ring was fine.
for (let i = 0; i < 6; i++) {
  await send("Input.dispatchKeyEvent", { type: "keyDown", key: "Tab", code: "Tab", windowsVirtualKeyCode: 9 });
  await send("Input.dispatchKeyEvent", { type: "keyUp", key: "Tab", code: "Tab", windowsVirtualKeyCode: 9 });
  await new Promise((r) => setTimeout(r, 120));
  const at = await send("Runtime.evaluate", { expression: "document.activeElement && document.activeElement.tagName.toLowerCase()", returnByValue: true });
  if (at.result.value && at.result.value !== "body" && at.result.value !== "html") break;
}
await new Promise((r) => setTimeout(r, 250));
const f = await send("Runtime.evaluate", { expression: `(() => {
  const el = document.activeElement;
  if (!el) return null;
  const cs = getComputedStyle(el);
  const rect = el.getBoundingClientRect();
  return { el: el.tagName.toLowerCase(), name: (el.getAttribute('aria-label') || el.textContent || '').trim().slice(0, 30),
           outlineStyle: cs.outlineStyle, outlineWidth: cs.outlineWidth, outlineColor: cs.outlineColor,
           boxShadow: cs.boxShadow.slice(0, 40), w: Math.round(rect.width), h: Math.round(rect.height),
           focusVisible: el.matches(':focus-visible') };
})()`, returnByValue: true });
console.log("after three Tab presses, the focused control:", JSON.stringify(f.result.value));

// The verdict. Until this existed the audit printed numbers and always exited 0, so the
// eight passes verify-local counts could not fail: a screen with an unnamed control, a
// 30 px hit target or no focus ring at all would have been reported as a pass with the
// numbers to one side of it. `self-test` injects one of each so the refusal can be shown.
const problems = [];
if (process.argv[5] === "self-test") {
  r.unnamed.push({ el: "button.fake", name: "" });
  r.small.push({ el: "button.fake", name: "tiny", w: 30, h: 30 });
}
if (r.total === 0) problems.push("no interactive elements: the page did not render");
if (r.unnamed.length) problems.push(`${r.unnamed.length} interactive element(s) with no accessible name`);
if (WIDTH < 768 && r.small.length) problems.push(`${r.small.length} control(s) under 44 px on the short side at a phone width`);
const focusRing = f.result.value;
if (!focusRing) problems.push("nothing took focus after three Tab presses");
else if (focusRing.outlineStyle === "none" && /none|rgba\(0, 0, 0, 0\)/.test(focusRing.boxShadow)) {
  problems.push(`the focused control draws no ring (${focusRing.el} ${JSON.stringify(focusRing.name)})`);
}
if (problems.length) {
  console.log(`A11Y FAIL: ${problems.join("; ")}`);
  process.exitCode = 1;
} else {
  console.log(`A11Y PASS: ${r.total} controls, every one named, ${WIDTH < 768 ? "44 px" : "no 44 px bar at this width"}, a visible focus ring`);
}

const shot = await send("Page.captureScreenshot", { format: "png" });
const { writeFileSync } = await import("node:fs");
writeFileSync(out, Buffer.from(shot.data, "base64"));
console.log("screenshot:", out);
await send("Target.closeTarget", { targetId: t.id }).catch(() => {});
