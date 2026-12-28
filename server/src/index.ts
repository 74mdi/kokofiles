// KFiles entry point: one process, one port, the web client served from the same server.
import { mkdirSync, readdirSync, rmSync, statSync } from "node:fs";
import { join } from "node:path";
import { loadConfig, type Config } from "./config.ts";
import { openDb } from "./db.ts";
import { createApp, makeDirs } from "./app.ts";
import { ensureOwner } from "./http/auth.ts";
import { registerRoutes } from "./routes.ts";
import { startFtp } from "./ftp/server.ts";
import { startJobs } from "./jobs.ts";
import { uid, now } from "./util.ts";

type StartOverrides = {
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
  try {
    for (const d of [dirs.root, dirs.files, dirs.tree, dirs.tmp, dirs.thumbs]) mkdirSync(d, { recursive: true });
  } catch (err) {
    const code = (err as { code?: string })?.code ?? "";
    if (code === "EACCES" || code === "EPERM" || code === "EROFS") {
      console.error(
        `[kfiles] cannot write to the data directory ${dirs.root} (${code}).\n` +
        `         The process runs as uid ${process.getuid?.() ?? "?"}; the directory must be writable by it.\n` +
        `         With a bind mount: sudo chown -R 1000:1000 ./data`,
      );
      process.exit(1);
    }
    throw err;
  }
  cleanStaleTemp(dirs.tmp);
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

  let stopping = false;
  const shutdown = async (signal: string): Promise<void> => {
    if (stopping) return;
    stopping = true;
    console.log(`[kfiles] ${signal}: shutting down`);
    jobs.stop();
    ftp?.stop();
    try { await server.stop(false); } catch (err) { console.error("[kfiles] stop failed", err); }
    try { db.close(); } catch (err) { console.error("[kfiles] could not close the database", err); }
    console.log("[kfiles] stopped");
    process.exit(0);
  };
  process.on("SIGTERM", () => void shutdown("SIGTERM"));
  process.on("SIGINT", () => void shutdown("SIGINT"));

  const url = `${cfg.server.tls ? "https" : "http"}://${cfg.server.host === "0.0.0.0" ? "127.0.0.1" : cfg.server.host}:${server.port}`;
  console.log(`[kfiles] listening on ${url} (pid ${process.pid})`);
  if (ftp) console.log(`[kfiles] ftp on ${cfg.ftp.host}:${cfg.ftp.port}`);
  // Thumbnails are made lazily with ffmpeg, and a server without it answers 503 for every
  // image, so every image row in the clients falls back to a type icon. That is a stated
  // fact about the install, not something the owner should discover by noticing holes in a
  // list, so it is said once here.
  if (cfg.storage.thumbnails) {
    // Bun.spawnSync throws when the executable does not exist rather than returning a
    // non-zero code, so a server without ffmpeg would have failed to start at all: this
    // check took the whole server down on the first run that tried it.
    let works = false;
    try {
      works = Bun.spawnSync([cfg.storage.ffmpeg, "-version"], { stdout: "ignore", stderr: "ignore" }).exitCode === 0;
    } catch {
      works = false;
    }
    if (!works) {
      console.log(`[kfiles] thumbnails off: ${cfg.storage.ffmpeg} not found, so images show a type icon instead of a preview`);
    }
  } else {
    console.log("[kfiles] thumbnails off: storage.thumbnails is false in the config");
  }
  return { server, app, cfg, dirs, db, ftp, jobs, url, shutdown };
}

/** Temp files from a killed upload or a crashed run are useless after a day; clear them on boot. */
function cleanStaleTemp(dir: string): void {
  const cutoff = Date.now() - 24 * 3600 * 1000;
  let removed = 0;
  for (const name of readdirSync(dir)) {
    const path = join(dir, name);
    try {
      const st = statSync(path);
      if (st.mtimeMs < cutoff) {
        rmSync(path, { recursive: true, force: true });
        removed++;
      }
    } catch (err) {
      console.warn(`[kfiles] could not clear ${path}`, err);
    }
  }
  if (removed) console.log(`[kfiles] cleared ${removed} stale temp item(s)`);
}

if (import.meta.main) {
  await startServer();
}
