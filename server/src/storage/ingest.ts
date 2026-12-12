// Turn a verified temp file into a stored file record (blob + tree link + row + event).
import type { App } from "../types.ts";
import type { FileRow, FolderRow } from "../http/common.ts";
import { uniqueName } from "../http/common.ts";
import { mimeFor, now, uid, isImageMime, isVideoMime } from "../util.ts";
import { rmSync } from "node:fs";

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

  // Same bytes, same name, same folder is one file. Two passes of a backup that
  // overlapped, a retry after a timeout, or a client that resumes an upload it had
  // already finished must not leave a second row behind: that is how an emulator run
  // with 24 photos produced "roof-13 (2).jpg" through "roof-24 (2).jpg". The bytes
  // were already deduplicated, so the content identity existed; what was missing was
  // the listing treating two records with the same blob and the same name as one
  // file. A different name is still a second file, so the name stays in the key.
  const sameFile = app.db.query<FileRow, [string, string, string, string]>(
    "SELECT * FROM files WHERE user_id = ? AND folder_id = ? AND name = ? AND sha256 = ? AND deleted_at IS NULL",
  ).get(userId, folder.id, opts.name, sha256);
  if (sameFile) {
    rmSync(tmpPath, { force: true });
    return { file: sameFile, deduped: true, savedBytes: size, name: sameFile.name };
  }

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
