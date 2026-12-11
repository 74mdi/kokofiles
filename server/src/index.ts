// KFiles entry point: one process, one port, the web client served from the same server.
import { mkdirSync } from "node:fs";
import { loadConfig, type Config } from "./config.ts";
import { openDb } from "./db.ts";
import { createApp, makeDirs } from "./app.ts";
import { ensureOwner } from "./http/auth.ts";
import { registerRoutes } from "./routes.ts";
import { startFtp } from "./ftp/server.ts";
import { startJobs } from "./jobs.ts";
import { uid, now } from "./util.ts";

export type StartOverrides = {
  port?: number;
  dataDir?: string;
  config?: { [K in keyof Config]?: Partial<Config[K]> };
};

function applyOverrides(cfg: Config, overrides: StartOverrides): void {
  for (const [section, values] of Object.entries(overrides.config ?? {})) {
    Object.assign((cfg as any)[section], values);
  }
}

export async function startServer(overrides: StartOverrides = {}) {
  const cfg = loadConfig();
  if (overrides.port !== undefined) cfg.server.port = overrides.port;
  if (overrides.dataDir) cfg.server.data_dir = overrides.dataDir;
  applyOverrides(cfg, overrides);
  const dirs = makeDirs(cfg.server.data_dir);
  for (const d of [dirs.root, dirs.files, dirs.tree, dirs.tmp, dirs.thumbs]) mkdirSync(d, { recursive: true });
  const db = openDb(dirs.db);
  const owner = await ensureOwner(db, cfg, dirs.root);
  const root = db.query<{ id: string }, [string]>("SELECT id FROM folders WHERE user_id = ? AND path = '/'").get(owner.id);
  if (!root) {
    const t = now();
    db.query("INSERT INTO folders(id, user_id, parent_id, name, path, created_at, updated_at) VALUES(?,?,?,?,?,?,?)")
      .run(uid(), owner.id, null, "", "/", t, t);
  }

  const app = createApp(cfg, db, dirs);
  registerRoutes(app);

  const server = Bun.serve({
    port: cfg.server.port,
    hostname: cfg.server.host,
    development: false,
    maxRequestBodySize: cfg.limits.max_upload_bytes > 0 ? cfg.limits.max_upload_bytes : Number.MAX_SAFE_INTEGER,
    idleTimeout: 60,
    tls: cfg.server.tls && cfg.server.tls_cert ? { cert: Bun.file(cfg.server.tls_cert), key: Bun.file(cfg.server.tls_key) } : undefined,
    fetch: (req) => app.handle(req),
    error(err: unknown) {
      console.error("[kfiles] server error", err);
      return new Response(JSON.stringify({ error: "internal", message: "Server error." }), { status: 500, headers: { "content-type": "application/json" } });
    },
  });

  const ftp = startFtp(app);
  const jobs = startJobs(app);

  const url = `${cfg.server.tls ? "https" : "http"}://${cfg.server.host === "0.0.0.0" ? "127.0.0.1" : cfg.server.host}:${server.port}`;
  console.log(`[kfiles] listening on ${url} (pid ${process.pid})`);
  if (ftp) console.log(`[kfiles] ftp on ${cfg.ftp.host}:${cfg.ftp.port}`);
  return { server, app, cfg, dirs, db, ftp, jobs, url };
}

if (import.meta.main) {
  await startServer();
}
