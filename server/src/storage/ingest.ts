// Turn a verified temp file into a stored file record (blob + tree link + row + event).
import type { App } from "../types.ts";
import type { FileRow, FolderRow } from "../http/common.ts";
import { uniqueName } from "../http/common.ts";
import { mimeFor, now, uid, isImageMime, isVideoMime } from "../util.ts";

export type IngestResult = { file: FileRow; deduped: boolean; savedBytes: number; name: string };

export async function ingestFile(app: App, opts: {
  userId: string;
  folder: FolderRow;
  name: string;
  tmpPath: string;
  sha256: string;
  size: number;
  source: string;
}): Promise<IngestResult> {
  const { userId, folder, sha256, size, tmpPath } = opts;
  const alreadyStored = await app.blobs.has(sha256);
  const commit = await app.blobs.commit(tmpPath, sha256);
  const name = uniqueName(app, userId, folder.id, opts.name);
  const id = uid();
  const t = now();
  const mime = mimeFor(name);
  app.db.query(
    "INSERT INTO files(id, user_id, folder_id, name, size, mime, sha256, tags, thumb, created_at, updated_at) VALUES(?,?,?,?,?,?,?,?,?,?,?)",
  ).run(id, userId, folder.id, name, size, mime, sha256, "", isImageMime(mime) || isVideoMime(mime) ? 1 : 0, t, t);
  await app.blobs.link(userId, folder.path, name, sha256);
  const file = app.db.query<FileRow, [string]>("SELECT * FROM files WHERE id = ?").get(id)!;

  app.emit("file.uploaded", {
    ownerId: userId, fileId: id, name, size, sha256, mime,
    path: `${folder.path === "/" ? "" : folder.path}/${name}`,
    deduped: alreadyStored || commit.deduped, source: opts.source,
  });
  return { file, deduped: alreadyStored || commit.deduped, savedBytes: alreadyStored ? size : 0, name };
}
