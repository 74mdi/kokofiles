// Settings, storage stats, export-all, backup-all, danger zone, design tokens.
import type { App, Ctx } from "../types.ts";
import { getJsonSetting, setJsonSetting } from "../db.ts";
import { HttpError, requireUser } from "./auth.ts";
import { countOf, errorResponse, jsonResponse, now, parseJsonColumn, toCsv, uid } from "../util.ts";
import { zipStream, type ZipEntry } from "../zip.ts";
import { DESIGNS } from "../design.ts";
import { storageSummary } from "./authroutes.ts";
import { intactBlobPath, readJsonBody, type FileRow } from "./common.ts";
import { existsSync, statSync } from "node:fs";

export type Settings = {
  design: string;
  theme: "light" | "dark" | "system";
  scale: "zinc" | "stone" | "neutral" | "slate";
  accent: string;
  density: "comfortable" | "compact";
  reduced_motion: "auto" | "reduce";
  auto_clean_days: number;
};

const DEFAULT_SETTINGS: Settings = {
  design: "ink",
  theme: "system",
  scale: "zinc",
  accent: "",
  density: "comfortable",
  reduced_motion: "auto",
  auto_clean_days: 30,
};

export function readSettings(app: App): Settings {
  // The retention default comes from the server's own config, not from the constant
  // above: a server started with storage.trash_retention_days = 7 cleaned the trash
  // after seven days while this endpoint and the trash page both said thirty, because
  // the setting was stored, documented, and read by nothing. A stored auto_clean_days
  // still wins over the config, which is the order docs/API.md states.
  return {
    ...DEFAULT_SETTINGS,
    auto_clean_days: app.cfg.storage.trash_retention_days,
    ...getJsonSetting<Partial<Settings>>(app.db, "settings", {}),
  };
}

export function registerSettingsRoutes(app: App): void {
  const db = app.db;

  app.router.get("/api/settings", (ctx) => {
    requireUser(ctx.user);
    return jsonResponse({ settings: readSettings(app), storage: storageSummary(app) });
  });

  app.router.patch("/api/settings", (ctx) => {
    requireUser(ctx.user);
    return (async () => {
      const body = await readJsonBody<Settings>(ctx.req);
      const current = readSettings(app);
      const next: Settings = { ...current };
      // Any design the server knows, not two names written out here: a design
      // that arrives as tokens alone has to be selectable without touching this.
      if (typeof body.design === "string" && body.design in DESIGNS) next.design = body.design;
      if (body.theme === "light" || body.theme === "dark" || body.theme === "system") next.theme = body.theme;
      if (["zinc", "stone", "neutral", "slate"].includes(body.scale as string)) next.scale = body.scale as Settings["scale"];
      if (typeof body.accent === "string") next.accent = /^#[0-9a-fA-F]{6}$/.test(body.accent) ? body.accent : "";
      if (body.density === "comfortable" || body.density === "compact") next.density = body.density;
      if (body.reduced_motion === "auto" || body.reduced_motion === "reduce") next.reduced_motion = body.reduced_motion;
      if (typeof body.auto_clean_days === "number") next.auto_clean_days = Math.max(1, Math.min(365, body.auto_clean_days));
      setJsonSetting(app.db, "settings", next);
      return jsonResponse({ settings: next });
    })();
  });

  // Public on purpose: the sign-in screen asks for the token sets before anyone is signed
  // in, so it can paint in the server's design. It carries no user data, and answering 401
  // here made every visit to the login page log a failed request in the console.
  app.router.get("/api/design.json", () => jsonResponse({ version: 1, designs: DESIGNS }), { public: true });

  app.router.get("/api/settings/stats", (ctx) => {
    requireUser(ctx.user);
    return jsonResponse(stats(app));
  });

  // Export All is the metadata index: every record as JSON and CSV, plus shares,
  // webhook tokens, endpoints and devices. It holds no file bytes. Backup All, below,
  // is the zip of the bytes themselves, so a check that expects file contents in this
  // response is a wrong check, not a bug in this handler.
  app.router.get("/api/settings/export-all", (ctx) => {
    const user = requireUser(ctx.user);
    const rows = (sql: string, params: any[] = []) => db.query(sql).all(...params) as Record<string, unknown>[];
    const files = rows("SELECT * FROM files WHERE user_id = ?", [user.id]);
    const folders = rows("SELECT * FROM folders WHERE user_id = ?", [user.id]);
    const shares = rows("SELECT id, file_id, slug, expires_at, downloads, created_at, revoked_at FROM shares WHERE user_id = ?", [user.id]);
    const tokens = rows("SELECT id, name, prefix, folder_id, max_bytes, expires_at, enabled, created_at, last_used_at FROM webhook_tokens WHERE user_id = ?", [user.id]);
    const endpoints = rows("SELECT id, name, url, events, enabled, created_at FROM webhook_endpoints WHERE user_id = ?", [user.id]);
    const devices = rows("SELECT id, name, platform, created_at, last_seen_at, revoked_at FROM devices WHERE user_id = ?", [user.id]);
    const index = {
      exported_at: new Date().toISOString(),
      version: 1,
      counts: { files: files.length, folders: folders.length, shares: shares.length, webhook_tokens: tokens.length, webhook_endpoints: endpoints.length, devices: devices.length },
      files, folders, shares, webhook_tokens: tokens, webhook_endpoints: endpoints, devices,
    };
    const csv = (name: string, data: Record<string, unknown>[], columns: string[]) => {
      const text = toCsv(data, columns);
      return { name, size: new TextEncoder().encode(text).length, text };
    };
    const parts: { name: string; text: string }[] = [
      { name: "index.json", text: JSON.stringify(index, null, 2) },
      csv("files.csv", files, files.length ? Object.keys(files[0]) : ["id", "name", "size", "sha256"]),
      csv("folders.csv", folders, folders.length ? Object.keys(folders[0]) : ["id", "name", "path"]),
      csv("shares.csv", shares, ["id", "file_id", "slug", "expires_at", "downloads", "created_at", "revoked_at"]),
      csv("webhook_tokens.csv", tokens, ["id", "name", "prefix", "folder_id", "max_bytes", "expires_at", "enabled", "created_at", "last_used_at"]),
      csv("webhook_endpoints.csv", endpoints, ["id", "name", "url", "events", "enabled", "created_at"]),
      csv("devices.csv", devices, ["id", "name", "platform", "created_at", "last_seen_at", "revoked_at"]),
    ];
    const entries: ZipEntry[] = parts.map((p) => ({
      name: p.name, size: new TextEncoder().encode(p.text).length, compress: true, mtime: now(),
      read: async function* () { yield new TextEncoder().encode(p.text); },
    }));
    return new Response(zipStream(entries), {
      headers: {
        "content-type": "application/zip",
        "content-disposition": `attachment; filename="kfiles-index-${new Date().toISOString().slice(0, 10)}.zip"`,
        "cache-control": "no-store",
      },
    });
  });

  app.router.get("/api/backup/all/estimate", (ctx) => {
    requireUser(ctx.user);
    const row = db.query<{ bytes: number; files: number }, [string]>(
      "SELECT COALESCE(SUM(size),0) AS bytes, COUNT(*) AS files FROM files WHERE user_id = ? AND deleted_at IS NULL",
    ).get(requireUser(ctx.user).id)!;
    return jsonResponse({ bytes: row.bytes, files: row.files });
  });

  // The other half of the pair above: this one is the bytes, streamed, with the
  // estimate endpoint in front of it so a client can show a size before it starts.
  app.router.get("/api/backup/all", (ctx) => {
    const user = requireUser(ctx.user);
    const rows = db.query<FileRow & { folder_path: string }, [string]>(
      `SELECT f.*, d.path AS folder_path FROM files f JOIN folders d ON d.id = f.folder_id
       WHERE f.user_id = ? AND f.deleted_at IS NULL ORDER BY d.path, f.name`,
    ).all(user.id);
    // Nothing is left out silently: a damaged blob fails the export and names the file, while
    // a blob that is gone leaves its row out of the archive and says so in the log.
    for (const r of rows) if (statSync(app.blobs.blobPath(r.sha256), { throwIfNoEntry: false })) intactBlobPath(app, r);
    const present = rows.filter((r) => existsSync(app.blobs.blobPath(r.sha256)));
    const missing = rows.length - present.length;
    if (missing > 0) console.warn(`[kfiles] backup-all left out ${countOf(missing, "file")} whose stored bytes are missing`);
    const entries: ZipEntry[] = present.map((r) => ({
      name: (r.folder_path === "/" ? "" : r.folder_path.slice(1) + "/") + r.name,
      size: r.size, mtime: r.created_at, compress: false,
      read: () => Bun.file(app.blobs.blobPath(r.sha256)).stream() as AsyncIterable<Uint8Array>,
    }));
    return new Response(zipStream(entries), {
      headers: {
        "content-type": "application/zip",
        "content-disposition": `attachment; filename="kfiles-backup-${new Date().toISOString().slice(0, 10)}.zip"`,
        "cache-control": "no-store",
        "x-kfiles-files": String(present.length),
        "x-kfiles-missing": String(missing),
      },
    });
  });

  app.router.post("/api/settings/wipe", (ctx) => {
    const user = requireUser(ctx.user);
    return (async () => {
      const body = await readJsonBody<{ files?: boolean; confirm?: string }>(ctx.req);
      if (body.confirm !== "wipe") throw new HttpError(400, "bad_request", 'Send { confirm: "wipe" } to proceed.');
      db.query("DELETE FROM files WHERE user_id = ?").run(user.id);
      db.query("DELETE FROM folders WHERE user_id = ? AND path != '/'").run(user.id);
      db.query("DELETE FROM shares WHERE user_id = ?").run(user.id);
      if (body.files) {
        const { rmSync } = await import("node:fs");
        rmSync(app.dirs.files, { recursive: true, force: true });
        rmSync(app.dirs.tree, { recursive: true, force: true });
      }
      return jsonResponse({ ok: true });
    })();
  });

  app.router.get("/api/activity", (ctx) => {
    const user = requireUser(ctx.user);
    const limit = Math.min(Number(ctx.url.searchParams.get("limit") ?? 50) || 50, 200);
    const rows = db.query<{ id: string; type: string; data: string; created_at: number }, [string, number]>(
      "SELECT id, type, data, created_at FROM events WHERE user_id = ? ORDER BY created_at DESC LIMIT ?",
    ).all(user.id, limit);
    return jsonResponse({
      events: rows.map((r) => ({
        id: r.id, type: r.type, at: r.created_at,
        data: parseJsonColumn<{ data?: Record<string, unknown> }>(r.data, {}, `events.data (${r.id})`).data ?? {},
      })),
    });
  });
}

function stats(app: App) {
  const db = app.db;
  const byFolder = db.query<{ path: string; bytes: number; files: number }, []>(
    `SELECT d.path AS path, COALESCE(SUM(f.size),0) AS bytes, COUNT(f.id) AS files
     FROM folders d LEFT JOIN files f ON f.folder_id = d.id AND f.deleted_at IS NULL
     WHERE d.deleted_at IS NULL GROUP BY d.id ORDER BY bytes DESC LIMIT 20`,
  ).all();
  const byType = db.query<{ mime: string; bytes: number; files: number }, []>(
    `SELECT CASE
        WHEN mime LIKE 'image/%' THEN 'image'
        WHEN mime LIKE 'video/%' THEN 'video'
        WHEN mime LIKE 'audio/%' THEN 'audio'
        WHEN mime LIKE 'text/%' OR mime = 'application/json' THEN 'text'
        WHEN mime = 'application/pdf' THEN 'pdf'
        ELSE 'other' END AS mime,
      COALESCE(SUM(size),0) AS bytes, COUNT(*) AS files
     FROM files WHERE deleted_at IS NULL GROUP BY 1 ORDER BY bytes DESC`,
  ).all();
  return { storage: storageSummary(app), by_folder: byFolder, by_type: byType, settings: readSettings(app) };
}

