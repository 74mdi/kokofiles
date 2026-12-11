import type { Config } from "./config.ts";
import type { DB } from "./db.ts";
import type { App, Ctx } from "./types.ts";
import { BlobStore } from "./storage/blobs.ts";
import { Router } from "./http/router.ts";
import { authenticate, HttpError } from "./http/auth.ts";
import { errorResponse, now, uid } from "./util.ts";
import { existsSync } from "node:fs";
import { join } from "node:path";

export type Dirs = { root: string; files: string; tree: string; tmp: string; thumbs: string; db: string };

export function makeDirs(root: string): Dirs {
  const abs = root.startsWith("/") ? root : join(process.cwd(), root);
  return {
    root: abs,
    files: join(abs, "files"),
    tree: join(abs, "tree"),
    tmp: join(abs, "tmp"),
    thumbs: join(abs, "thumbs"),
    db: join(abs, "kfiles.db"),
  };
}

export function createApp(cfg: Config, db: DB, dirs: Dirs): App {
  const blobs = new BlobStore(dirs.files, dirs.tree);
  const router = new Router();
  const webDist = join(import.meta.dir, "..", "..", "web", "dist");

  const app: App = {
    cfg, db, blobs, router, dirs,
    async handle(req: Request): Promise<Response> {
      const url = new URL(req.url);
      const pathname = url.pathname;

      // Same-origin check for state-changing calls (cookie sessions are SameSite=Lax as well).
      if (!["GET", "HEAD", "OPTIONS"].includes(req.method)) {
        const origin = req.headers.get("origin");
        if (origin) {
          const host = req.headers.get("host");
          let sameOrigin = false;
          try { sameOrigin = new URL(origin).host === host; } catch { sameOrigin = false; }
          if (!sameOrigin) return errorResponse(403, "cross_origin", "Cross-origin request rejected.");
        }
      }

      const match = router.match(req.method, pathname);
      if (match) {
        const auth = authenticate(db, req);
        if (process.env.KFILES_DEBUG) console.log("[debug]", req.method, pathname, "auth=", auth ? auth.kind : "none", "cookie=", req.headers.get("cookie")?.slice(0, 20));
        const ctx: Ctx = { req, url, params: match.params, user: auth?.user, authKind: auth?.kind ?? "none", app };
        if (!match.publicRoute && !ctx.user) return errorResponse(401, "unauthorized", "Sign in first.");
        try {
          return await match.handler(ctx);
        } catch (err) {
          if (process.env.KFILES_DEBUG) console.error("[kfiles] handler threw", err);
          if (err instanceof HttpError) return errorResponse(err.status, err.code, err.message, err.extra);
          const code = (err as { code?: string } | null)?.code ?? "";
          const message = err instanceof Error ? err.message : "";
          if (code === "ENOSPC" || message.includes("ENOSPC") || message.includes("No space left")) {
            return errorResponse(507, "no_space", "The disk is full. Nothing was saved for this request.");
          }
          if (code === "EACCES" || code === "EROFS") {
            return errorResponse(500, "read_only", "KFiles could not write to its data directory. Check permissions on the data volume.");
          }
          console.error("[kfiles] handler error", pathname, err);
          return errorResponse(500, "internal", "The server hit an error handling that request.");
        }
      }

      if (pathname.startsWith("/api/")) return errorResponse(404, "not_found", "No such endpoint.");
      if (pathname.startsWith("/hook/")) return errorResponse(404, "not_found", "No such webhook.");

      return serveStatic(pathname);
    },
    emit(type: string, data: Record<string, unknown>): void {
      const id = uid();
      const payload = { type, timestamp: new Date().toISOString(), data };
      db.query("INSERT INTO events(id, user_id, type, data, created_at) VALUES(?,?,?,?,?)").run(
        id, (data.ownerId as string) ?? "", type, JSON.stringify(payload), now(),
      );
      void import("./webhooks/dispatch.ts").then((m) => m.enqueueEvent(app, type, payload)).catch((e) => console.error("[kfiles] webhook enqueue failed", e));
    },
  };

  async function serveStatic(pathname: string): Promise<Response> {
    const index = join(webDist, "index.html");
    if (!existsSync(index)) {
      return new Response("KFiles web client is not built yet. Run: bun run build\n", {
        status: 200, headers: { "content-type": "text/plain; charset=utf-8" },
      });
    }
    const rel = pathname === "/" ? "/index.html" : pathname;
    const filePath = join(webDist, rel);
    if (!filePath.startsWith(webDist) || !existsSync(filePath)) {
      if (pathname.includes(".")) return errorResponse(404, "not_found", "Not found.");
      return new Response(Bun.file(index), { headers: { "content-type": "text/html; charset=utf-8", "cache-control": "no-cache" } });
    }
    const f = Bun.file(filePath);
    const immutable = /\.[0-9a-f]{8}\./.test(rel) || rel.startsWith("/assets/");
    return new Response(f, {
      headers: {
        "content-type": f.type || "application/octet-stream",
        "cache-control": immutable ? "public, max-age=31536000, immutable" : "no-cache",
      },
    });
  }

  return app;
}
