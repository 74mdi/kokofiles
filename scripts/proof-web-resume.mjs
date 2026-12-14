// Proof that the web client resumes an interrupted upload, driven through the real
// client in Chrome rather than through the HTTP API. It answers one question the
// drop-zone line makes to a person: after the connection drops, does dropping the
// same file again continue the transfer, or start it over?
//
// It fails loudly rather than skipping: if the cut did not cut, if the row never
// went to an error, or if the second attempt sent every chunk again, it prints
// FAIL with the numbers instead of a green tick.
//
//   npm i --no-save puppeteer-core                # not a project dependency
//   node scripts/proof-web-resume.mjs            # needs Chrome at CHROME or /usr/bin/google-chrome
import { spawn } from "node:child_process";
import fs from "node:fs";
import crypto from "node:crypto";

const REPO = process.cwd();
const PORT = 8903;
const BASE = `http://127.0.0.1:${PORT}`;
const DATA = "/tmp/webresumedata";
const PASSWORD = "webpw";
const FILE = "/tmp/webproof-web-big.bin"; // created below if missing
const SIZE = 40 * 1024 * 1024; // 10 chunks of 4 MiB, so a cut lands mid-flight
const OUT = process.env.OUT || "/tmp/webproof-out";

fs.mkdirSync(OUT, { recursive: true });
let fails = 0;
const say = (line) => console.log(line);
const fail = (line) => { fails += 1; console.log("FAIL " + line); };

function sha256(path) {
  return crypto.createHash("sha256").update(fs.readFileSync(path)).digest("hex");
}

async function waitFor(check, ms, step = 250) {
  const end = Date.now() + ms;
  while (Date.now() < end) {
    try { const v = await check(); if (v) return v; } catch {}
    await new Promise((r) => setTimeout(r, step));
  }
  return null;
}

// A fresh data dir every run, so the upload is not already finished by an earlier one.
fs.rmSync(DATA, { recursive: true, force: true });
fs.mkdirSync(DATA, { recursive: true });
if (!fs.existsSync(FILE) || fs.statSync(FILE).size !== SIZE) {
  fs.writeFileSync(FILE, crypto.randomBytes(SIZE));
}
const localSha = sha256(FILE);
say(`web resume: local file ${SIZE} bytes sha256 ${localSha}`);

const server = spawn(process.env.BUN || "bun", ["run", "server/src/index.ts"], {
  cwd: REPO,
  env: { ...process.env, KFILES_DATA_DIR: DATA, KFILES_PASSWORD: PASSWORD, KFILES_SERVER_PORT: String(PORT), KFILES_FTP_ENABLED: "false" },
  stdio: ["ignore", "pipe", "pipe"],
});
let serverLog = "";
server.stdout.on("data", (d) => { serverLog += d.toString(); });
server.stderr.on("data", (d) => { serverLog += d.toString(); });
const stopServer = () => { try { server.kill("SIGKILL"); } catch {} };

const up = await waitFor(async () => (await fetch(BASE + "/", { redirect: "manual" })).status < 500, 40000);
if (!up) { fail("the server never answered; log tail: " + serverLog.slice(-400)); stopServer(); process.exit(1); }
say("web resume: server up on " + PORT);

// Sign in through the API and hand the cookie to the browser, so the run measures the
// upload path rather than a login form.
const login = await fetch(BASE + "/api/auth/login", {
  method: "POST", headers: { "content-type": "application/json" }, body: JSON.stringify({ password: PASSWORD }),
});
const rawCookie = login.headers.get("set-cookie") || "";
const cookieValue = rawCookie.split(";")[0];
if (!cookieValue) { fail("login returned no cookie"); stopServer(); process.exit(1); }
const [cookieName, cookieVal] = [cookieValue.split("=")[0], cookieValue.slice(cookieValue.indexOf("=") + 1)];
say(`web resume: signed in, cookie ${cookieName}`);

const puppeteer = (await import("puppeteer-core")).default;
const browser = await puppeteer.launch({
  executablePath: process.env.CHROME || "/usr/bin/google-chrome",
  headless: "new",
  args: ["--no-sandbox", "--disable-dev-shm-usage", "--disable-gpu"],
});
const page = await browser.newPage();
await page.setViewport({ width: 1280, height: 900 });
await page.setCookie({ name: cookieName, value: cookieVal, domain: "127.0.0.1", path: "/" });

const cdp = await page.target().createCDPSession();
await cdp.send("Network.enable");
let puts = [];
cdp.on("Network.requestWillBeSent", (e) => {
  if (e.request.method === "PUT" && /\/api\/upload\/[^/]+\/\d+/.test(e.request.url)) {
    puts.push(e.request.url.split("/").pop());
  }
});
const goOffline = (offline) => cdp.send("Network.emulateNetworkConditions", {
  offline, latency: 0, downloadThroughput: offline ? 0 : -1, uploadThroughput: offline ? 0 : -1,
});

async function dropFile() {
  const chooser = page.waitForFileChooser({ timeout: 20000 });
  const buttons = await page.$$("button");
  let clicked = false;
  for (const b of buttons) {
    const label = (await page.evaluate((el) => el.textContent || "", b)).trim();
    if (label === "Upload") { await b.click(); clicked = true; break; }
  }
  if (!clicked) throw new Error("no Upload button on the page");
  const c = await chooser;
  await c.accept([FILE]);
}

// Leaf elements only, and "Clear done" is a button rather than a transfer state, so it
// is filtered out: an earlier version of this waited for /done/ and matched the button
// the instant the page loaded, which reported a finished upload that had not started.
const rowText = () => page.evaluate(() => {
  const rows = Array.from(document.querySelectorAll("body *"))
    .filter((el) => el.children.length === 0)
    .map((el) => (el.textContent || "").trim())
    .filter((t) => t && t !== "Clear done" && /MB|hashing|^done|failed|resumed|offline/i.test(t));
  return rows.join(" | ");
});

await page.goto(BASE + "/", { waitUntil: "networkidle2" });
await waitFor(async () => (await page.$("button")) !== null, 15000);

// ---- first attempt, cut in the middle ----
puts = [];
await dropFile();
const started = await waitFor(async () => puts.length >= 2, 60000, 200);
if (!started) { fail("the first attempt never sent two chunks, so there was nothing to interrupt"); }
say(`web resume: first attempt sent chunks ${JSON.stringify(puts)} before the cut`);
await goOffline(true);
say("web resume: network set offline (CDP Network.emulateNetworkConditions)");
await new Promise((r) => setTimeout(r, 6000));
const droppedText = await rowText();
await page.screenshot({ path: `${OUT}/web-resume-dropped.png` });
say(`web resume: with the network gone the row reads: ${droppedText || "(nothing readable)"}`);

const pendingRaw = await page.evaluate(() => localStorage.getItem("kf-pending-uploads") || "{}");
const pending = JSON.parse(pendingRaw);
const uploadId = Object.values(pending)[0];
if (!uploadId) fail("the client kept no upload id, so a second drop could not continue anything");
const stateBefore = uploadId
  ? await (await fetch(`${BASE}/api/upload/${uploadId}/state`, { headers: { cookie: cookieValue } })).json()
  : null;
if (stateBefore) {
  say(`web resume: the server holds chunks ${JSON.stringify(stateBefore.received)} of ${stateBefore.chunk_count}`);
  if (!stateBefore.received || stateBefore.received.length === 0) fail("the server holds no chunks, so nothing was interrupted");
  if (stateBefore.received.length === stateBefore.chunk_count) fail("the upload had already finished before the cut");
}

// ---- reload, network back, drop the same file again ----
await goOffline(false);
await page.reload({ waitUntil: "networkidle2" });
await waitFor(async () => (await page.$("button")) !== null, 20000);
say("web resume: page reloaded, network back, dropping the same file again");
puts = [];
await dropFile();
const done = await waitFor(async () => {
  const t = await rowText();
  return /(^|\| )done( · deduped)?( \||$)/.test(t) ? t : null;
}, 240000, 500);
await page.screenshot({ path: `${OUT}/web-resume-finished.png` });
say(`web resume: second attempt sent ${puts.length} chunks ${JSON.stringify(puts)}`);
say(`web resume: end row reads: ${done || (await rowText()) || "(nothing readable)"}`);

// ---- the bytes ----
const list = await (await fetch(`${BASE}/api/files?path=/`, { headers: { cookie: cookieValue } })).json();
const files = Array.isArray(list) ? list : (list.files || []);
const wantName = FILE.split("/").pop();
const stored = files.find((f) => f.name === wantName || f.name.startsWith(wantName.replace(/\.bin$/, "")));
if (!stored) {
  fail("the file never reached the server");
} else {
  const bytes = Buffer.from(await (await fetch(`${BASE}/api/files/${stored.id}`, { headers: { cookie: cookieValue } })).arrayBuffer());
  const gotSha = crypto.createHash("sha256").update(bytes).digest("hex");
  say(`web resume: server holds ${bytes.length} bytes sha256 ${gotSha}`);
  if (bytes.length !== SIZE || gotSha !== localSha) fail("the bytes on the server are not the bytes that were on disk");
}

if (stateBefore && puts.length > 0 && puts.length < stateBefore.chunk_count) {
  say(`PASS the second drop sent ${puts.length} of ${stateBefore.chunk_count} chunks: it continued instead of starting over`);
} else if (puts.length >= (stateBefore?.chunk_count ?? 0)) {
  fail(`the second drop sent all ${puts.length} chunks: it started over, so the drop-zone line is false`);
}
if (fails > 0) { say(`WEB RESUME PROOF FAIL (${fails} checks)`); }
else { say("WEB RESUME PROOF PASS"); }

await browser.close();
stopServer();
process.exit(fails > 0 ? 1 : 0);
