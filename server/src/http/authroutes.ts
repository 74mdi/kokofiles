// Session login/logout, current user, API tokens.
import type { App, Ctx } from "../types.ts";
import { readJsonBody } from "./common.ts";
import { clearCookie, createSession, HttpError, loginBlocked, newApiToken, noteLoginFailure, requireUser, sessionCookie, verifyPassword } from "./auth.ts";
import { errorResponse, jsonResponse, now, sha256Hex } from "../util.ts";
import { clientIp } from "../util.ts";
import { readSettings } from "./settings.ts";

export function registerAuthRoutes(app: App): void {
  const db = app.db;
  const secure = app.cfg.server.public_url.startsWith("https") || app.cfg.server.tls;

  app.router.post("/api/auth/login", (ctx) => {
    return (async () => {
      const ip = clientIp(ctx.req);
      if (loginBlocked(ip)) return errorResponse(429, "throttled", "Too many attempts. Wait ten minutes.");
      const body = await readJsonBody<{ username?: string; password?: string }>(ctx.req);
      if (!body?.password) throw new HttpError(400, "bad_request", "Send { username, password }.");
      const user = await verifyPassword(db, body.username ?? "owner", body.password);
      if (!user) {
        noteLoginFailure(ip);
        return errorResponse(401, "bad_credentials", "That password did not work.");
      }
      const sid = createSession(db, user.id, ctx.req.headers.get("user-agent"), app.cfg.auth.session_days);
      return jsonResponse({ ok: true, user: { id: user.id, username: user.username } }, {
        headers: { "set-cookie": sessionCookie(sid, app.cfg.auth.session_days, secure) },
      });
    })();
  }, { public: true });

  app.router.post("/api/auth/logout", (ctx: Ctx) => {
    const cookie = ctx.req.headers.get("cookie") ?? "";
    const sid = cookie.split(";").map((c) => c.trim()).find((c) => c.startsWith("kf_session="))?.slice("kf_session=".length);
    if (sid) db.query("DELETE FROM sessions WHERE id = ?").run(sid);
    return jsonResponse({ ok: true }, { headers: { "set-cookie": clearCookie(secure) } });
  });

  // The client asks this first. It always answers 200, so a signed-out visitor
  // never produces a 401 in the console for the normal case of not being signed in.
  app.router.get("/api/auth/state", (ctx) => jsonResponse({ signed_in: !!ctx.user }), { public: true });

  app.router.get("/api/auth/me", (ctx) => {
    const user = requireUser(ctx.user);
    return jsonResponse({
      user: { id: user.id, username: user.username },
      settings: readSettings(app),
      storage: storageSummary(app),
    });
  });

  app.router.get("/api/tokens", (ctx) => {
    const user = requireUser(ctx.user);
    const rows = db.query<{ id: string; name: string; created_at: number; last_used_at: number | null; revoked_at: number | null }, [string]>(
      "SELECT id, name, created_at, last_used_at, revoked_at FROM api_tokens WHERE user_id = ? ORDER BY created_at DESC",
    ).all(user.id);
    return jsonResponse({ tokens: rows });
  });

  app.router.post("/api/tokens", (ctx) => {
    const user = requireUser(ctx.user);
    return (async () => {
      const body = await readJsonBody<{ name?: string }>(ctx.req);
      const made = newApiToken(db, user.id, body.name?.trim() || "api token");
      return jsonResponse({ id: made.id, token: made.token, note: "This is the only time the token is shown." }, { status: 201 });
    })();
  });

  app.router.delete("/api/tokens/:id", (ctx) => {
    const user = requireUser(ctx.user);
    db.query("UPDATE api_tokens SET revoked_at = ? WHERE id = ? AND user_id = ?").run(now(), ctx.params.id, user.id);
    return jsonResponse({ ok: true });
  });
}

export function storageSummary(app: App) {
  const row = app.db.query<{ files: number; bytes: number }, []>(
    "SELECT COUNT(*) AS files, COALESCE(SUM(size),0) AS bytes FROM files WHERE deleted_at IS NULL",
  ).get()!;
  const blobs = app.db.query<{ blobs: number }, []>("SELECT COUNT(DISTINCT sha256) AS blobs FROM files WHERE deleted_at IS NULL").get()!;
  const stored = app.db.query<{ bytes: number }, []>(
    "SELECT COALESCE(SUM(size),0) AS bytes FROM (SELECT MAX(size) AS size FROM files WHERE deleted_at IS NULL GROUP BY sha256)",
  ).get()!;
  // Bytes the disk holds only because something sits in the trash. A trashed
  // blob still occupies space until the purge, so a figure labelled "on disk"
  // that leaves it out is a number the user cannot reconcile with df.
  const trash = app.db.query<{ files: number; bytes: number }, []>(
    "SELECT COALESCE(SUM(n),0) AS files, COALESCE(SUM(size),0) AS bytes FROM ("
      + "SELECT COUNT(*) AS n, MAX(size) AS size FROM files GROUP BY sha256 "
      + "HAVING SUM(CASE WHEN deleted_at IS NULL THEN 1 ELSE 0 END) = 0)",
  ).get()!;
  return {
    files: row.files,
    logical_bytes: row.bytes,
    stored_bytes: stored.bytes,
    saved_bytes: Math.max(0, row.bytes - stored.bytes),
    blobs: blobs.blobs,
    trash_files: trash.files,
    trash_bytes: trash.bytes,
  };
}
