// Files and folders: listing, search, download with Range, rename/move, trash, batch, zip, thumbs.
import type { App, Ctx } from "../types.ts";
import { HttpError, requireUser } from "./auth.ts";
import { breadcrumbs, createFolder, ensureFolder, fileJson, folderByPath, folderJson, getFile, uniqueName, type FileRow, type FolderRow } from "./common.ts";
import { errorResponse, jsonResponse, mimeFor, normalisePath, now, safeName } from "../util.ts";
import { rmSync, existsSync } from "node:fs";
import { thumbFor } from "../thumbs.ts";
import { zipStream, type ZipEntry } from "../zip.ts";
import { isTextMime } from "../util.ts";

export function registerFileRoutes(app: App): void {
  const db = app.db;

  app.router.get("/api/files", (ctx) => listFiles(ctx));
  app.router.get("/api/files/:id", (ctx) => download(ctx));
  app.router.patch("/api/files/:id", (ctx) => patchFile(ctx));
  app.router.delete("/api/files/:id", (ctx) => trashFile(ctx));
  app.router.post("/api/files/batch", (ctx) => batch(ctx));
  app.router.get("/api/files/:id/thumb", (ctx) => thumb(ctx));
  app.router.post("/api/folders", (ctx) => makeFolder(ctx));
  app.router.patch("/api/folders/:id", (ctx) => patchFolder(ctx));
  app.router.delete("/api/folders/:id", (ctx) => trashFolder(ctx));
  app.router.get("/api/folders/:id/zip", (ctx) => zipFolder(ctx));
  app.router.get("/api/trash", (ctx) => trashList(ctx));
  app.router.post("/api/trash/:id/restore", (ctx) => restore(ctx));
  app.router.delete("/api/trash/:id", (ctx) => purge(ctx));
  app.router.post("/api/trash/empty", (ctx) => emptyTrash(ctx));

  function listFiles(ctx: Ctx): Response | Promise<Response> {
    const user = requireUser(ctx.user);
    const path = normalisePath(ctx.url.searchParams.get("path") ?? "/");
    const q = (ctx.url.searchParams.get("q") ?? "").trim();
    const sort = ctx.url.searchParams.get("sort") ?? "name";
    const dir = (ctx.url.searchParams.get("dir") ?? "asc").toLowerCase() === "desc" ? "DESC" : "ASC";
    const limit = Math.min(Number(ctx.url.searchParams.get("limit") ?? 500) || 500, 2000);
    const offset = Math.max(Number(ctx.url.searchParams.get("offset") ?? 0) || 0, 0);
    const folder = folderByPath(app, user.id, path);
    if (!folder) throw new HttpError(404, "not_found", "No such folder.");

    const sortCol = sort === "size" ? "size" : sort === "date" ? "created_at" : sort === "type" ? "mime" : "name";
    let folders: FolderRow[] = [];
    let files: FileRow[] = [];
    if (q) {
      const like = `%${q.replace(/[%_\\]/g, (m) => "\\" + m)}%`;
      const scope = path === "/" ? "/%" : `${path}/%`;
      files = db.query<FileRow, [string, string, string, string, number, number]>(
        `SELECT f.* FROM files f JOIN folders d ON d.id = f.folder_id
         WHERE f.user_id = ? AND f.deleted_at IS NULL AND f.name LIKE ? ESCAPE '\\' AND (d.path = ? OR d.path LIKE ?)
         ORDER BY f.${sortCol} ${dir} LIMIT ? OFFSET ?`,
      ).all(user.id, like, path, scope, limit, offset);
      folders = db.query<FolderRow, [string, string, string, string, number, number]>(
        `SELECT * FROM folders WHERE user_id = ? AND deleted_at IS NULL AND name LIKE ? ESCAPE '\\' AND (path = ? OR path LIKE ?)
         ORDER BY name ${dir} LIMIT ? OFFSET ?`,
      ).all(user.id, like, path, scope, limit, offset);
    } else {
      folders = db.query<FolderRow, [string, string]>(
        `SELECT * FROM folders WHERE user_id = ? AND parent_id = ? AND deleted_at IS NULL ORDER BY name ${dir}`,
      ).all(user.id, folder.id);
      files = db.query<FileRow, [string, string, number, number]>(
        `SELECT * FROM files WHERE user_id = ? AND folder_id = ? AND deleted_at IS NULL ORDER BY ${sortCol} ${dir} LIMIT ? OFFSET ?`,
      ).all(user.id, folder.id, limit, offset);
    }
    // How many there are, not how many this page carries. total used to be the page
    // length, so a client could not tell a folder of 500 from a folder of 5,000 and
    // the app showed the first page as if it were the whole folder.
    const countRow = (sql: string, args: unknown[]): number =>
      Number((db.query(sql).get(...(args as never[])) as { n?: number } | null)?.n ?? 0);
    let totalFiles: number;
    let totalFolders: number;
    if (q) {
      const like = `%${q.replace(/[%_\\]/g, (m) => "\\" + m)}%`;
      const scope = path === "/" ? "/%" : `${path}/%`;
      totalFiles = countRow(
        "SELECT count(*) AS n FROM files f JOIN folders d ON d.id = f.folder_id WHERE f.user_id = ? AND f.deleted_at IS NULL AND f.name LIKE ? ESCAPE '\\' AND (d.path = ? OR d.path LIKE ?)",
        [user.id, like, path, scope],
      );
      totalFolders = countRow(
        "SELECT count(*) AS n FROM folders WHERE user_id = ? AND deleted_at IS NULL AND name LIKE ? ESCAPE '\\' AND (path = ? OR path LIKE ?)",
        [user.id, like, path, scope],
      );
    } else {
      totalFiles = countRow(
        "SELECT count(*) AS n FROM files WHERE user_id = ? AND folder_id = ? AND deleted_at IS NULL",
        [user.id, folder.id],
      );
      totalFolders = countRow(
        "SELECT count(*) AS n FROM folders WHERE user_id = ? AND parent_id = ? AND deleted_at IS NULL",
        [user.id, folder.id],
      );
    }
    return jsonResponse({
      path: folder.path,
      folder: folderJson(folder),
      breadcrumbs: breadcrumbs(folder.path),
      folders: folders.map(folderJson),
      files: files.map((f) => fileJson(f, folder.path)),
      total: files.length,
      total_files: totalFiles,
      total_folders: totalFolders,
      sort, dir: dir.toLowerCase(),
    });
  }

  function download(ctx: Ctx): Response | Promise<Response> {
    const user = requireUser(ctx.user);
    const file = getFile(app, user.id, ctx.params.id);
    const blob = app.blobs.blobPath(file.sha256);
    if (!existsSync(blob)) throw new HttpError(410, "gone", "The stored bytes for this file are missing.");
    const etag = `"${file.sha256}"`;
    const inline = ctx.url.searchParams.get("inline") === "1";
    const disposition = `${inline ? "inline" : "attachment"}; filename*=UTF-8''${encodeURIComponent(file.name)}`;
    const baseHeaders: Record<string, string> = {
      "content-type": file.mime,
      "etag": etag,
      "accept-ranges": "bytes",
      "cache-control": "private, max-age=0, must-revalidate",
      "content-disposition": disposition,
      "last-modified": new Date(file.updated_at * 1000).toUTCString(),
    };
    if (ctx.req.headers.get("if-none-match") === etag) return new Response(null, { status: 304, headers: baseHeaders });

    const range = ctx.req.headers.get("range");
    if (range) {
      const m = /^bytes=(\d*)-(\d*)$/.exec(range.trim());
      if (m) {
        let start = m[1] === "" ? NaN : Number(m[1]);
        let end = m[2] === "" ? NaN : Number(m[2]);
        if (Number.isNaN(start) && Number.isNaN(end)) return errorResponse(416, "bad_range", "Unreadable Range header.");
        if (Number.isNaN(start)) { start = Math.max(0, file.size - end); end = file.size - 1; }
        else if (Number.isNaN(end)) end = file.size - 1;
        if (start > end || start >= file.size) return new Response(null, { status: 416, headers: { "content-range": `bytes */${file.size}` } });
        end = Math.min(end, file.size - 1);
        const body = Bun.file(blob).slice(start, end + 1);
        return new Response(body, {
          status: 206,
          headers: { ...baseHeaders, "content-range": `bytes ${start}-${end}/${file.size}`, "content-length": String(end - start + 1) },
        });
      }
    }
    const res = new Response(Bun.file(blob), { headers: { ...baseHeaders, "content-length": String(file.size) } });
    if (ctx.authKind === "session") {
      // a download is a real event; do not block the response on it
      app.emit("file.downloaded", { ownerId: user.id, fileId: file.id, name: file.name, size: file.size, ip: ctx.req.headers.get("x-forwarded-for") ?? "" });
    }
    return res;
  }

  function patchFile(ctx: Ctx): Response | Promise<Response> {
    const user = requireUser(ctx.user);
    const file = getFile(app, user.id, ctx.params.id);
    return (async () => {
      const body = (await ctx.req.json().catch(() => ({}))) as { name?: string; path?: string; tags?: string[] };
      const oldFolder = db.query<FolderRow, [string]>("SELECT * FROM folders WHERE id = ?").get(file.folder_id)!;
      let folder = oldFolder;
      if (body.path !== undefined) {
        const dest = folderByPath(app, user.id, normalisePath(body.path));
        if (!dest) throw new HttpError(404, "not_found", "No such destination folder.");
        folder = dest;
      }
      const name = body.name !== undefined ? safeName(body.name) : file.name;
      if (folder.id !== oldFolder.id || name !== file.name) {
        const clash = db.query<{ id: string }, [string, string, string, string]>(
          "SELECT id FROM files WHERE user_id = ? AND folder_id = ? AND name = ? AND deleted_at IS NULL AND id != ?",
        ).get(user.id, folder.id, name, file.id);
        if (clash) throw new HttpError(409, "exists", `A file called ${name} already exists there.`);
        await app.blobs.unlink(user.id, oldFolder.path, file.name);
        await app.blobs.link(user.id, folder.path, name, file.sha256);
      }
      const tags = body.tags ? body.tags.join(",") : file.tags;
      db.query("UPDATE files SET name = ?, folder_id = ?, tags = ?, updated_at = ? WHERE id = ?").run(name, folder.id, tags, now(), file.id);
      const updated = db.query<FileRow, [string]>("SELECT * FROM files WHERE id = ?").get(file.id)!;
      return jsonResponse({ file: fileJson(updated, folder.path) });
    })();
  }

  function trashFile(ctx: Ctx): Response | Promise<Response> {
    const user = requireUser(ctx.user);
    const file = getFile(app, user.id, ctx.params.id);
    db.query("UPDATE files SET deleted_at = ? WHERE id = ?").run(now(), file.id);
    app.emit("file.deleted", { ownerId: user.id, fileId: file.id, name: file.name, size: file.size });
    return jsonResponse({ ok: true, trashed: file.id });
  }

  function batch(ctx: Ctx): Response | Promise<Response> {
    const user = requireUser(ctx.user);
    return (async () => {
      const body = (await ctx.req.json().catch(() => null)) as { ids?: string[]; op?: string; path?: string } | null;
      if (!body?.ids?.length || !body.op) throw new HttpError(400, "bad_request", "Send { ids, op }.");
      const target = body.path !== undefined ? folderByPath(app, user.id, normalisePath(body.path)) : null;
      if ((body.op === "copy" || body.op === "move") && !target) throw new HttpError(400, "bad_request", "Copy and move need a destination path.");
      let done = 0;
      for (const id of body.ids) {
        const file = db.query<FileRow, [string, string]>("SELECT * FROM files WHERE id = ? AND user_id = ? AND deleted_at IS NULL").get(id, user.id);
        if (!file) continue;
        const from = db.query<FolderRow, [string]>("SELECT * FROM folders WHERE id = ?").get(file.folder_id)!;
        if (body.op === "delete") {
          db.query("UPDATE files SET deleted_at = ? WHERE id = ?").run(now(), file.id);
          done++;
        } else if (body.op === "move") {
          const name = uniqueName(app, user.id, target!.id, file.name);
          await app.blobs.unlink(user.id, from.path, file.name);
          await app.blobs.link(user.id, target!.path, name, file.sha256);
          db.query("UPDATE files SET folder_id = ?, name = ?, updated_at = ? WHERE id = ?").run(target!.id, name, now(), file.id);
          done++;
        } else if (body.op === "copy") {
          const name = uniqueName(app, user.id, target!.id, file.name);
          const id2 = crypto.randomUUID();
          const t = now();
          db.query("INSERT INTO files(id, user_id, folder_id, name, size, mime, sha256, tags, thumb, created_at, updated_at) VALUES(?,?,?,?,?,?,?,?,?,?,?)")
            .run(id2, user.id, target!.id, name, file.size, file.mime, file.sha256, file.tags, file.thumb, t, t);
          await app.blobs.link(user.id, target!.path, name, file.sha256);
          done++;
        }
      }
      return jsonResponse({ ok: true, op: body.op, count: done });
    })();
  }

  function thumb(ctx: Ctx): Response | Promise<Response> {
    const user = requireUser(ctx.user);
    const file = getFile(app, user.id, ctx.params.id);
    return (async () => {
      const path = await thumbFor(app, file);
      if (!path) return errorResponse(415, "no_thumb", "No thumbnail for this file.");
      return new Response(Bun.file(path), { headers: { "content-type": "image/jpeg", "cache-control": "private, max-age=86400" } });
    })();
  }

  function makeFolder(ctx: Ctx): Response | Promise<Response> {
    const user = requireUser(ctx.user);
    return (async () => {
      const body = (await ctx.req.json().catch(() => null)) as { path?: string; name?: string } | null;
      if (!body?.name) throw new HttpError(400, "bad_request", "Send { path, name }.");
      const folder = createFolder(app, user.id, body.path ?? "/", body.name);
      return jsonResponse({ folder: folderJson(folder) }, { status: 201 });
    })();
  }

  function patchFolder(ctx: Ctx): Response | Promise<Response> {
    const user = requireUser(ctx.user);
    return (async () => {
      const folder = db.query<FolderRow, [string, string]>("SELECT * FROM folders WHERE id = ? AND user_id = ? AND deleted_at IS NULL").get(ctx.params.id, user.id);
      if (!folder) throw new HttpError(404, "not_found", "No such folder.");
      if (folder.path === "/") throw new HttpError(400, "bad_request", "The root folder cannot be renamed.");
      const body = (await ctx.req.json().catch(() => ({}))) as { name?: string; path?: string };
      const newName = body.name !== undefined ? safeName(body.name) : folder.name;
      const parentPath = body.path !== undefined ? normalisePath(body.path) : folder.path.slice(0, folder.path.lastIndexOf("/")) || "/";
      const parent = ensureFolder(app, user.id, parentPath);
      const newPath = `${parent.path === "/" ? "" : parent.path}/${newName}`;
      if (newPath !== folder.path && folderByPath(app, user.id, newPath)) throw new HttpError(409, "exists", `A folder called ${newName} already exists there.`);
      db.query("UPDATE folders SET name = ?, path = ?, parent_id = ?, updated_at = ? WHERE id = ?").run(newName, newPath, parent.id, now(), folder.id);
      // keep descendant paths in step
      const descendants = db.query<FolderRow, [string, string, string]>("SELECT * FROM folders WHERE user_id = ? AND path LIKE ? AND id != ?").all(user.id, `${folder.path}/%`, folder.id);
      for (const d of descendants) {
        db.query("UPDATE folders SET path = ? WHERE id = ?").run(d.path.replace(folder.path, newPath), d.id);
      }
      const updated = db.query<FolderRow, [string]>("SELECT * FROM folders WHERE id = ?").get(folder.id)!;
      return jsonResponse({ folder: folderJson(updated) });
    })();
  }

  function trashFolder(ctx: Ctx): Response | Promise<Response> {
    const user = requireUser(ctx.user);
    const folder = db.query<FolderRow, [string, string]>("SELECT * FROM folders WHERE id = ? AND user_id = ? AND deleted_at IS NULL").get(ctx.params.id, user.id);
    if (!folder) throw new HttpError(404, "not_found", "No such folder.");
    if (folder.path === "/") throw new HttpError(400, "bad_request", "The root folder cannot be deleted.");
    const t = now();
    db.query("UPDATE folders SET deleted_at = ? WHERE user_id = ? AND (id = ? OR path LIKE ?)").run(t, user.id, folder.id, `${folder.path}/%`);
    db.query("UPDATE files SET deleted_at = ? WHERE user_id = ? AND folder_id IN (SELECT id FROM folders WHERE user_id = ? AND (id = ? OR path LIKE ?))")
      .run(t, user.id, user.id, folder.id, `${folder.path}/%`);
    return jsonResponse({ ok: true });
  }

  function zipFolder(ctx: Ctx): Response | Promise<Response> {
    const user = requireUser(ctx.user);
    const folder = db.query<FolderRow, [string, string]>("SELECT * FROM folders WHERE id = ? AND user_id = ? AND deleted_at IS NULL").get(ctx.params.id, user.id);
    if (!folder) throw new HttpError(404, "not_found", "No such folder.");
    const rows = db.query<FileRow & { folder_path: string }, [string, string, string]>(
      `SELECT f.*, d.path AS folder_path FROM files f JOIN folders d ON d.id = f.folder_id
       WHERE f.user_id = ? AND f.deleted_at IS NULL AND (d.path = ? OR d.path LIKE ?) ORDER BY d.path, f.name`,
    ).all(user.id, folder.path, folder.path === "/" ? "%" : `${folder.path}/%`);
    const base = folder.path === "/" ? "" : folder.path.slice(1) + "/";
    const entries = rows.filter((r) => existsSync(app.blobs.blobPath(r.sha256))).map((r) => ({
      name: (r.folder_path === "/" ? "" : r.folder_path.slice(1) + "/") + r.name,
      size: r.size,
      mtime: r.created_at,
      compress: isTextMime(r.mime) && r.size < 512 * 1024 * 1024,
      read: () => Bun.file(app.blobs.blobPath(r.sha256)).stream() as AsyncIterable<Uint8Array>,
    }));
    const archiveName = `${(folder.name || "kfiles").replace(/[^\w.\- ]+/g, "_")}.zip`;
    return new Response(zipStream(iterate(entries)), {
      headers: {
        "content-type": "application/zip",
        "content-disposition": `attachment; filename*=UTF-8''${encodeURIComponent(archiveName)}`,
        "cache-control": "no-store",
      },
    });
    function* iterate(list: ZipEntry[]): Generator<ZipEntry> { for (const e of list) yield e; }
  }

  function trashList(ctx: Ctx): Response | Promise<Response> {
    const user = requireUser(ctx.user);
    const files = db.query<FileRow & { folder_path: string }, [string]>(
      `SELECT f.*, d.path AS folder_path FROM files f JOIN folders d ON d.id = f.folder_id
       WHERE f.user_id = ? AND f.deleted_at IS NOT NULL ORDER BY f.deleted_at DESC LIMIT 500`,
    ).all(user.id);
    const folders = db.query<FolderRow, [string]>("SELECT * FROM folders WHERE user_id = ? AND deleted_at IS NOT NULL ORDER BY deleted_at DESC LIMIT 500").all(user.id);
    return jsonResponse({
      files: files.map((f) => ({ ...fileJson(f, f.folder_path), deleted_at: f.deleted_at })),
      folders: folders.map((f) => ({ ...folderJson(f), deleted_at: f.deleted_at })),
      retention_days: app.cfg.storage.trash_retention_days,
    });
  }

  function restore(ctx: Ctx): Response | Promise<Response> {
    const user = requireUser(ctx.user);
    const id = ctx.params.id;
    const file = db.query<FileRow, [string, string]>("SELECT * FROM files WHERE id = ? AND user_id = ?").get(id, user.id);
    if (file) {
      db.query("UPDATE files SET deleted_at = NULL WHERE id = ?").run(id);
      return jsonResponse({ ok: true, restored: id });
    }
    const folder = db.query<FolderRow, [string, string]>("SELECT * FROM folders WHERE id = ? AND user_id = ?").get(id, user.id);
    if (folder) {
      db.query("UPDATE folders SET deleted_at = NULL WHERE id = ?").run(id);
      db.query("UPDATE files SET deleted_at = NULL WHERE folder_id = ?").run(id);
      return jsonResponse({ ok: true, restored: id });
    }
    throw new HttpError(404, "not_found", "Nothing in the trash with that id.");
  }

  function purge(ctx: Ctx): Response | Promise<Response> {
    const user = requireUser(ctx.user);
    const id = ctx.params.id;
    const file = db.query<FileRow, [string, string]>("SELECT * FROM files WHERE id = ? AND user_id = ?").get(id, user.id);
    if (file) {
      const folder = db.query<FolderRow, [string]>("SELECT * FROM folders WHERE id = ?").get(file.folder_id);
      if (folder) void app.blobs.unlink(user.id, folder.path, file.name);
      db.query("DELETE FROM files WHERE id = ?").run(id);
      return jsonResponse({ ok: true });
    }
    const folder = db.query<FolderRow, [string, string]>("SELECT * FROM folders WHERE id = ? AND user_id = ?").get(id, user.id);
    if (!folder) throw new HttpError(404, "not_found", "Nothing in the trash with that id.");
    const kids = db.query<FileRow, [string, string, string, string]>("SELECT * FROM files WHERE user_id = ? AND folder_id IN (SELECT id FROM folders WHERE user_id = ? AND (id = ? OR path LIKE ?))")
      .all(user.id, user.id, id, `${folder.path}/%`);
    for (const f of kids) db.query("DELETE FROM files WHERE id = ?").run(f.id);
    db.query("DELETE FROM folders WHERE user_id = ? AND (id = ? OR path LIKE ?)").run(user.id, id, `${folder.path}/%`);
    rmSync(app.blobs.treePath(user.id, folder.path, ""), { recursive: true, force: true });
    return jsonResponse({ ok: true });
  }

  function emptyTrash(ctx: Ctx): Response | Promise<Response> {
    const user = requireUser(ctx.user);
    const files = db.query<FileRow, [string]>("SELECT * FROM files WHERE user_id = ? AND deleted_at IS NOT NULL").all(user.id);
    for (const f of files) db.query("DELETE FROM files WHERE id = ?").run(f.id);
    db.query("DELETE FROM folders WHERE user_id = ? AND deleted_at IS NOT NULL AND path != '/'").run(user.id);
    return jsonResponse({ ok: true, deleted: files.length });
  }
}
