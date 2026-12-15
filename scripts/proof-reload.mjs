// Proof that a reload picks an upload up where it stopped, driven in a real browser.
//
//   bun run dev is not needed: this starts its own server on 8794 with a throwaway data dir
//   npm i --no-save puppeteer-core      # not a project dependency, as capture-screens.mjs needs
//   node scripts/proof-reload.mjs
//
// Needs Chrome at CHROME (default /usr/bin/google-chrome), and a built web client, because
// the page it drives is the real one: run `bun run build` first if web/dist is missing.
//
// Starts a server on 8794 with a throwaway data dir, opens the client in Chrome, sends
// a 10 MiB file, cuts the connection after two chunks by aborting the third, reloads the
// page, sends the same file again, and prints which chunks went up before and after the
// reload. Then it downloads the file and compares the sha256 with the original.
//
// What the drop zone claims: "If the connection drops, drop the same file again. It
// continues from the last chunk the server kept." What that means in numbers: the second
// attempt must not send chunk 0 again. It prints PASS or FAIL against that, and the numbers
// either way, so the claim is checked rather than trusted.
import fs from 'node:fs';
import path from 'node:path';
import crypto from 'node:crypto';
import { spawn } from 'node:child_process';
import puppeteer from 'puppeteer-core';

const REPO = path.resolve(import.meta.dirname, '..');
const PORT = process.env.KF_PORT || '8794';
const BASE = `http://127.0.0.1:${PORT}`;
const CHROME = process.env.CHROME || '/usr/bin/google-chrome';
const FILE = process.env.KF_FILE || '/tmp/upload-reload.bin';
const SIZE = 10 * 1024 * 1024;

// a file big enough to be three 4 MiB chunks, with a sha we can check at the end
if (!fs.existsSync(FILE) || fs.statSync(FILE).size !== SIZE) {
  fs.writeFileSync(FILE, crypto.randomBytes(SIZE));
}
const sha = crypto.createHash('sha256').update(fs.readFileSync(FILE)).digest('hex');

const env = {
  ...process.env,
  KFILES_DATA_DIR: '/tmp/reloaddata',
  KFILES_PASSWORD: 'relpw',
  KFILES_SERVER_PORT: PORT,
  KFILES_FTP_ENABLED: 'false',
  PATH: `${process.env.HOME}/.bun/bin:${process.env.PATH}`,
};
fs.rmSync('/tmp/reloaddata', { recursive: true, force: true });
const server = spawn('bun', ['run', 'server/src/index.ts'], { cwd: REPO, env, stdio: 'ignore' });

const sleep = (ms) => new Promise((r) => setTimeout(r, ms));
let up = false;
for (let i = 0; i < 80; i++) {
  try {
    const r = await fetch(`${BASE}/api/health`);
    if (r.ok) { up = true; break; }
  } catch {}
  await sleep(250);
}
if (!up) { console.error('server did not come up'); server.kill(); process.exit(2); }

const login = await fetch(`${BASE}/api/auth/login`, {
  method: 'POST', headers: { 'content-type': 'application/json' },
  body: JSON.stringify({ username: 'owner', password: 'relpw' }),
});
const session = /kf_session=([^;]+)/.exec(login.headers.getSetCookie().join('; '))?.[1];
if (!session) { console.error('no session'); server.kill(); process.exit(2); }

const browser = await puppeteer.launch({
  executablePath: CHROME,
  args: ['--no-sandbox', '--disable-dev-shm-usage', '--hide-scrollbars'],
});
const page = await browser.newPage();
await page.setViewport({ width: 1440, height: 900 });
await page.setCookie({ name: 'kf_session', value: session, domain: '127.0.0.1', path: '/' });

const chunkIndex = (url) => {
  const m = /\/api\/upload\/([^/]+)\/(\d+)$/.exec(url);
  return m ? Number(m[2]) : null;
};

// --- first attempt: cut the connection after two chunks ----------------------
const first = [];
let cutting = true;
await page.setRequestInterception(true);
page.on('request', (req) => {
  const i = chunkIndex(req.url());
  if (i === null) return req.continue();
  if (cutting && first.length >= 2) { req.abort('failed'); return; }
  first.push(i);
  req.continue();
});

await page.goto(`${BASE}/files`, { waitUntil: 'networkidle0' });
await page.evaluate(() => document.fonts.ready);
// the client makes its file input on demand and clicks it, so take the file chooser
const chooser = page.waitForFileChooser({ timeout: 15000 });
await page.evaluate(() => {
  const btn = [...document.querySelectorAll('button')].find((b) => b.textContent.trim().startsWith('Upload'));
  if (!btn) throw new Error('no Upload button');
  btn.click();
});
await (await chooser).accept([FILE]);
await sleep(6000);
const pending = await page.evaluate(() => localStorage.getItem('kf-pending-uploads'));
const noticeBefore = await page.evaluate(() => document.body.innerText.slice(0, 600));

// --- the reload -------------------------------------------------------------
cutting = false;
await page.reload({ waitUntil: 'networkidle0' });
await page.evaluate(() => document.fonts.ready);
const second = [];
page.removeAllListeners('request');
page.on('request', (req) => {
  const i = chunkIndex(req.url());
  if (i !== null) second.push(i);
  req.continue();
});
const chooser2 = page.waitForFileChooser({ timeout: 15000 });
await page.evaluate(() => {
  const btn = [...document.querySelectorAll('button')].find((b) => b.textContent.trim().startsWith('Upload'));
  if (!btn) throw new Error('no Upload button');
  btn.click();
});
await (await chooser2).accept([FILE]);
await sleep(9000);

// --- what the server has ----------------------------------------------------
const files = await (await fetch(`${BASE}/api/files`, { headers: { cookie: `kf_session=${session}` } })).json();
const entry = (files.files || []).find((f) => f.name === 'upload-reload.bin');
let back = null;
if (entry) {
  const buf = Buffer.from(await (await fetch(`${BASE}/api/files/${entry.id}`, { headers: { cookie: `kf_session=${session}` } })).arrayBuffer());
  back = crypto.createHash('sha256').update(buf).digest('hex');
}

console.log('first attempt, chunks that went up:', JSON.stringify(first));
console.log('pending record in localStorage:', pending ? 'yes' : 'no');
console.log('after the reload, chunks that went up:', JSON.stringify(second));
console.log('server stored the file:', entry ? `${entry.name} ${entry.size} bytes` : 'no');
console.log('downloaded bytes match the original:', back === sha);
console.log('page text after the interrupted attempt (first 300):', JSON.stringify(noticeBefore.slice(0, 300)));
const resumed = second.length > 0 && !second.includes(0) && second.every((i) => !first.includes(i));
const ok = resumed && back === sha && !!entry;
console.log('RELOAD PROOF:', ok ? 'PASS' : 'FAIL');
await browser.close();
server.kill();
process.exit(0);
