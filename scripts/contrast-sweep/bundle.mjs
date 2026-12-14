// What a cold first visit actually downloads, measured from the browser's own network
// accounting rather than from file sizes on disk.
//
//   node bundle.mjs <base> <cookie> <outdir>
//
// Clears the cache, loads the Files screen, and prints the navigation entry plus every
// subresource with the bytes that came over the wire (transferSize, which is after the
// server's own content-encoding) and the decoded size beside it, grouped by kind.
import { writeFileSync, mkdirSync } from "node:fs";
import { join } from "node:path";

const [base, cookie, outdir] = process.argv.slice(2);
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

await send("Page.enable");
await send("Runtime.enable");
await send("Network.enable");
await send("Network.clearBrowserCache");
await send("Network.setCacheDisabled", { cacheDisabled: true });
const [n, ...r] = cookie.split("=");
await send("Network.setCookie", { name: n, value: r.join("="), domain: "127.0.0.1", path: "/" });
await send("Emulation.setDeviceMetricsOverride", { width: 1440, height: 900, deviceScaleFactor: 1, mobile: false });
await send("Page.navigate", { url: base + "/files" });
await new Promise((res) => setTimeout(res, 5000));

const expr = `JSON.stringify({
  nav: performance.getEntriesByType('navigation').map((e) => ({ name: e.name, transfer: e.transferSize, decoded: e.decodedBodySize })),
  res: performance.getEntriesByType('resource').map((e) => ({ name: e.name, transfer: e.transferSize, decoded: e.decodedBodySize, type: e.initiatorType }))
})`;
const got = await send("Runtime.evaluate", { expression: expr, returnByValue: true });
const data = JSON.parse(got.result.value);

const kind = (u) => {
  if (u.endsWith(".woff2")) return "font";
  if (u.endsWith(".js")) return "js";
  if (u.endsWith(".css")) return "css";
  if (u.endsWith(".svg") || u.endsWith(".png") || u.endsWith(".ico")) return "image";
  return "html";
};
const rows = [...data.nav, ...data.res].map((e) => ({ url: e.name.replace(base, ""), kind: kind(e.name), transfer: e.transfer, decoded: e.decoded }));
const by = {};
for (const row of rows) {
  by[row.kind] ??= { transfer: 0, decoded: 0, count: 0 };
  by[row.kind].transfer += row.transfer;
  by[row.kind].decoded += row.decoded;
  by[row.kind].count += 1;
}
const total = rows.reduce((a, r) => a + r.transfer, 0);
console.log("over the wire, cold first visit to /files");
for (const [k, v] of Object.entries(by).sort((a, b) => b[1].transfer - a[1].transfer)) {
  console.log(`  ${k.padEnd(6)} ${String(v.count).padStart(2)} files  ${String(v.transfer).padStart(7)} bytes on the wire  ${String(v.decoded).padStart(7)} decoded`);
}
console.log(`  total ${total} bytes (${(total / 1024).toFixed(1)} KiB)`);
for (const row of rows.sort((a, b) => b.transfer - a.transfer)) {
  console.log(`    ${String(row.transfer).padStart(7)}  ${row.kind.padEnd(5)}  ${row.url}`);
}
writeFileSync(join(outdir, "bundle.json"), JSON.stringify({ rows, by, total }, null, 1));
ws.close();

// The budget in docs/ACCEPTANCE.md is 120 KiB for a cold first visit, and a measurement that
// cannot fail is a note, not a budget. Overridable for a deliberate experiment.
const budget = Number(process.env.BUNDLE_BUDGET_BYTES ?? 120 * 1024);
// A page that failed to load is a very small page. Without this, a server answering 500, a
// redirect to the sign-in screen, or a dist that was never built measures as a few hundred
// bytes and reports "within budget" - the most comfortable kind of wrong answer.
const jsRows = rows.filter((r) => r.kind === "js");
if (jsRows.length === 0 || total < 10_000) {
  console.log(`  nothing to measure: ${rows.length} responses, ${jsRows.length} of them javascript, ${total} bytes`);
  console.log("  this is not a first visit to the app; refusing to report a budget verdict");
  process.exit(2);
}
const verdict = total <= budget ? "within" : "OVER";
console.log(`  budget ${(budget / 1024).toFixed(0)} KiB: ${verdict} by ${Math.abs(total - budget)} bytes`);
if (total > budget) process.exitCode = 1;
