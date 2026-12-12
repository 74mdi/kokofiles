// Where the server's idle memory goes, module by module.
//
// The budget is 40 MB idle and the bench measured 41.6 MB, with a bare Bun runtime
// floor of about 28 MB. A budget that is a megabyte over is only arguable with
// numbers, so this boots the same modules the server boots, in the same order, and
// prints the resident set after each one. Run it with: bun run bench/rss-steps.ts
const mb = (n: number) => Math.round((n / 1048576) * 10) / 10;

let last = process.memoryUsage().rss;
console.log(`${"bun runtime".padEnd(30)} rss ${mb(last)} MB`);

async function step(label: string, fn: () => Promise<unknown> | unknown): Promise<void> {
  await fn();
  Bun.gc(true);
  const now = process.memoryUsage().rss;
  console.log(`${label.padEnd(30)} +${mb(now - last)} MB   rss ${mb(now)} MB`);
  last = now;
}

await step("bun:sqlite + one db", async () => {
  const { Database } = await import("bun:sqlite");
  const db = new Database(":memory:");
  db.run("CREATE TABLE t (id INTEGER PRIMARY KEY, name TEXT)");
  db.close();
});

await step("config", async () => {
  await import("../server/src/config.ts");
});

await step("util", async () => {
  await import("../server/src/util.ts");
});

await step("db + schema", async () => {
  const { openDb } = await import("../server/src/db.ts");
  const dir = `${process.env.TMPDIR ?? "/tmp"}/kfiles-rss-${Date.now()}`;
  const db = openDb(dir);
  db.close?.();
});

await step("design tokens", async () => {
  await import("../server/src/design.ts");
});

await step("app (router, http)", async () => {
  await import("../server/src/app.ts");
});

await step("routes (all handlers)", async () => {
  await import("../server/src/routes.ts");
});

await step("thumbs", async () => {
  await import("../server/src/thumbs.ts");
});

await step("zip", async () => {
  await import("../server/src/zip.ts");
});

// Loading the module only. It is not started here, and the ladder below starts the
// real server with FTP off: a ladder run next to a dev server, or a second ladder,
// finds port 2121 already held and dies with EADDRINUSE, which reads like a crash
// in the code being measured when it is a port belonging to something else.
await step("ftp", async () => {
  await import("../server/src/ftp/server.ts");
});

await step("jobs", async () => {
  await import("../server/src/jobs.ts");
});

// The listener on its own, with KFiles out of the picture: the same Bun.serve
// options the server passes, answering one fixed response.
await step("Bun.serve alone", async () => {
  const s = Bun.serve({
    port: 0,
    hostname: "127.0.0.1",
    development: false,
    idleTimeout: 60,
    fetch: () => new Response("ok"),
  });
  const res = await fetch(`http://127.0.0.1:${s.port}/`);
  await res.text();
  s.stop(true);
});

// Signing in is the one thing the server does that allocates tens of megabytes:
// argon2id with a 19 MiB arena. This is what it costs and what it leaves behind,
// because a budget sampled after a login is measuring this as well as the server.
await step("argon2id login hash", async () => {
  const hash = await Bun.password.hash("bench-password", { algorithm: "argon2id", memoryCost: 19456, timeCost: 2 });
  await Bun.password.verify("bench-password", hash);
});

await step("start the server", async () => {
  const { startServer } = await import("../server/src/index.ts");
  const dir = `${process.env.TMPDIR ?? "/tmp"}/kfiles-rss-full-${Date.now()}`;
  const running = await startServer({ port: 0, dataDir: dir, config: { ftp: { enabled: false } } });
  await Bun.sleep(500);
  return running;
});

Bun.gc(true);
console.log(`${"idle, listening".padEnd(30)} rss ${mb(process.memoryUsage().rss)} MB`);
// Resident memory moves for a while after the listener comes up, so the number a
// budget is compared against is a settled one, not the first reading.
for (const wait of [1, 3, 5]) {
  await Bun.sleep(wait * 1000);
  Bun.gc(true);
  console.log(`${`idle, +${wait}s`.padEnd(30)} rss ${mb(process.memoryUsage().rss)} MB`);
}
process.exit(0);

// Marks this file as a module so top-level await is legal.
export {};
