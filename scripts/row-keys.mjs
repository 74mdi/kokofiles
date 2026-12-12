// Can a keyboard user open a row?
//
// Rows carry tabindex="0" and role="row", so they are in the tab order and a keyboard
// user will land on them. A focusable thing that ignores Enter is worse than one that is
// not focusable at all: it looks operable and is not. Before this was fixed, Enter and
// Space on a focused row did nothing.
//
//   node scripts/row-keys.mjs <url> <password>
const [,, url, passwordArg] = process.argv;
const password = passwordArg || "a11ypass";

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
const origin = new URL(url).origin;
let session;
if (password.includes("=")) {
  session = password; // a ready-made kf_session cookie was passed in
} else {
  const login = await fetch(origin + "/api/auth/login", { method: "POST", headers: { "content-type": "application/json" }, body: JSON.stringify({ password }) });
  session = (login.headers.get("set-cookie") || "").split(";")[0];
}
const [name, ...rest] = session.split("=");
await send("Network.setCookie", { name, value: rest.join("="), domain: "127.0.0.1", path: "/" });
await send("Page.navigate", { url });
await new Promise((r) => setTimeout(r, 3800));

const ev = async (expr) => (await send("Runtime.evaluate", { expression: expr, returnByValue: true })).result?.value;

const before = await ev(`(() => {
  const row = document.querySelector('.kf-row[role="row"]') || document.querySelector('.kf-row[tabindex]');
  if (!row) return "no row";
  row.focus();
  return document.activeElement === row ? "row focused" : "could not focus the row";
})()`);
console.log("row:", before);

const key = async (k, code, vk) => {
  await send("Input.dispatchKeyEvent", { type: "keyDown", key: k, code, windowsVirtualKeyCode: vk });
  await send("Input.dispatchKeyEvent", { type: "keyUp", key: k, code, windowsVirtualKeyCode: vk });
  await new Promise((r) => setTimeout(r, 500));
};

await key("Enter", "Enter", 13);
const afterEnter = await ev(`JSON.stringify({ dialog: !!document.querySelector('[role="dialog"]'), url: location.pathname, detail: (document.querySelector('.kf-detail') || {}).className || null })`);
console.log("after Enter:", afterEnter);

let afterSpace = "not tried";
if (!JSON.parse(afterEnter).dialog) {
  await key(" ", "Space", 32);
  afterSpace = await ev(`JSON.stringify({ dialog: !!document.querySelector('[role="dialog"]') })`);
  console.log("after Space:", afterSpace);
}

const opened = JSON.parse(afterEnter).dialog || (afterSpace !== "not tried" && JSON.parse(afterSpace).dialog);
console.log("a keyboard can open a row:", opened);
await send("Target.closeTarget", { targetId: t.id }).catch(() => {});
process.exit(opened ? 0 : 1);
