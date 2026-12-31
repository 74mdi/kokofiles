// Resumable, integrity-checked uploads: init -> PUT chunks -> state -> finish, plus single-shot raw upload.
import type { App, Ctx } from "../types.ts";
import { HttpError, requireUser } from "./auth.ts";
import { ensureFolder, fileJson, type FolderRow, readJsonBody } from "./common.ts";
import { ingestFile } from "../storage/ingest.ts";
import { countOf, errorResponse, jsonResponse, newHasher, normalisePath, now, parseJsonColumn, safeName, sha256Hex, uid } from "../util.ts";
import { mkdirSync, existsSync, renameSync, rmSync, statSync, readdirSync } from "node:fs";
import { join } from "node:path";

type UploadRow = {
  id: string; user_id: string; folder_id: string; name: string; size: number; sha256: string;
  chunk_size: number; chunk_count: number; received: string; status: string; file_id: string | null;
  created_at: number; updated_at: number;
};

export function registerUploadRoutes(app: App): void {
  const db = app.db;

  const uploadDir = (id: string) => join(app.dirs.tmp, id);
  const receivedParts = (row: UploadRow) =>
    new Set<number>(parseJsonColumn<number[]>(row.received, [], `uploads.received (${row.id})`));

  function getUpload(ctx: Ctx): UploadRow {
    const row = db.query<UploadRow, [string, string]>("SELECT * FROM uploads WHERE id = ? AND user_id = ?").get(ctx.params.id, requireUser(ctx.user).id);
    if (!row) throw new HttpError(404, "not_found", "No such upload.");
    return row;
  }

  app.router.post("/api/upload/init", (ctx) => {
    const user = requireUser(ctx.user);
    return (async () => {
      const body = await readJsonBody<{ path?: string; name?: string; size?: number; sha256?: string; chunk_size?: number }>(ctx.req);
      if (!body?.name || typeof body.size !== "number" || !body.sha256) throw new HttpError(400, "bad_request", "Send { path, name, size, sha256 }.");
      if (!/^[0-9a-f]{64}$/.test(body.sha256)) throw new HttpError(400, "bad_request", "sha256 must be 64 lowercase hex characters.");
      const folder = ensureFolder(app, user.id, normalisePath(body.path ?? "/"));
      const chunkSize = Math.min(Math.max(Number(body.chunk_size) || app.cfg.storage.chunk_size, 256 * 1024), 64 * 1024 * 1024);
      const chunkCount = Math.max(1, Math.ceil(body.size / chunkSize));
      // An upload with the same name, size and hash in the same folder is the same
      // bytes. Handing back the open one is what makes a resumed upload resume after a
      // reload: the client asks where to start and gets the chunks the server already
      // holds, instead of a fresh id and a re-send from zero. Content is identified by
      // its sha256, so reusing the row cannot mix two different files.
      const open = db.query<UploadRow, [string, string, string, number, string]>(
        "SELECT * FROM uploads WHERE user_id = ? AND folder_id = ? AND name = ? AND size = ? AND sha256 = ? AND status = 'open' ORDER BY created_at DESC LIMIT 1",
      ).get(user.id, folder.id, safeName(body.name), body.size, body.sha256);
      if (open) {
        return jsonResponse({
          id: open.id,
          chunk_size: open.chunk_size,
          chunk_count: open.chunk_count,
          received: parseJsonColumn<number[]>(open.received, [], `uploads.received (${open.id})`),
          path: folder.path,
          resumed: true,
        });
      }
      const id = uid();
      const t = now();
      db.query(
        "INSERT INTO uploads(id, user_id, folder_id, name, size, sha256, chunk_size, chunk_count, received, status, created_at, updated_at) VALUES(?,?,?,?,?,?,?,?,?,?,?,?)",
      ).run(id, user.id, folder.id, safeName(body.name), body.size, body.sha256, chunkSize, chunkCount, "[]", "open", t, t);
      mkdirSync(uploadDir(id), { recursive: true });
      return jsonResponse({ id, chunk_size: chunkSize, chunk_count: chunkCount, received: [], path: folder.path }, { status: 201 });
    })();
  });

  app.router.put("/api/upload/:id/:n", (ctx) => {
    const user = requireUser(ctx.user);
    return (async () => {
      const upload = getUpload(ctx);
      if (upload.status !== "open") throw new HttpError(409, "closed", "This upload is already finished.");
      const n = Number(ctx.params.n);
      if (!Number.isInteger(n) || n < 0 || n >= upload.chunk_count) throw new HttpError(400, "bad_chunk", "Chunk index out of range.");
      const expected = ctx.req.headers.get("x-chunk-sha256");
      const dir = uploadDir(upload.id);
      mkdirSync(dir, { recursive: true });
      // One name per writer. Two clients can be sending the same chunk of the same
      // upload at once (the app re-enqueues a task while a share intake is still
      // running, or a person shares the same file twice), and with a shared `n.part`
      // the first rename wins and the second throws ENOENT, which surfaced as a 500 in
      // the transfer row. Each write gets its own file and the rename is idempotent.
      const partPath = join(dir, `${n}.${Math.random().toString(36).slice(2)}.part`);
      const writer = Bun.file(partPath).writer();
      const hasher = newHasher();
      let bytes = 0;
      const isLast = n === upload.chunk_count - 1;
      const maxChunk = isLast ? upload.size - upload.chunk_size * (upload.chunk_count - 1) : upload.chunk_size;
      // A zero-byte file has one chunk and that chunk is empty: there is no body to read, and
      // that is the whole file rather than a broken request. A chunk with no body for a file
      // that has bytes is still the error it was.
      if (!ctx.req.body && maxChunk !== 0) throw new HttpError(400, "bad_chunk", "Empty chunk.");
      if (ctx.req.body) {
        for await (const chunk of ctx.req.body as unknown as AsyncIterable<Uint8Array>) {
          hasher.update(chunk);
          bytes += chunk.length;
          await writer.write(chunk);
        }
      }
      await writer.end();
      const digest = hasher.digestHex();
      if (expected && expected !== digest) {
        rmSync(partPath, { force: true });
        throw new HttpError(400, "chunk_hash", "Chunk hash did not match; resend this chunk.", { expected, actual: digest });
      }
      if (bytes !== maxChunk) {
        rmSync(partPath, { force: true });
        throw new HttpError(400, "chunk_size", `Chunk ${n} was ${bytes} bytes, expected ${maxChunk}.`);
      }
      // Both paths are in this upload's own temp directory, so a rename is the whole
      // move; shelling out to mv blocked the event loop once per chunk.
      try {
        renameSync(partPath, join(dir, `${n}`));
      } catch (err) {
        // The other writer already put this chunk in place. Same bytes, same chunk
        // index, verified against the same hash: that is the result either way.
        if (!existsSync(join(dir, `${n}`))) {
          rmSync(partPath, { force: true });
          throw err;
        }
        rmSync(partPath, { force: true });
      }
      // Re-read `received` here, after every await in this handler. The row read at the top is
      // stale once a second chunk is in flight, and merging into it drops that request's index,
      // which leaves the upload permanently "missing" a chunk it has on disk. Read, merge and
      // write below run with no await between them, so a parallel chunk cannot slip in between.
      const fresh = db.query<{ received: string }, [string]>("SELECT received FROM uploads WHERE id = ?").get(upload.id)!;
      const received = receivedParts({ ...upload, received: fresh.received });
      received.add(n);
      db.query("UPDATE uploads SET received = ?, updated_at = ? WHERE id = ?").run(JSON.stringify([...received].sort((a, b) => a - b)), now(), upload.id);
      return jsonResponse({ ok: true, chunk: n, received: received.size, chunk_count: upload.chunk_count });
    })();
  });

  app.router.get("/api/upload/:id/state", (ctx) => {
    const upload = getUpload(ctx);
    const received = receivedParts(upload);
    const missing: number[] = [];
    for (let i = 0; i < upload.chunk_count; i++) if (!received.has(i)) missing.push(i);
    return jsonResponse({
      id: upload.id, name: upload.name, size: upload.size, sha256: upload.sha256,
      chunk_size: upload.chunk_size, chunk_count: upload.chunk_count,
      received: [...received].sort((a, b) => a - b), missing, status: upload.status, file_id: upload.file_id,
    });
  });

  app.router.post("/api/upload/:id/finish", (ctx) => {
    const user = requireUser(ctx.user);
    return (async () => {
      const upload = getUpload(ctx);
      if (upload.status === "done") return jsonResponse({ ok: true, deduped: true, file_id: upload.file_id, already: true });
      // Claim the upload before doing any work. A phone that loses the response to `finish`
      // sends it again while the first one is still assembling, and two passes would commit
      // the same upload twice. This UPDATE is a compare-and-swap; a claim older than the
      // window is treated as abandoned so a finish that died half-way can still be retried.
      const CLAIM_SECONDS = 60;
      const claim = db.query(
        "UPDATE uploads SET status = 'finishing', updated_at = ? WHERE id = ? AND (status = 'open' OR (status = 'finishing' AND updated_at < ?))",
      ).run(now(), upload.id, now() - CLAIM_SECONDS);
      if (claim.changes === 0) {
        const row = db.query<UploadRow, [string]>("SELECT * FROM uploads WHERE id = ?").get(upload.id)!;
        if (row.status === "done") return jsonResponse({ ok: true, deduped: true, file_id: row.file_id, already: true });
        throw new HttpError(409, "in_progress", "This upload is already being finished. Retry in a moment.");
      }
      try {
        return await finishClaimed(user, upload);
      } catch (err) {
        // Hand the upload back so a retry can take it, unless it was committed.
        db.query("UPDATE uploads SET status = CASE WHEN status = 'finishing' THEN 'open' ELSE status END, updated_at = ? WHERE id = ?").run(now(), upload.id);
        throw err;
      }
    })();
  });

  async function finishClaimed(user: { id: string }, upload: UploadRow) {
    const received = receivedParts(upload);
    const missing: number[] = [];
    for (let i = 0; i < upload.chunk_count; i++) if (!received.has(i)) missing.push(i);
    if (missing.length) throw new HttpError(409, "incomplete", `Upload still missing ${countOf(missing.length, "chunk")}.`, { missing });

    const folder = db.query<FolderRow, [string]>("SELECT * FROM folders WHERE id = ?").get(upload.folder_id)!;
    const assembled = join(app.dirs.tmp, `${upload.id}.full`);
    const writer = Bun.file(assembled).writer();
    const hasher = newHasher();
    let total = 0;
    for (let i = 0; i < upload.chunk_count; i++) {
      const part = Bun.file(join(uploadDir(upload.id), `${i}`));
      if (!(await part.exists())) throw new HttpError(409, "incomplete", `Chunk ${i} vanished from disk.`);
      for await (const chunk of part.stream()) {
        hasher.update(chunk);
        total += chunk.length;
        await writer.write(chunk);
      }
    }
    await writer.end();
    const digest = hasher.digestHex();
    if (total !== upload.size) {
      rmSync(assembled, { force: true });
      throw new HttpError(400, "size_mismatch", `Assembled ${total} bytes, expected ${upload.size}.`);
    }
    if (digest !== upload.sha256) {
      rmSync(assembled, { force: true });
      db.query("UPDATE uploads SET received = '[]', updated_at = ? WHERE id = ?").run(now(), upload.id);
      for (const f of readdirSync(uploadDir(upload.id))) rmSync(join(uploadDir(upload.id), f), { force: true });
      throw new HttpError(400, "hash_mismatch", "The file did not match its sha256. Chunks cleared, send it again.", { expected: upload.sha256, actual: digest });
    }
    const result = await ingestFile(app, {
      userId: user.id, folder, name: upload.name, tmpPath: assembled, sha256: digest, size: total, source: "api",
    });
    db.query("UPDATE uploads SET status = 'done', file_id = ?, updated_at = ? WHERE id = ?").run(result.file.id, now(), upload.id);
    rmSync(uploadDir(upload.id), { recursive: true, force: true });
    return jsonResponse({
      ok: true, file: fileJson(result.file, folder.path), deduped: result.deduped,
      saved_bytes: result.savedBytes, name: result.name,
    }, { status: 201 });
  }

  // Single-shot upload for bots and small files: raw body or multipart.
  app.router.post("/api/files/raw", (ctx) => {
    const user = requireUser(ctx.user);
    return (async () => {
      const contentType = ctx.req.headers.get("content-type") ?? "";
      const folder = ensureFolder(app, user.id, normalisePath(ctx.url.searchParams.get("path") ?? "/"));
      const tmp = join(app.dirs.tmp, `raw-${uid()}`);
      const hasher = newHasher();
      let bytes = 0;
      const cap = app.cfg.limits.max_upload_bytes;

      if (contentType.startsWith("multipart/form-data")) {
        const declared = Number(ctx.req.headers.get("content-length") ?? 0);
        if (cap > 0 && declared > cap) throw new HttpError(413, "too_large", `That upload is over the ${cap} byte limit.`);
        const form = await ctx.req.formData();
        const entry = [...form.values()].find((v) => typeof v === "object" && v !== null && "stream" in (v as any)) as File | undefined;
        if (!entry) throw new HttpError(400, "bad_request", "No file part in the form.");
        const writer = Bun.file(tmp).writer();
        for await (const chunk of (entry as File).stream() as unknown as AsyncIterable<Uint8Array>) {
          hasher.update(chunk); bytes += chunk.length;
          if (cap > 0 && bytes > cap) { await writer.end(); rmSync(tmp, { force: true }); throw new HttpError(413, "too_large", `That upload is over the ${cap} byte limit.`); }
          await writer.write(chunk);
        }
        await writer.end();
        const name = safeName(ctx.url.searchParams.get("name") ?? (entry as File).name ?? "upload.bin");
        const result = await ingestFile(app, { userId: user.id, folder, name, tmpPath: tmp, sha256: hasher.digestHex(), size: bytes, source: "raw" });
        return jsonResponse({ ok: true, file: fileJson(result.file, folder.path), deduped: result.deduped, saved_bytes: result.savedBytes, name: result.name }, { status: 201 });
      }

      // A zero-byte file is a file. An empty body with a name is a file of no bytes, not a
      // broken request, and refusing it meant no .gitkeep, no placeholder and nothing a tool
      // had just touched could be uploaded at all. The body is optional; the name is not.
      const writer = Bun.file(tmp).writer();
      try {
        if (ctx.req.body) {
          for await (const chunk of ctx.req.body as unknown as AsyncIterable<Uint8Array>) {
            hasher.update(chunk); bytes += chunk.length;
            if (cap > 0 && bytes > cap) { await writer.end(); rmSync(tmp, { force: true }); throw new HttpError(413, "too_large", `That upload is over the ${cap} byte limit.`); }
            await writer.write(chunk);
          }
        }
        await writer.end();
      } catch (err) {
        rmSync(tmp, { force: true });
        throw err;
      }
      const name = safeName(ctx.url.searchParams.get("name") ?? ctx.req.headers.get("x-filename") ?? "upload.bin");
      const result = await ingestFile(app, { userId: user.id, folder, name, tmpPath: tmp, sha256: hasher.digestHex(), size: bytes, source: "raw" });
      return jsonResponse({ ok: true, file: fileJson(result.file, folder.path), deduped: result.deduped, saved_bytes: result.savedBytes, name: result.name }, { status: 201 });
    })();
  });
}
