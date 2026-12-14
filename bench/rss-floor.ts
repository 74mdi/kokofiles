// What the idle-memory budget is actually measuring.
//
// The budget is 40 MB idle and the server sits at about 41. A number a megabyte over is
// only arguable with a distribution, so this measures the same thing at four heights, five
// boots each, and prints the median resident size at every rung:
//
//   1. the runtime alone, no server
//   2. + Bun.serve answering one route
//   3. + the SQLite index the server opens at boot
//   4. the KFiles server itself, on the documented start command
//
// If rung 1 already costs most of the budget, the budget is measuring Bun and the honest
// next step is a different number, not a smaller data structure.
//
// Run it with: bun run bench/rss-floor.ts
import { mkdtempSync, readFileSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";

const BOOTS = Number(process.env.BOOTS ?? 5);
const mb = (kb: number) => Math.round((kb / 1024) * 10) / 10;

function rssKb(pid: number): number {
  try {
    const status = readFileSync(`/proc/${pid}/status`, "utf8");
    const m = /VmRSS:\s+(\d+) kB/.exec(status);
    return m ? Number(m[1]) : 0;
  } catch {
    return 0;
  }
}

function median(values: number[]): number {
  const sorted = [...values].sort((a, b) => a - b);
  const mid = Math.floor(sorted.length / 2);
  return sorted.length % 2 ? sorted[mid]! : Math.round((sorted[mid - 1]! + sorted[mid]!) / 2);
}

/** Boot one variant, read its resident size once it has settled, stop it. */
async function sample(label: string, script: string, settleMs = 1500): Promise<number> {
  const proc = Bun.spawn([process.execPath, "-e", script], { stdout: "ignore", stderr: "ignore" });
  await Bun.sleep(settleMs);
  const kb = rssKb(proc.pid);
  proc.kill();
  await proc.exited;
  if (!kb) console.error(`${label}: could not read /proc/${proc.pid}/status`);
  return kb;
}

const runtime = `await Bun.sleep(4000);`;
const serve = `Bun.serve({ port: 0, hostname: "127.0.0.1", fetch() { return new Response("ok"); } }); await Bun.sleep(4000);`;
const serveSqlite = `
  const { Database } = await import("bun:sqlite");
  const db = new Database(":memory:");
  db.exec("PRAGMA journal_mode=WAL; CREATE TABLE IF NOT EXISTS t(a TEXT);");
  Bun.serve({ port: 0, hostname: "127.0.0.1", fetch() { return new Response("ok"); } });
  await Bun.sleep(4000);
`;

async function serverSample(): Promise<number> {
  const dir = mkdtempSync(join(tmpdir(), "kfiles-floor-"));
  const port = 21000 + Math.floor(Math.random() * 2000);
  const proc = Bun.spawn([process.execPath, "run", "server/src/index.ts"], {
    stdout: "ignore",
    stderr: "ignore",
    env: { ...process.env, KFILES_DATA_DIR: dir, KFILES_PASSWORD: "floorpass", KFILES_SERVER_PORT: String(port) },
  });
  for (let i = 0; i < 60; i++) {
    try {
      const res = await fetch(`http://127.0.0.1:${port}/api/health`);
      if (res.ok) break;
    } catch {}
    await Bun.sleep(100);
  }
  await Bun.sleep(1500);
  const kb = rssKb(proc.pid);
  proc.kill();
  await proc.exited;
  rmSync(dir, { recursive: true, force: true });
  return kb;
}

const rungs: { label: string; samples: number[] }[] = [
  { label: "bun runtime, no server", samples: [] },
  { label: "+ Bun.serve, one route", samples: [] },
  { label: "+ bun:sqlite index", samples: [] },
  { label: "KFiles server, idle", samples: [] },
];

for (let i = 0; i < BOOTS; i++) {
  rungs[0]!.samples.push(await sample(rungs[0]!.label, runtime));
  rungs[1]!.samples.push(await sample(rungs[1]!.label, serve));
  rungs[2]!.samples.push(await sample(rungs[2]!.label, serveSqlite));
  rungs[3]!.samples.push(await serverSample());
}

console.log(`\nidle resident size, ${BOOTS} boots each, median of the samples:\n`);
let previous = 0;
for (const rung of rungs) {
  const med = median(rung.samples);
  const delta = previous ? `+${mb(med - previous)} MB` : "";
  console.log(
    `  ${rung.label.padEnd(26)} ${String(mb(med)).padStart(6)} MB  ${delta.padStart(9)}` +
      `   samples ${rung.samples.map((kb) => mb(kb)).join(", ")}`,
  );
  previous = med;
}
const runtimeMed = median(rungs[0]!.samples);
const serverMed = median(rungs[3]!.samples);
console.log(
  `\n  of the ${mb(serverMed)} MB the idle server holds, ${mb(runtimeMed)} MB is the runtime before it opens a socket:\n` +
    `  ${Math.round((runtimeMed / serverMed) * 100)}% of the reading the budget measures.\n`,
);
