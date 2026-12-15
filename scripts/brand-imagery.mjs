#!/usr/bin/env node
// The three brand images in docs/screens: the README hero, the release-page image
// and the social card.
//
//   node scripts/brand-imagery.mjs            # -> docs/screens/{readme-hero,release,social}.png
//   CHROME=/path/to/chrome node scripts/brand-imagery.mjs
//
// Everything it draws is the app's own: the colours are read out of
// web/src/tokens.css (Ink, light) rather than copied here, the type is the client's
// own woff2 files, the mark is docs/brand/mark.svg, and the picture inside the hero
// is the real capture docs/screens/files-ink.png. It needs headless Chrome and
// puppeteer-core, which is not a project dependency:
//
//   npm i --no-save puppeteer-core
//
// Each image is drawn at 880 wide (the README column) and captured at 2x, so it
// lands at 1:1 and stays sharp on a retina screen. The social card is 600x315 at 2x,
// which is 1200x630.

import fs from "node:fs";
import path from "node:path";
import puppeteer from "puppeteer-core";

const ROOT = path.resolve(import.meta.dirname, "..");
const CHROME = process.env.CHROME || "/usr/bin/google-chrome";
const OUT = path.join(ROOT, "docs/screens");

// --- the tokens, read from the client so they cannot drift -------------------
const tokens = (() => {
  const css = fs.readFileSync(path.join(ROOT, "web/src/tokens.css"), "utf8");
  const block = css.match(/\[data-design="ink"\]\[data-theme="light"\]\s*\{([^}]*)\}/);
  if (!block) throw new Error("web/src/tokens.css: no Ink light block");
  // A missing token stops the build. It does not fall back to a colour: a default is
  // how these images ended up drawn in #78716C after the client had moved to #57534E,
  // and nobody notices a shade that is one step off.
  const read = (name) => {
    const hit = block[1].match(new RegExp(`--kf-${name}:\\s*([^;]+);`));
    if (!hit) {
      throw new Error(
        `web/src/tokens.css: the Ink light block has no --kf-${name}. ` +
          `The brand images take their colours from there, so this is a stop, not a default. ` +
          `Add the token back, or rename it in scripts/brand-imagery.mjs if the client renamed it on purpose.`
      );
    }
    const value = hit[1].trim();
    if (!/^(#[0-9a-fA-F]{3,8}$|rgba?\(|hsla?\()/.test(value)) {
      throw new Error(
        `web/src/tokens.css: --kf-${name} is "${value}", which is not a colour this script can draw with`
      );
    }
    return value;
  };
  return { bg: read("bg"), fg: read("fg"), muted: read("muted"), line: read("line") };
})();

// --- the mark --------------------------------------------------------------
// docs/brand/mark.svg is the mark alone on the 32-unit grid, no tile. A fill mark
// is one path that covers the field with the glyph cut out of it, so the tile is
// painted by the path and the field shows through the glyph; a stroke mark is
// drawn on top of a plain field. The form is read off the file rather than
// configured here, so there is one thing to keep right instead of two.
const markFile = path.join(ROOT, "docs/brand/mark.svg");
const markSvg = fs.readFileSync(markFile, "utf8");
const FILL_MARK = /fill-rule="evenodd"/.test(markSvg);
// the file's own fill and stroke are stripped so the colour can be set once, on the
// group that carries the mark; fill-rule, stroke-width and the caps stay as they are
const markBody = markSvg
  .replace(/^[\s\S]*?<svg[^>]*>/, "")
  .replace(/<\/svg>\s*$/, "")
  .replace(/\s(?:fill|stroke)="[^"]*"/g, "")
  .trim();

const TILE = tokens.fg; // the mark sits on the foreground colour, the field is the background
const PAINT = tokens.bg;

// the mark on a tile, at any size, centred on the same 32-unit grid.
// A fill mark's path is the square with the glyph cut out of it, so the path is the
// field: it is painted the dark colour over a light ground, and the glyph appears by
// showing that ground through the hole. A stroke mark is the other way round - a dark
// field with the mark drawn on it.
const markTile = (size) => {
  const span = FILL_MARK ? 24 : 32;
  const scale = (size / span).toFixed(4);
  const ground = FILL_MARK ? PAINT : TILE;
  const ink = FILL_MARK ? TILE : PAINT;
  const body = FILL_MARK
    ? `<g fill="${ink}" stroke="none">${markBody}</g>`
    : `<g fill="none" stroke="${ink}">${markBody}</g>`;
  return (
    `<svg width="${size}" height="${size}" viewBox="0 0 ${size} ${size}" aria-hidden="true">` +
    `<rect width="${size}" height="${size}" fill="${ground}"/>` +
    `<g transform="translate(${size / 2} ${size / 2}) scale(${scale}) translate(-16 -16)">${body}</g>` +
    `</svg>`
  );
};

// --- the one real screenshot, inlined so the page needs no server -----------
const font = (file) =>
  `data:font/woff2;base64,${fs.readFileSync(path.join(ROOT, "web/public/fonts", file)).toString("base64")}`;
const img = (file) => `data:image/png;base64,${fs.readFileSync(path.join(ROOT, file)).toString("base64")}`;

const CSS = `
@font-face { font-family: 'SG'; src: url(${font("space-grotesk-400.woff2")}) format('woff2'); font-weight: 400; }
@font-face { font-family: 'SG'; src: url(${font("space-grotesk-500.woff2")}) format('woff2'); font-weight: 500; }
@font-face { font-family: 'Mono'; src: url(${font("ibm-plex-mono-400.woff2")}) format('woff2'); font-weight: 400; }
* { margin: 0; padding: 0; box-sizing: border-box; }
html, body { background: ${tokens.bg}; color: ${tokens.fg}; font-family: 'SG', sans-serif; -webkit-font-smoothing: antialiased; }
.stage { position: relative; overflow: hidden; background: ${tokens.bg}; }
.display { font-size: 36px; line-height: 1.15; font-weight: 500; letter-spacing: -0.01em; }
.headline { font-size: 28px; line-height: 1.2; font-weight: 500; letter-spacing: -0.01em; }
.title { font-size: 18px; line-height: 1.3; font-weight: 500; }
.body { font-size: 14px; line-height: 1.55; color: ${tokens.muted}; }
.small { font-size: 12px; line-height: 1.5; color: ${tokens.muted}; }
.label { font-family: 'Mono', monospace; font-size: 11px; line-height: 1.4; letter-spacing: 0.14em; text-transform: uppercase; color: ${tokens.muted}; }
.mono { font-family: 'Mono', monospace; font-size: 11px; color: ${tokens.muted}; }
.rule { position: absolute; background: ${tokens.line}; }
.abs { position: absolute; }
`;

const page = (w, h, inner) =>
  `<!doctype html><meta charset="utf-8"><style>${CSS}
.stage { width: ${w}px; height: ${h}px; }</style><div class="stage">${inner}</div>`;

// --- 1. the README hero ------------------------------------------------------
// The capture is cropped at source row 454 of docs/screens/files-ink.png: the row
// separator after the seventh row, which is above the drop zone (it starts around
// 518). The drop zone carries the client's own copy about uploads carrying on, and
// this image is not the place to publish a claim about them. Nothing inside the
// crop is retouched. If the screens are regenerated, the rows move and this number
// has to be measured again - check that the cut still lands on a separator and no
// text is sliced.
const HERO_CROP = 454;
const hero = () => {
  const w = 880;
  const h = 286;
  const shot = { w: 544, h: Math.round((HERO_CROP * 544) / 1402), x: 316, y: 50 };
  return page(
    w,
    h,
    `
  <div class="abs" style="left:44px;top:38px">${markTile(40)}</div>
  <div class="abs display" style="left:44px;top:100px">KFiles<span class="label" style="margin-left:10px;vertical-align:5px;letter-spacing:0.18em">Koko</span></div>
  <div class="abs body" style="left:44px;top:154px;width:250px">Your files, on your server, in one Bun process. The web client, FTP and a phone that pairs by QR.</div>
  <div class="abs label" style="left:44px;top:238px;font-size:10px">Ink · Trove</div>
  <div class="abs" style="left:${shot.x}px;top:${shot.y}px;width:${shot.w}px;height:${shot.h}px;overflow:hidden">
    <img src="${img("docs/screens/files-ink.png")}" style="width:100%;display:block">
  </div>`
  );
};

// --- 2. the release page image ----------------------------------------------
// Every row states something the client demonstrates. "Interrupted" is deliberately
// the weakest true sentence: the upload keeps its chunks and re-sending moves only
// what is missing. Do not strengthen it to "carries on by itself" without a run that
// shows it.
const release = () => {
  const w = 880;
  const h = 440;
  const rows = [
    ["Dedup", "The same bytes are stored once, however many times they arrive."],
    ["Interrupted", "An interrupted upload keeps what it has: re-sending the file moves only the missing part."],
    ["Designs", "Ink and Trove, switched live behind one token layer."],
  ];
  return page(
    w,
    h,
    `
  <div class="abs" style="left:56px;top:48px">${markTile(36)}</div>
  <div class="abs title" style="left:104px;top:56px">KFiles</div>
  <div class="abs mono" style="right:56px;top:62px">0.1.0</div>
  <div class="rule" style="left:56px;top:116px;width:${w - 112}px;height:1px"></div>
  <div class="abs headline" style="left:56px;top:150px">Everything in one process.</div>
  ${rows
    .map(
      ([k, v], i) => `
  <div class="abs label" style="left:56px;top:${222 + i * 44}px;line-height:44px">${k}</div>
  <div class="abs body" style="left:200px;top:${222 + i * 44}px;line-height:44px;width:${w - 256}px">${v}</div>`
    )
    .join("")}
  <div class="rule" style="left:56px;top:${222 + 3 * 44}px;width:${w - 112}px;height:1px"></div>
  <div class="abs mono" style="left:56px;top:${222 + 3 * 44 + 18}px">github.com/74mdi/kokofiles</div>
  <div class="abs mono" style="right:56px;top:${222 + 3 * 44 + 18}px">bun · sqlite · compose</div>`
  );
};

// --- 3. the social card ------------------------------------------------------
const social = () => {
  const w = 600;
  const h = 315;
  return page(
    w,
    h,
    `
  <div class="abs" style="left:48px;top:48px">${markTile(72)}</div>
  <div class="abs display" style="left:48px;top:166px">KFiles</div>
  <div class="abs body" style="left:48px;top:212px;width:460px">Self-hosted personal cloud, in one process.</div>
  <div class="abs mono" style="left:48px;top:268px">github.com/74mdi/kokofiles</div>
  <div class="abs label" style="right:48px;top:268px;font-size:10px">Ink · Trove</div>`
  );
};

const SHOTS = { "readme-hero": hero, release, social };

const browser = await puppeteer.launch({
  executablePath: CHROME,
  args: ["--no-sandbox", "--disable-dev-shm-usage", "--font-render-hinting=none", "--force-color-profile=srgb"],
});
const tab = await browser.newPage();
fs.mkdirSync(OUT, { recursive: true });
for (const [name, fn] of Object.entries(SHOTS)) {
  const html = fn();
  if (process.env.DUMP) fs.writeFileSync(`/tmp/${name}.html`, html);
  const [, w, h] = html.match(/\.stage \{ width: (\d+)px; height: (\d+)px/).map(Number);
  await tab.setViewport({ width: w, height: h, deviceScaleFactor: 2 });
  await tab.setContent(html, { waitUntil: "load" });
  await tab.evaluate(() => document.fonts.ready);
  await tab.evaluate(() =>
    Promise.all(
      [...document.images].map((i) => (i.complete ? 1 : new Promise((r) => { i.onload = i.onerror = r; })))
    )
  );
  const file = path.join(OUT, `${name}.png`);
  await tab.screenshot({ path: file, clip: { x: 0, y: 0, width: w, height: h } });
  console.log(`${name} ${w}x${h} @2x ${fs.statSync(file).size} bytes`);
}
await browser.close();
