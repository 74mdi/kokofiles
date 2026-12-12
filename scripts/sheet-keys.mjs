// Does a sheet behave like a dialog for someone using the keyboard?
//
// Opens the first row's actions sheet, tabs around it ten times, and closes it with
// Escape. The interesting question is whether focus stays inside: aria-modal="true"
// tells a screen reader the rest of the page is inert, so if Tab walks out of the sheet
// that promise is false. Before this was fixed, three of ten tab presses put focus on
// the body and then the nav behind the sheet.
//
// Run it through scripts/verify-local.sh, which starts the server and Chrome for you.
//
//   node scripts/sheet-keys.mjs <url> [password]
const [,, url, passwordArg] = process.argv;
const password = passwordArg || process.env.KF_PASSWORD || "a11ypass";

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
await send("Emulation.setDeviceMetricsOverride", { width: 1280, height: 900, deviceScaleFactor: 1, mobile: false });

// Sign in here rather than trusting a cookie passed in: this probe is about what a
// keyboard user can do once inside, and an unauthenticated page would make the run
// meaningless while looking like a pass.
const origin = new URL(url).origin;
const login = await fetch(origin + "/api/auth/login", {
  method: "POST", headers: { "content-type": "application/json" }, body: JSON.stringify({ password }),
});
const session = (login.headers.get("set-cookie") || "").split(";")[0];
const [name, ...rest] = session.split("=");
await send("Network.setCookie", { name, value: rest.join("="), domain: "127.0.0.1", path: "/" });
await send("Page.navigate", { url });
await new Promise((r) => setTimeout(r, 3800));

const ev = async (expr) => (await send("Runtime.evaluate", { expression: expr, returnByValue: true })).result?.value;

const opened = await ev(`(() => {
  const b = [...document.querySelectorAll('button[aria-label]')].find((x) => (x.getAttribute('aria-label') || '').startsWith('More actions'));
  if (!b) return "no more-actions button";
  b.click();
  return "clicked";
})()`);
await new Promise((r) => setTimeout(r, 400));
const dialog = await ev(`!!document.querySelector('[role="dialog"]')`);
console.log("sheet: opened", opened, "| dialog present:", dialog);
if (!dialog) {
  console.log("SHEET KEYS: inconclusive, no dialog opened");
  process.exit(1);
}

const stops = [];
for (let i = 0; i < 10; i++) {
  await send("Input.dispatchKeyEvent", { type: "keyDown", key: "Tab", code: "Tab", windowsVirtualKeyCode: 9 });
  await send("Input.dispatchKeyEvent", { type: "keyUp", key: "Tab", code: "Tab", windowsVirtualKeyCode: 9 });
  await new Promise((r) => setTimeout(r, 60));
  stops.push(await ev(`(() => {
    const a = document.activeElement;
    if (!a) return "none";
    const inside = !!a.closest('[role="dialog"]');
    const label = (a.getAttribute('aria-label') || a.textContent || '').trim().slice(0, 24);
    return (inside ? "in:" : "OUT:") + a.tagName.toLowerCase() + " " + label;
  })()`));
}
const escaped = stops.filter((s) => String(s).startsWith("OUT:")).length;
console.log("tab stops:", JSON.stringify(stops));
console.log(`focus left the sheet on ${escaped} of ${stops.length} tab presses`);

await send("Input.dispatchKeyEvent", { type: "keyDown", key: "Escape", code: "Escape", windowsVirtualKeyCode: 27 });
await send("Input.dispatchKeyEvent", { type: "keyUp", key: "Escape", code: "Escape", windowsVirtualKeyCode: 27 });
await new Promise((r) => setTimeout(r, 300));
const gone = await ev(`!document.querySelector('[role="dialog"]')`);
console.log("escape closes the sheet:", gone);
await send("Target.closeTarget", { targetId: t.id }).catch(() => {});
process.exit(escaped === 0 && gone ? 0 : 1);
