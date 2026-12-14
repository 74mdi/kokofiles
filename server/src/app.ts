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
        const ctx: Ctx = { req, url, params: match.params, user: auth?.user, authKind: auth?.kind ?? "none", app };
        if (!match.publicRoute && !ctx.user) return errorResponse(401, "unauthorized", "Sign in first.");
        try {
          return await match.handler(ctx);
        } catch (err) {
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

      return serveStatic(req, pathname);
    },
    emit(type: string, data: Record<string, unknown>): void {
      const id = uid();
      const payload = { type, timestamp: new Date().toISOString(), data };
      db.query("INSERT INTO events(id, user_id, type, data, created_at) VALUES(?,?,?,?,?)").run(
        id, (data.ownerId as string) ?? "", type, JSON.stringify(payload), now(),
      );
      // A webhook that cannot be queued leaves this event row with no delivery, so the
      // failure is logged against the id that did get written.
      void import("./webhooks/dispatch.ts")
        .then((m) => m.enqueueEvent(app, type, payload))
        .catch((err) => console.error(`[kfiles] webhook enqueue failed for event ${id} (${type})`, err));
    },
  };

  // Text goes out compressed and everything already compressed goes out as it is: a woff2,
  // a png or a zip gains nothing from gzip and the attempt costs CPU on both ends. The
  // threshold keeps tiny responses (a favicon, a two-line html) from growing a header and
  // a round of work for no saving.
  const COMPRESSIBLE = /^(?:text\/|application\/(?:json|javascript|xml|manifest\+json)|image\/svg\+xml)/i;
  const GZIP_MIN_BYTES = 1024;
  // The client's own files never change under a given name, so the compressed bytes are
  // kept per file rather than recomputed on every request.
  const gzCache = new Map<string, { stamp: string; bytes: Uint8Array }>();

  function acceptsGzip(req: Request): boolean {
    const header = req.headers.get("accept-encoding") ?? "";
    return /(?:^|,)\s*gzip\s*(?:;|,|$)/i.test(header);
  }

  async function gzipped(filePath: string, file: ReturnType<typeof Bun.file>): Promise<Uint8Array> {
    const stamp = `${file.size}:${file.lastModified}`;
    const hit = gzCache.get(filePath);
    if (hit && hit.stamp === stamp) return hit.bytes;
    const bytes = Bun.gzipSync(await file.bytes()) as Uint8Array;
    gzCache.set(filePath, { stamp, bytes });
    return bytes;
  }

  async function serveStatic(req: Request, pathname: string): Promise<Response> {
    const index = join(webDist, "index.html");
    if (!existsSync(index)) {
      return new Response("KFiles web client is not built yet. Run: bun run build\n", {
        status: 200, headers: { "content-type": "text/plain; charset=utf-8" },
      });
    }
    const rel = pathname === "/" ? "/index.html" : pathname;
    const filePath = join(webDist, rel);
    const exists = filePath.startsWith(webDist) && existsSync(filePath);
    if (!exists) {
      if (pathname.includes(".")) return errorResponse(404, "not_found", "Not found.");
    }
    const servePath = exists ? filePath : index;
    const f = Bun.file(servePath);
    const type = f.type || "application/octet-stream";
    const immutable = exists && (/\.[0-9a-f]{8}\./.test(rel) || rel.startsWith("/assets/"));
    const headers: Record<string, string> = {
      "content-type": type,
      "cache-control": immutable ? "public, max-age=31536000, immutable" : "no-cache",
    };
    const compressible = COMPRESSIBLE.test(type);
    if (compressible) headers["vary"] = "accept-encoding";
    if (compressible && f.size >= GZIP_MIN_BYTES && acceptsGzip(req)) {
      const bytes = await gzipped(servePath, f);
      headers["content-encoding"] = "gzip";
      // The DOM types for BodyInit do not admit a plain Uint8Array; the runtime does.
      return new Response(bytes as unknown as BodyInit, { headers });
    }
    return new Response(f, { headers });
  }

  return app;
}
