// Share links: create with expiry and optional password, revoke, and the public read side.
import type { App, Ctx } from "../types.ts";
import { HttpError, requireUser } from "./auth.ts";
import { getFile, intactBlobPath, readJsonBody } from "./common.ts";
import { errorResponse, jsonResponse, now, uid } from "../util.ts";
import { existsSync } from "node:fs";

type ShareRow = { id: string; user_id: string; file_id: string; slug: string; expires_at: number | null; password_hash: string | null; downloads: number; created_at: number; revoked_at: number | null };

export function registerShareRoutes(app: App): void {
  const db = app.db;

  app.router.post("/api/shares", (ctx) => {
    const user = requireUser(ctx.user);
    return (async () => {
      const body = await readJsonBody<{ file_id?: string; expires_hours?: number; password?: string }>(ctx.req);
      if (!body?.file_id) throw new HttpError(400, "bad_request", "Send { file_id }.");
      const file = getFile(app, user.id, body.file_id);
      const slug = Buffer.from(crypto.getRandomValues(new Uint8Array(9))).toString("base64url");
      const expires = body.expires_hours && body.expires_hours > 0 ? now() + Math.round(body.expires_hours * 3600) : null;
      const pwHash = body.password ? await Bun.password.hash(body.password, { algorithm: "argon2id", memoryCost: 19456, timeCost: 2 }) : null;
      const id = uid();
      db.query("INSERT INTO shares(id, user_id, file_id, slug, expires_at, password_hash, created_at) VALUES(?,?,?,?,?,?,?)")
        .run(id, user.id, file.id, slug, expires, pwHash, now());
      app.emit("share.created", { ownerId: user.id, shareId: id, fileId: file.id, slug, expires_at: expires, password: !!pwHash });
      return jsonResponse({ share: shareJson({ id, user_id: user.id, file_id: file.id, slug, expires_at: expires, password_hash: pwHash, downloads: 0, created_at: now(), revoked_at: null }, file.name), url: `/s/${slug}` }, { status: 201 });
    })();
  });

  app.router.get("/api/shares", (ctx) => {
    const user = requireUser(ctx.user);
    const rows = db.query<ShareRow & { name: string; size: number }, [string]>(
      `SELECT s.*, f.name AS name, f.size AS size FROM shares s JOIN files f ON f.id = s.file_id
       WHERE s.user_id = ? ORDER BY s.created_at DESC LIMIT 500`,
    ).all(user.id);
    return jsonResponse({ shares: rows.map((r) => ({ ...shareJson(r, r.name), size: r.size })) });
  });

  app.router.delete("/api/shares/:id", (ctx) => {
    const user = requireUser(ctx.user);
    db.query("UPDATE shares SET revoked_at = ? WHERE id = ? AND user_id = ?").run(now(), ctx.params.id, user.id);
    return jsonResponse({ ok: true });
  });

  app.router.get("/api/share/:slug", (ctx) => publicShare(ctx, false), { public: true });
  app.router.get("/api/share/:slug/download", (ctx) => publicShare(ctx, true), { public: true });

  function publicShare(ctx: Ctx, download: boolean): Response | Promise<Response> {
    return (async () => {
      const share = db.query<ShareRow, [string]>("SELECT * FROM shares WHERE slug = ?").get(ctx.params.slug);
      if (!share) return errorResponse(404, "not_found", "This link is not available.");
      // A revoked link is its own fact, not a missing one: the sender turned it off, and a
      // person holding it is owed that difference from "it expired" and from "the file is
      // gone", because only the first means ask that person for a new one. 410 is what the
      // web's share page already reads as "no longer usable" (share.ts), and the code says
      // which of the three it was.
      if (share.revoked_at) return errorResponse(410, "revoked", "The sender revoked this link.");
      if (share.expires_at && share.expires_at < now()) return errorResponse(410, "expired", "This link has expired.");
      if (share.password_hash) {
        const pw = ctx.url.searchParams.get("password") ?? ctx.req.headers.get("x-share-password");
        if (!pw) return errorResponse(401, "password_required", "This link needs a password.");
        const ok = await Bun.password.verify(pw, share.password_hash);
        if (!ok) return errorResponse(403, "wrong_password", "That password did not work.");
      }
      // A file in the trash is one its owner has said is gone, so its public link stops working
      // with it. Restoring the file restores the link; a revoked share stays revoked, because
      // that is a separate flag on the share itself.
      const file = db.query<{ id: string; name: string; size: number; mime: string; sha256: string }, [string]>(
        "SELECT id, name, size, mime, sha256 FROM files WHERE id = ? AND deleted_at IS NULL",
      ).get(share.file_id);
      if (!file) return errorResponse(404, "gone", "The file behind this link is gone.");
      if (!download) {
        return jsonResponse({
          share: { slug: share.slug, expires_at: share.expires_at, downloads: share.downloads },
          file: { name: file.name, size: file.size, mime: file.mime },
        });
      }
      const blob = intactBlobPath(app, file);
      db.query("UPDATE shares SET downloads = downloads + 1 WHERE id = ?").run(share.id);
      return new Response(Bun.file(blob), {
        headers: {
          "content-type": file.mime,
          "content-length": String(file.size),
          "content-disposition": `attachment; filename*=UTF-8''${encodeURIComponent(file.name)}`,
          "cache-control": "private, no-store",
        },
      });
    })();
  }
}

function shareJson(row: ShareRow, fileName: string) {
  return {
    id: row.id, slug: row.slug, file_id: row.file_id, name: fileName,
    expires_at: row.expires_at, password: !!row.password_hash, downloads: row.downloads,
    created_at: row.created_at, revoked: !!row.revoked_at, url: `/s/${row.slug}`,
  };
}
