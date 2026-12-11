// bun run build: tokens -> css -> js -> dist, then report the gzipped JS size against the 120 KB budget.
import { mkdirSync, rmSync, cpSync, readdirSync, readFileSync, statSync, writeFileSync, renameSync, unlinkSync } from "node:fs";
import { createHash } from "node:crypto";
import { join } from "node:path";
import { gzipSync } from "node:zlib";

const root = process.cwd();
const dist = join(root, "web", "dist");
const BUDGET_KB = 120;

rmSync(dist, { recursive: true, force: true });
mkdirSync(join(dist, "assets"), { recursive: true });

console.log("· design tokens");
await Bun.write("/tmp/_gen.log", "");
const gen = Bun.spawnSync([process.execPath, "run", "scripts/gen-tokens.ts"], { cwd: root, stdout: "inherit", stderr: "inherit" });
if (gen.exitCode !== 0) process.exit(gen.exitCode ?? 1);

console.log("· styles (tailwind + daisyui)");
const css = Bun.spawnSync(
  [process.execPath, "x", "@tailwindcss/cli", "-i", "web/src/app.css", "-o", "web/dist/assets/app.css", "--minify"],
  { cwd: root, stdout: "inherit", stderr: "inherit" },
);
if (css.exitCode !== 0) process.exit(css.exitCode ?? 1);

console.log("· client");
const js = Bun.spawnSync(
  [process.execPath, "build", "web/src/main.ts", "--outdir", "web/dist/assets", "--minify", "--target", "browser", "--entry-naming", "app.js"],
  { cwd: root, stdout: "inherit", stderr: "inherit" },
);
if (js.exitCode !== 0) process.exit(js.exitCode ?? 1);

console.log("· upload hash worker");
const worker = Bun.spawnSync(
  [process.execPath, "build", "web/src/worker/hash.ts", "--outdir", "web/dist/assets", "--minify", "--target", "browser", "--entry-naming", "hash.js"],
  { cwd: root, stdout: "inherit", stderr: "inherit" },
);
if (worker.exitCode !== 0) process.exit(worker.exitCode ?? 1);

cpSync(join(root, "web", "public"), join(dist), { recursive: true });

// Hash the client bundle so the server can serve it immutable, and point the
// hash worker at its own hashed name before hashing app.js.
const assets = join(dist, "assets");
const hashOf = (bytes: Buffer | string) => createHash("sha256").update(bytes).digest("hex").slice(0, 8);
const workerHash = hashOf(readFileSync(join(assets, "hash.js")));
renameSync(join(assets, "hash.js"), join(assets, `hash-${workerHash}.js`));

let appSrc = readFileSync(join(assets, "app.js"), "utf8").replace("/assets/hash.js", `/assets/hash-${workerHash}.js`);
writeFileSync(join(assets, "app.js"), appSrc);
const appHash = hashOf(appSrc);
renameSync(join(assets, "app.js"), join(assets, `app-${appHash}.js`));

// The stylesheet goes inline: it is small, and one fewer blocking request is
// the cheapest first-paint win available.
const cssText = readFileSync(join(assets, "app.css"), "utf8");
unlinkSync(join(assets, "app.css"));

const html = readFileSync(join(root, "web", "index.html"), "utf8")
  .replace("</head>", `<style>${cssText}</style>\n  </head>`)
  .replace("/assets/app.js", `/assets/app-${appHash}.js`);
writeFileSync(join(dist, "index.html"), html);

const files = readdirSync(join(dist, "assets")).map((name) => {
  const path = join(dist, "assets", name);
  const bytes = statSync(path).size;
  const gz = gzipSync(Buffer.from(require("node:fs").readFileSync(path))).length;
  return { name, bytes, gz };
});
const jsTotal = files.filter((f) => f.name.endsWith(".js")).reduce((n, f) => n + f.gz, 0);
const cssTotal = gzipSync(Buffer.from(cssText)).length;

console.log("");
for (const f of files) {
  console.log(`  ${f.name.padEnd(16)} ${(f.bytes / 1024).toFixed(1)} KB raw   ${(f.gz / 1024).toFixed(1)} KB gz`);
}
console.log(`\n  js gzipped:  ${(jsTotal / 1024).toFixed(1)} KB (budget < ${BUDGET_KB} KB)`);
console.log(`  css gzipped: ${(cssTotal / 1024).toFixed(1)} KB`);
console.log(`  build ${jsTotal / 1024 < BUDGET_KB ? "within" : "OVER"} the js budget\n`);
if (jsTotal / 1024 >= BUDGET_KB) process.exitCode = 1;
