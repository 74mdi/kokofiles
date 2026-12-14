// Shared lookups and row shapes used by the HTTP modules.
import type { App } from "../types.ts";
import { HttpError } from "./auth.ts";
import { normalisePath, now, safeName, uid } from "../util.ts";
import { statSync } from "node:fs";

export type FolderRow = { id: string; user_id: string; parent_id: string | null; name: string; path: string; created_at: number; updated_at: number; deleted_at: number | null };
export type FileRow = {
  id: string; user_id: string; folder_id: string; name: string; size: number; mime: string; sha256: string;
  tags: string; thumb: number; created_at: number; updated_at: number; deleted_at: number | null;
};

export function folderByPath(app: App, userId: string, path: string): FolderRow | null {
  const p = normalisePath(path);
  return app.db.query<FolderRow, [string, string]>("SELECT * FROM folders WHERE user_id = ? AND path = ? AND deleted_at IS NULL").get(userId, p);
}

export function ensureFolder(app: App, userId: string, path: string): FolderRow {
  const p = normalisePath(path);
  const existing = folderByPath(app, userId, p);
  if (existing) return existing;
  if (p === "/") throw new HttpError(500, "no_root", "Root folder missing.");
  const parentPath = p.slice(0, p.lastIndexOf("/")) || "/";
  const parent = ensureFolder(app, userId, parentPath);
  const t = now();
  const id = uid();
  app.db.query("INSERT INTO folders(id, user_id, parent_id, name, path, created_at, updated_at) VALUES(?,?,?,?,?,?,?)")
    .run(id, userId, parent.id, p.slice(p.lastIndexOf("/") + 1), p, t, t);
  return folderByPath(app, userId, p)!;
}

export function createFolder(app: App, userId: string, parentPath: string, name: string): FolderRow {
  const clean = safeName(name);
  const parent = ensureFolder(app, userId, parentPath);
  const path = `${parent.path === "/" ? "" : parent.path}/${clean}`;
  if (folderByPath(app, userId, path)) throw new HttpError(409, "exists", `A folder called ${clean} already exists here.`);
  const t = now();
  const id = uid();
  app.db.query("INSERT INTO folders(id, user_id, parent_id, name, path, created_at, updated_at) VALUES(?,?,?,?,?,?,?)")
    .run(id, userId, parent.id, clean, path, t, t);
  return folderByPath(app, userId, path)!;
}

/**
 * The request body, or a named 400 when it cannot be read. A body that will not parse
 * is not an empty patch: answering 200 to a change that was never applied reads to a
 * person as saved.
 */
export async function readJsonBody<T extends object>(req: Request): Promise<Partial<T>> {
  const text = await req.text();
  if (!text.trim()) return {};
  let parsed: unknown;
  try {
    parsed = JSON.parse(text);
  } catch {
    throw new HttpError(400, "bad_json", "The request body is not valid JSON.");
  }
  if (parsed === null || typeof parsed !== "object" || Array.isArray(parsed)) {
    throw new HttpError(400, "bad_json", "The request body must be a JSON object.");
  }
  return parsed as Partial<T>;
}

/** The blob a file row points at, checked against the length the row claims.
 *
 *  A blob whose length is wrong is not a missing file: the file is right there and the server
 *  cannot read it correctly. Saying "not found" would send someone looking for something that
 *  exists, so this answers 500 with both numbers, which is the honest description of a
 *  storage fault rather than a request fault. Every read path goes through here.
 */
export function intactBlobPath(app: App, file: { sha256: string; size: number; name: string }): string {
  const blob = app.blobs.blobPath(file.sha256);
  const stat = statSync(blob, { throwIfNoEntry: false });
  if (!stat) throw new HttpError(410, "gone", "The stored bytes for this file are missing.");
  if (stat.size !== file.size) {
    throw new HttpError(500, "damaged",
      `The stored copy of ${file.name} is damaged on the server: it holds ${stat.size} bytes and the file record expects ${file.size}.`);
  }
  return blob;
}

export function getFile(app: App, userId: string, id: string): FileRow {
  const row = app.db.query<FileRow, [string, string]>("SELECT * FROM files WHERE id = ? AND user_id = ? AND deleted_at IS NULL").get(id, userId);
  if (!row) throw new HttpError(404, "not_found", "No such file.");
  return row;
}

export function fileJson(row: FileRow, folderPath: string) {
  return {
    id: row.id,
    name: row.name,
    size: row.size,
    mime: row.mime,
    sha256: row.sha256,
    tags: row.tags ? row.tags.split(",").filter(Boolean) : [],
    thumb: !!row.thumb,
    folder_id: row.folder_id,
    path: `${folderPath === "/" ? "" : folderPath}/${row.name}`,
    created_at: row.created_at,
    updated_at: row.updated_at,
  };
}

export function folderJson(row: FolderRow) {
  return { id: row.id, name: row.name, path: row.path, created_at: row.created_at, updated_at: row.updated_at };
}

export function breadcrumbs(path: string): { name: string; path: string }[] {
  const crumbs = [{ name: "Files", path: "/" }];
  let acc = "";
  for (const seg of path.split("/").filter(Boolean)) {
    acc += `/${seg}`;
    crumbs.push({ name: seg, path: acc });
  }
  return crumbs;
}

export function uniqueName(app: App, userId: string, folderId: string, name: string): string {
  const taken = (n: string) =>
    !!app.db.query<{ id: string }, [string, string, string]>("SELECT id FROM files WHERE user_id = ? AND folder_id = ? AND name = ? AND deleted_at IS NULL").get(userId, folderId, n) ||
    !!app.db.query<{ id: string }, [string, string]>("SELECT id FROM folders WHERE user_id = ? AND path = ? AND deleted_at IS NULL").get(userId, `${folderId === "" ? "" : ""}${n}`);
  if (!taken(name)) return name;
  const dot = name.lastIndexOf(".");
  const stem = dot > 0 ? name.slice(0, dot) : name;
  const ext = dot > 0 ? name.slice(dot) : "";
  for (let i = 2; i < 1000; i++) {
    const candidate = `${stem} (${i})${ext}`;
    if (!app.db.query<{ id: string }, [string, string, string]>("SELECT id FROM files WHERE user_id = ? AND folder_id = ? AND name = ? AND deleted_at IS NULL").get(userId, folderId, candidate)) return candidate;
  }
  return `${stem}-${Date.now()}${ext}`;
}
