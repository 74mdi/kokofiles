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

await step("ftp", async () => {
  await import("../server/src/ftp/server.ts");
});

await step("jobs", async () => {
  await import("../server/src/jobs.ts");
});

await step("start the server", async () => {
  const { startServer } = await import("../server/src/index.ts");
  const dir = `${process.env.TMPDIR ?? "/tmp"}/kfiles-rss-full-${Date.now()}`;
  const running = await startServer({ port: 0, dataDir: dir });
  await Bun.sleep(500);
  return running;
});

Bun.gc(true);
console.log(`${"idle, listening".padEnd(30)} rss ${mb(process.memoryUsage().rss)} MB`);
process.exit(0);
