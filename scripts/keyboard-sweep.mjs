// Does every custom-interactive element answer the keyboard?
//
// Two bugs in one hour had the same shape: something in the tab order that does nothing
// when you press the key its role promises. A row with tabindex="0" that ignores Enter,
// a sheet that lets Tab walk out. Both were invisible to a screenshot.
//
// This walks every screen, finds the elements where the browser does NOT handle the key
// for you (anything with a tabindex or an ARIA interactive role that is not a native
// button, link, input, select or textarea), focuses each, and presses Enter then Space.
// "Did something" means a DOM mutation, a dialog appearing, or a navigation. Native
// controls are skipped on purpose: the browser already guarantees them, and pressing
// Enter on a Delete button to prove it is a bad trade.
//
//   node scripts/keyboard-sweep.mjs <base-url> <password>
const [,, base, passwordArg] = process.argv;
const password = passwordArg || "a11ypass";
const PAGES = ["/", "/shares", "/webhooks", "/connect", "/trash", "/settings"];
// Never press anything whose name says it destroys or leaves. A sweep that empties the
// trash to learn something about focus has cost more than it found.
const DESTRUCTIVE = /(delete|trash|empty|wipe|purge|revoke|remove|sign out|log out|disconnect|disable|stop|new token|new endpoint|new share)/i;
// Controls that open something outside the page (a file picker) cannot be judged by a
// DOM mutation, so they are reported as not asserted rather than as dead.
const OPENS_PICKER = /(upload|choose|pick|browse|select file)/i;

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

const origin = new URL(base).origin;
const login = await fetch(origin + "/api/auth/login", { method: "POST", headers: { "content-type": "application/json" }, body: JSON.stringify({ password }) });
const session = (login.headers.get("set-cookie") || "").split(";")[0];
const [cname, ...crest] = session.split("=");
await send("Network.setCookie", { name: cname, value: crest.join("="), domain: "127.0.0.1", path: "/" });

const ev = async (expr) => (await send("Runtime.evaluate", { expression: expr, returnByValue: true })).result?.value;
const sleep = (ms) => new Promise((r) => setTimeout(r, ms));
const press = async (key, code, vk) => {
  await send("Input.dispatchKeyEvent", { type: "keyDown", key, code, windowsVirtualKeyCode: vk });
  await send("Input.dispatchKeyEvent", { type: "keyUp", key, code, windowsVirtualKeyCode: vk });
};

// Native buttons and links are included: the browser gives them Enter and Space, but a
// button whose handler is missing still does nothing, which is the thing being measured.
// Text fields and selects are excluded, their keys belong to editing, not to activation.
const CANDIDATES = `(() => {
  const skip = new Set(["INPUT", "SELECT", "TEXTAREA"]);
  const roles = new Set(["button", "row", "tab", "switch", "checkbox", "link", "menuitem"]);
  const out = [];
  const all = [...document.querySelectorAll("button, a[href], [tabindex], [role]")];
  for (const el of all) {
    if (skip.has(el.tagName)) continue;
    const role = el.getAttribute("role");
    const ti = el.getAttribute("tabindex");
    const isNative = el.tagName === "BUTTON" || el.tagName === "A";
    if (!isNative && !(ti !== null && Number(ti) >= 0) && !(role && roles.has(role))) continue;
    const r = el.getBoundingClientRect();
    const cs = getComputedStyle(el);
    if (r.width === 0 || r.height === 0 || cs.visibility === "hidden" || cs.display === "none") continue;
    const label = (el.getAttribute("aria-label") || el.textContent || "").trim().replace(/\\s+/g, " ").slice(0, 40);
    // A link to the page you are already on does nothing when pressed, and that is
    // correct behaviour, so it is not a candidate.
    if (el.tagName === "A" && el.href && new URL(el.href).pathname === location.pathname) continue;
    // A control that is already on does nothing when pressed, and that is correct: the
    // design card for the design in use, the theme segment already chosen, the nav link
    // for the page you are on.
    if (el.getAttribute("aria-pressed") === "true" || el.getAttribute("aria-selected") === "true" ||
        el.getAttribute("aria-current") === "page" || el.getAttribute("aria-checked") === "true") continue;
    out.push({ tag: el.tagName.toLowerCase(), role: role || "", tabindex: ti, label, index: out.length });
  }
  return out;
})()`;

let failures = [];
let checked = 0;
for (const page of PAGES) {
  await send("Page.navigate", { url: origin + page });
  await sleep(2000);
  // The page the sweep thinks it is on, checked rather than assumed. With a rejected
  // sign-in every screen loads the sign-in form, which has its own controls: the sweep then
  // pressed six of those and reported "every custom-interactive element answered", having
  // measured none of the app.
  const landed = JSON.parse(await ev(`JSON.stringify({ path: location.pathname, app: !!document.querySelector('.kf-app-main') })`) || "{}");
  if (!landed.app || landed.path !== page) {
    failures.push(`${page} was never reached (landed on ${landed.path || "?"}, app ${landed.app ? "present" : "absent"})`);
    console.log(`   NOT REACHED: ${page} landed on ${landed.path}, app ${landed.app ? "present" : "absent"}`);
    continue;
  }
  const list = await ev(CANDIDATES) || [];
  const skipped = list.filter((c) => DESTRUCTIVE.test(c.label) || OPENS_PICKER.test(c.label));
  if (skipped.length) console.log(`   not pressed (destructive or opens a picker): ${skipped.map((c) => c.label).slice(0, 6).join(", ")}`);
  const candidates = list.filter((c) => !DESTRUCTIVE.test(c.label) && !OPENS_PICKER.test(c.label)).slice(0, 14);
  console.log(`${page}: ${list.length} custom-interactive element(s), ${candidates.length} pressed`);
  for (const c of candidates) {
    // focus it by index, since a fresh query keeps the list stable
    const focused = await ev(`(() => {
      const skip = new Set(["INPUT","SELECT","TEXTAREA"]);
      const roles = new Set(["button","row","tab","switch","checkbox","link","menuitem"]);
      const all = [...document.querySelectorAll("button, a[href], [tabindex], [role]")].filter((el) => {
        if (skip.has(el.tagName)) return false;
        const role = el.getAttribute("role"); const ti = el.getAttribute("tabindex");
        const isNative = el.tagName === "BUTTON" || el.tagName === "A";
        if (!isNative && !(ti !== null && Number(ti) >= 0) && !(role && roles.has(role))) return false;
        const r = el.getBoundingClientRect(); const cs = getComputedStyle(el);
        return r.width > 0 && r.height > 0 && cs.visibility !== "hidden" && cs.display !== "none";
      });
      const el = all[${c.index}];
      if (!el) return false;
      el.focus();
      // A link would navigate away and invalidate every index in this list, so catch the
      // activation itself: a capture-phase click listener that cancels the navigation.
      window.__activated = false;
      if (el.tagName === "A") {
        el.addEventListener("click", (ev) => { window.__activated = true; ev.preventDefault(); }, { once: true, capture: true });
      }
      window.__mut = 0;
      if (window.__obs) window.__obs.disconnect();
      window.__obs = new MutationObserver((m) => { window.__mut += m.length; });
      window.__obs.observe(document.body, { subtree: true, childList: true, attributes: true, characterData: true });
      return document.activeElement === el;
    })()`);
    if (!focused) continue;
    const before = await ev(`JSON.stringify({ url: location.pathname, dialog: !!document.querySelector('[role="dialog"]') })`);
    await press("Enter", "Enter", 13);
    await sleep(200);
    let after = await ev(`JSON.stringify({ mut: window.__mut, url: location.pathname, dialog: !!document.querySelector('[role="dialog"]') })`);
    let state = JSON.parse(after);
    let b = JSON.parse(before);
    let acted = state.mut > 0 || state.dialog !== b.dialog || state.url !== b.url || (await ev("window.__activated === true"));
    let key = "Enter";
    if (!acted) {
      await ev(`window.__mut = 0`);
      await press(" ", "Space", 32);
      await sleep(200);
      after = await ev(`JSON.stringify({ mut: window.__mut, url: location.pathname, dialog: !!document.querySelector('[role="dialog"]') })`);
      state = JSON.parse(after);
      acted = state.mut > 0 || state.dialog !== b.dialog || state.url !== b.url || (await ev("window.__activated === true"));
      key = "Space";
    }
    checked++;
    if (!acted) {
      failures.push(`${page} ${c.tag}${c.role ? "[role=" + c.role + "]" : ""}${c.tabindex !== null ? "[tabindex=" + c.tabindex + "]" : ""} "${c.label}"`);
      console.log(`   NO KEY RESPONSE: ${c.tag} role=${c.role || "-"} tabindex=${c.tabindex} "${c.label}"`);
    }
    // put the page back the way it was before the next one
    await ev(`(() => { if (window.__obs) window.__obs.disconnect(); })()`);
    if (state.dialog) { await press("Escape", "Escape", 27); await sleep(200); }
    if (state.url !== b.url) { await send("Page.navigate", { url: origin + page }); await sleep(1800); }
  }
}

console.log(`\npressed ${checked} custom-interactive element(s) across ${PAGES.length} screens`);
// Nothing pressed is not a pass. A sweep whose pages never rendered - a failed sign-in, a
// server that is not the app, a selector that stopped matching - found no failures because
// it found nothing, and used to print "every custom-interactive element answered".
if (checked === 0) {
  console.log("NOTHING SWEPT: no custom-interactive element was found on any screen, so this proves nothing");
  await send("Target.closeTarget", { targetId: t.id }).catch(() => {});
  process.exit(1);
}
if (failures.length) {
  console.log(`NO RESPONSE TO ENTER OR SPACE: ${failures.length}`);
  for (const f of failures) console.log("  " + f);
} else {
  console.log("every custom-interactive element answered Enter or Space");
}
await send("Target.closeTarget", { targetId: t.id }).catch(() => {});
process.exit(failures.length ? 1 : 0);
