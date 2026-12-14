// Captures the web client for the README and the release pages. Real screenshots
// of the running client, not mockups: it signs in with the owner password the
// server wrote at first start, drives the client with Chrome, and writes PNGs to
// screens-raw/ for scripts/imagery.sh to compose.
//
//   bun run dev                                   # in another shell
//   npm i --no-save puppeteer-core                # not a project dependency
//   node scripts/capture-screens.mjs              # -> screens-raw/*.png
//
// Needs Chrome at CHROME (default /usr/bin/google-chrome). The instance it
// points at should already hold a few files, or the list will be empty.
import fs from 'node:fs';
import path from 'node:path';

const BASE = process.env.KF_BASE || 'http://127.0.0.1:8787';
const CHROME = process.env.CHROME || '/usr/bin/google-chrome';
const OUT = path.resolve(process.env.OUT || 'screens-raw');
const ROOT = path.resolve(import.meta.dirname, '..');

const puppeteer = (await import('puppeteer-core')).default;

async function signIn() {
  if (process.env.KF_SESSION) return process.env.KF_SESSION;
  const pw = process.env.KF_PASSWORD ||
    fs.readFileSync(path.join(ROOT, 'data/INITIAL_PASSWORD'), 'utf8').trim();
  const r = await fetch(`${BASE}/api/auth/login`, {
    method: 'POST',
    headers: { 'content-type': 'application/json' },
    body: JSON.stringify({ username: 'owner', password: pw }),
  });
  if (!r.ok) throw new Error(`sign-in failed: ${r.status} ${await r.text()}`);
  const cookie = r.headers.getSetCookie?.().find(c => c.startsWith('kf_session=')) ||
    (r.headers.get('set-cookie') || '');
  const value = /kf_session=([^;]+)/.exec(cookie)?.[1];
  if (!value) throw new Error('no kf_session cookie came back');
  return value;
}

const SESSION = await signIn();
const setSettings = async (patch) => {
  const r = await fetch(`${BASE}/api/settings`, {
    method: 'PATCH',
    headers: { 'content-type': 'application/json', cookie: `kf_session=${SESSION}` },
    body: JSON.stringify(patch),
  });
  if (!r.ok) throw new Error(`settings ${r.status} ${await r.text()}`);
};

fs.mkdirSync(OUT, { recursive: true });
const browser = await puppeteer.launch({
  executablePath: CHROME,
  headless: 'new',
  args: ['--no-sandbox', '--disable-dev-shm-usage', '--force-color-profile=srgb', '--hide-scrollbars'],
});

const shot = async (name, { url = '/', width = 1440, height = 660, dpr = 2, dark = false, wait = 900 }) => {
  const ctx = await browser.createBrowserContext();
  const page = await ctx.newPage();
  await page.setViewport({ width, height, deviceScaleFactor: dpr });
  await page.setCookie({ name: 'kf_session', value: SESSION, domain: new URL(BASE).hostname, path: '/' });
  await page.emulateMediaFeatures([{ name: 'prefers-color-scheme', value: dark ? 'dark' : 'light' }]);
  await page.goto(BASE + url, { waitUntil: 'networkidle0', timeout: 30000 });
  await page.evaluate(() => document.fonts.ready);
  await new Promise(r => setTimeout(r, wait));
  await page.screenshot({ path: path.join(OUT, `${name}.png`) });
  console.log(name);
  await ctx.close();
};

// Files, both designs, both themes, and the phone layout of each design.
await setSettings({ design: 'ink', theme: 'light' });
await shot('files-ink', { url: '/' });
await shot('files-mobile-ink', { url: '/', width: 390, height: 780, dpr: 3 });
await setSettings({ design: 'ink', theme: 'dark' });
await shot('files-ink-dark', { url: '/', dark: true });
await setSettings({ design: 'trove', theme: 'light' });
await shot('files-trove', { url: '/' });
await shot('files-mobile-trove', { url: '/', width: 390, height: 780, dpr: 3 });

// The rest of the product, in the default design.
await setSettings({ design: 'ink', theme: 'light' });
for (const [name, url] of [['shares', '/shares'], ['settings', '/settings'], ['trash', '/trash']]) {
  await shot(name, { url, height: 900 });
}

await browser.close();
