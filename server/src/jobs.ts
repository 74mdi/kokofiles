// One background interval for everything scheduled: webhook retries, trash auto-clean, blob GC, scheduled backups.
import type { App } from "./types.ts";
import { deliverDue } from "./webhooks/dispatch.ts";
import { countOf, now, uid } from "./util.ts";
import { zipToFile, type ZipEntry } from "./zip.ts";
import { existsSync, mkdirSync, readdirSync, statSync, rmSync } from "node:fs";
import { join } from "node:path";
import { intactBlobPath, type FileRow, type FolderRow } from "./http/common.ts";
import { readSettings } from "./http/settings.ts";

export function startJobs(app: App) {
  const db = app.db;
  let stopped = false;
  let lastBackupCheck = 0;

  // A tick that takes longer than the interval must not start a second copy of itself: the
  // housekeeping below writes zips and deletes blobs, and two overlapping passes would do
  // both twice. One flag, because there is one timer.
  let running = false;
  // path -> the damaged length already reported, so a known-bad blob logs once, not forever.
  const damaged = new Map<string, number>();
  const timer = setInterval(() => { void tick(); }, 5000);
  void tick();

  async function tick() {
    if (stopped || running) return;
    running = true;
    try {
      try { await deliverDue(app, 10); } catch (err) { console.error("[kfiles] webhook retry failed", err); }
      try { await everyFewMinutes(); } catch (err) { console.error("[kfiles] job failed", err); }
    } finally {
      running = false;
    }
  }

  async function everyFewMinutes() {
    const t = now();
    const last = db.query<{ last_run: number }, [string]>("SELECT last_run FROM jobs WHERE key = 'housekeeping'").get("housekeeping")?.last_run ?? 0;
    if (t - last < 300) return;
    // The marker is written after the work, not before it. Written first, a throw anywhere
    // below claimed the pass had happened and bought five minutes of not retrying.

    // trash auto-clean
    cleanTrash(app, t);

    const removed = collectUnreferencedBlobs(app);
    if (removed) console.log(`[kfiles] blob GC removed ${countOf(removed, "unreferenced blob")}`);

    // Nothing else in the server would notice a blob that lost bytes: every read path checks
    // the length now, but only when someone reads that file. One stat per blob, and a line
    // the first time a path is seen at a given length, so a known-damaged file does not fill
    // the log every five minutes.
    const expected = new Map(db.query<{ sha256: string; size: number }, []>("SELECT sha256, size FROM files").all().map((r) => [r.sha256, r.size]));
    for (const path of walk(app.dirs.files)) {
      const sha = path.slice(path.lastIndexOf("/") + 1);
      if (sha.length !== 64) continue;
      const want = expected.get(sha);
      if (want === undefined) continue;
      const got = statSync(path).size;
      if (got === want) { damaged.delete(path); continue; }
      if (damaged.get(path) === got) continue;
      damaged.set(path, got);
      console.error(`[kfiles] damaged blob ${path}: ${got} bytes stored, the file record expects ${want}`);
    }

    await scheduledBackup(t);
    db.query("INSERT INTO jobs(key, last_run) VALUES('housekeeping', ?) ON CONFLICT(key) DO UPDATE SET last_run = excluded.last_run").run(t);
  }

  async function scheduledBackup(t: number) {
    if (!app.cfg.backup.enabled || !app.cfg.backup.destination) return;
    if (t - lastBackupCheck < 3600) return;
    lastBackupCheck = t;
    const every = app.cfg.backup.schedule === "weekly" ? 7 * 86400 : 86400;
    const last = db.query<{ last_run: number }, [string]>("SELECT last_run FROM jobs WHERE key = 'backup'").get("backup")?.last_run ?? 0;
    if (t - last < every) return;
    const rows = db.query<FileRow & { folder_path: string }, []>(
      `SELECT f.*, d.path AS folder_path FROM files f JOIN folders d ON d.id = f.folder_id WHERE f.deleted_at IS NULL ORDER BY d.path, f.name`,
    ).all();
    const wanted = app.cfg.backup.folders.length ? app.cfg.backup.folders : ["/"];
    const picked = rows.filter((r) => wanted.some((w) => r.folder_path === w || r.folder_path.startsWith(w === "/" ? "/" : `${w}/`)));
    const dest = app.cfg.backup.destination.replace(/\/$/, "");
    mkdirSync(dest, { recursive: true });
    const stamp = new Date().toISOString().replace(/[:.]/g, "-").slice(0, 19);
    const out = join(dest, `kfiles-backup-${stamp}.zip`);
    // A backup that carries a damaged file without saying so is worse than one that refuses
    // and names it: this is the copy someone reaches for when the original is gone.
    for (const r of picked) intactBlobPath(app, r);
    const entries: ZipEntry[] = picked.map((r) => ({
      name: (r.folder_path === "/" ? "" : r.folder_path.slice(1) + "/") + r.name,
      size: r.size, mtime: r.created_at, compress: false,
      read: () => Bun.file(app.blobs.blobPath(r.sha256)).stream() as AsyncIterable<Uint8Array>,
    }));
    const result = await zipToFile(out, entries);
    db.query("INSERT INTO jobs(key, last_run, detail) VALUES('backup', ?, ?) ON CONFLICT(key) DO UPDATE SET last_run = excluded.last_run, detail = excluded.detail")
      .run(t, JSON.stringify({ path: out, bytes: result.bytes, files: picked.length }));
    app.emit("backup.completed", { ownerId: rows[0]?.user_id ?? "", path: out, bytes: result.bytes, files: picked.length });
    console.log(`[kfiles] scheduled backup written to ${out} (${picked.length} files)`);
  }

  return {
    stop() { stopped = true; clearInterval(timer); },
  };
}

/** Delete the trashed files that are older than the retention the settings name.
 *
 *  The number comes from `readSettings`, which is the same value `/api/trash` reports as
 *  `retention_days` and the same one both Settings pages show, so the sentence a person
 *  reads and the sweep that deletes are never two different numbers. The setting falls
 *  back to the server's `storage.trash_retention_days` config, and a setting that has been
 *  set wins over it. Exported so the rule can be driven without waiting for the timer.
 */
export function cleanTrash(app: App, at: number = now()): number {
  const days = readSettings(app).auto_clean_days;
  if (days <= 0) return 0;
  const cutoff = at - days * 86400;
  const old = app.db.query<FileRow, [number]>("SELECT * FROM files WHERE deleted_at IS NOT NULL AND deleted_at < ?").all(cutoff);
  for (const f of old) app.db.query("DELETE FROM files WHERE id = ?").run(f.id);
  const folders = purgeEmptyTrashedFolders(app, cutoff);
  if (old.length || folders) {
    const parts = [countOf(old.length, "file"), countOf(folders, "folder")].filter((p) => !p.startsWith("0 "));
    console.log(`[kfiles] trash auto-clean removed ${parts.join(" and ")}`);
  }
  return old.length;
}

/** Delete the trashed folder rows that are as old as the retention and have nothing live
 *  left under them.
 *
 *  The sentence on the Trash page counts folders as well as files ("4 files and 1 folder in
 *  the trash, cleared 7 days after deletion"), so a folder that outlives the retention makes
 *  that sentence false. Three conditions, and each of them has been the difference between
 *  deleting a row and deleting something a person can still see:
 *
 *  - the folder's own `deleted_at` is older than the cutoff, so it went to the trash then;
 *  - nothing under it has a live row of either kind - not just no live files, no live rows
 *    at all, which covers a file that was restored out of a trashed folder;
 *  - no folder row under it is still there, deleted or not, so a folder is only removed once
 *    everything beneath it has gone. Candidates are walked deepest first for that reason.
 *
 *  Deleting the row does not touch the stored bytes: the blob GC frees those once no file
 *  row points at them.
 */
function purgeEmptyTrashedFolders(app: App, cutoff: number): number {
  let removed = 0;
  for (const folder of purgeableFolders(app, cutoff)) {
    app.db.query("DELETE FROM folders WHERE id = ?").run(folder.id);
    removed++;
  }
  return removed;
}

/** The trashed folders that are past the retention and may go: nothing live under them and
 *  no folder row under them at all. Deepest path first, so a child is decided before its
 *  parent. Shared with /api/trash, which reports the ones that are past the retention and
 *  are NOT in this list - those are held, and the page has to say so. */
export function purgeableFolders(app: App, cutoff: number): FolderRow[] {
  const candidates = app.db
    .query<FolderRow, [number]>("SELECT * FROM folders WHERE deleted_at IS NOT NULL AND deleted_at < ?")
    .all(cutoff)
    .sort((a, b) => b.path.length - a.path.length);
  const going = new Set<string>();
  const out: FolderRow[] = [];
  for (const folder of candidates) {
    const live = app.db
      .query<{ files: number; folders: number }, [string, string, string, string, string, string, string]>(
        `SELECT
           (SELECT count(*) FROM files WHERE user_id = ? AND deleted_at IS NULL AND folder_id IN (SELECT id FROM folders WHERE user_id = ? AND (id = ? OR path LIKE ?))) AS files,
           (SELECT count(*) FROM folders WHERE user_id = ? AND deleted_at IS NULL AND (id = ? OR path LIKE ?)) AS folders`,
      )
      .get(folder.user_id, folder.user_id, folder.id, `${folder.path}/%`, folder.user_id, folder.id, `${folder.path}/%`);
    if (!live || live.files > 0 || live.folders > 0) continue;
    // A child that is going in this same pass does not hold its parent back; a child that is
    // staying - too young, or held itself - does.
    const children = app.db.query<{ id: string }, [string]>("SELECT id FROM folders WHERE parent_id = ?").all(folder.id);
    if (children.some((c) => !going.has(c.id))) continue;
    going.add(folder.id);
    out.push(folder);
  }
  return out;
}

/** The trashed folders that are past the retention and are still here because something in
 *  them is live. The Trash page names these, and only these, so the sentence it shows is
 *  true of the trash in front of the person reading it. */
export function heldFolders(app: App, cutoff: number): { id: string; name: string; path: string; files: number; folders: number }[] {
  const going = new Set(purgeableFolders(app, cutoff).map((f) => f.id));
  return app.db
    .query<FolderRow, [number]>("SELECT * FROM folders WHERE deleted_at IS NOT NULL AND deleted_at < ?")
    .all(cutoff)
    .filter((f) => !going.has(f.id))
    .map((f) => {
      const live = app.db
        .query<{ files: number; folders: number }, [string, string, string, string, string, string, string]>(
          `SELECT
             (SELECT count(*) FROM files WHERE user_id = ? AND deleted_at IS NULL AND folder_id IN (SELECT id FROM folders WHERE user_id = ? AND (id = ? OR path LIKE ?))) AS files,
             (SELECT count(*) FROM folders WHERE user_id = ? AND deleted_at IS NULL AND (id = ? OR path LIKE ?)) AS folders`,
        )
        .get(f.user_id, f.user_id, f.id, `${f.path}/%`, f.user_id, f.id, `${f.path}/%`);
      // `path` is what the trash row prints, so the sentence can name the folder with the
      // same string the person is looking at; `name` alone read as a different folder.
      return { id: f.id, name: f.name, path: f.path, files: live?.files ?? 0, folders: live?.folders ?? 0 };
    });
}

/** Delete stored blobs no file row points at, leaving anything newer than the grace window
 *  alone.
 *
 *  An upload commits its blob and only then inserts the row that points at it, so a blob can
 *  be unreferenced for a few milliseconds while it is perfectly alive. A pass that landed in
 *  that window would delete the bytes of a file that had just been written. A real orphan is
 *  minutes old, not milliseconds. Exported so the rule can be tested without the race.
 */
export function collectUnreferencedBlobs(app: App, opts: { graceMs?: number; nowMs?: number } = {}): number {
  const grace = opts.graceMs ?? 10 * 60 * 1000;
  const cutoff = (opts.nowMs ?? Date.now()) - grace;
  const referenced = new Set(app.db.query<{ sha256: string }, []>("SELECT DISTINCT sha256 FROM files").all().map((r) => r.sha256));
  let removed = 0;
  for (const path of walk(app.dirs.files)) {
    const sha = path.slice(path.lastIndexOf("/") + 1);
    if (sha.length !== 64 || referenced.has(sha)) continue;
    if (statSync(path).mtimeMs > cutoff) continue;
    rmSync(path, { force: true });
    removed++;
  }
  return removed;
}

function* walk(dir: string): Generator<string> {
  if (!existsSync(dir)) return;
  for (const entry of readdirSync(dir, { withFileTypes: true })) {
    const full = join(dir, entry.name);
    if (entry.isDirectory()) yield* walk(full);
    else yield full;
  }
}
