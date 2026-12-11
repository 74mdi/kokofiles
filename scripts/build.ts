// bun run build: tokens -> css -> js -> dist, then report the gzipped JS size against the 120 KB budget.
import { mkdirSync, rmSync, cpSync, readdirSync, statSync } from "node:fs";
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

cpSync(join(root, "web", "index.html"), join(dist, "index.html"));
cpSync(join(root, "web", "public"), join(dist), { recursive: true });

const files = readdirSync(join(dist, "assets")).map((name) => {
  const path = join(dist, "assets", name);
  const bytes = statSync(path).size;
  const gz = gzipSync(Buffer.from(require("node:fs").readFileSync(path))).length;
  return { name, bytes, gz };
});
const jsTotal = files.filter((f) => f.name.endsWith(".js")).reduce((n, f) => n + f.gz, 0);
const cssTotal = files.filter((f) => f.name.endsWith(".css")).reduce((n, f) => n + f.gz, 0);

console.log("");
for (const f of files) {
  console.log(`  ${f.name.padEnd(16)} ${(f.bytes / 1024).toFixed(1)} KB raw   ${(f.gz / 1024).toFixed(1)} KB gz`);
}
console.log(`\n  js gzipped:  ${(jsTotal / 1024).toFixed(1)} KB (budget < ${BUDGET_KB} KB)`);
console.log(`  css gzipped: ${(cssTotal / 1024).toFixed(1)} KB`);
console.log(`  build ${jsTotal / 1024 < BUDGET_KB ? "within" : "OVER"} the js budget\n`);
if (jsTotal / 1024 >= BUDGET_KB) process.exitCode = 1;
