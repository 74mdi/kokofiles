// Webhook tokens (bot uploads), endpoints (outbound events), logs, test ping, and the public /hook/:token intake.
import type { App, Ctx } from "../types.ts";
import { HttpError, requireUser } from "./auth.ts";
import { ensureFolder, fileJson, type FolderRow, readJsonBody } from "./common.ts";
import { ingestFile } from "../storage/ingest.ts";
import { errorResponse, jsonResponse, newHasher, normalisePath, now, parseJsonColumn, safeName, sha256Hex, uid } from "../util.ts";
import { generateSecret, sign, ID_HEADER, SIGNATURE_HEADER, TIMESTAMP_HEADER } from "../webhooks/sign.ts";
import { WEBHOOK_EVENTS } from "../webhook-events.ts";
import { assertSafeTarget, deliverDue } from "../webhooks/dispatch.ts";
import { rmSync, mkdirSync } from "node:fs";
import { join } from "node:path";

type TokenRow = { id: string; user_id: string; name: string; token_hash: string; prefix: string; folder_id: string; max_bytes: number; expires_at: number | null; enabled: number; created_at: number; last_used_at: number | null };
/** Events arrive as an array from the web client and as "*" or "a,b" from curl. One shape going in. */
function normaliseEvents(input: unknown): string[] {
  const list = Array.isArray(input) ? input : typeof input === "string" ? input.split(",") : [];
  const cleaned = list.map((e) => String(e).trim()).filter(Boolean);
  return cleaned.length > 0 ? cleaned : ["*"];
}

type EndpointRow = { id: string; user_id: string; name: string; url: string; secret: string; events: string; enabled: number; created_at: number };

export function registerWebhookRoutes(app: App): void {
  const db = app.db;

  // The events a subscriber may ask for, published rather than retyped. Both clients read
  // this instead of carrying their own copy, which is how the form and the sentence came to
  // disagree with what the server actually emits.
  app.router.get("/api/webhooks/events", () => jsonResponse({ events: WEBHOOK_EVENTS }));
  app.router.get("/api/webhooks/tokens", (ctx) => {
    const user = requireUser(ctx.user);
    const rows = db.query<TokenRow & { folder_path: string }, [string]>(
      `SELECT t.*, d.path AS folder_path FROM webhook_tokens t JOIN folders d ON d.id = t.folder_id WHERE t.user_id = ? ORDER BY t.created_at DESC`,
    ).all(user.id);
    return jsonResponse({ tokens: rows.map(tokenJson) });
  });

  app.router.post("/api/webhooks/tokens", (ctx) => {
    const user = requireUser(ctx.user);
    return (async () => {
      const body = await readJsonBody<{ name?: string; path?: string; max_bytes?: number; expires_hours?: number }>(ctx.req);
      const folder = ensureFolder(app, user.id, normalisePath(body.path ?? "/bot-uploads"));
      const token = "whk_" + Buffer.from(crypto.getRandomValues(new Uint8Array(18))).toString("base64url");
      const id = uid();
      const expires = body.expires_hours && body.expires_hours > 0 ? now() + Math.round(body.expires_hours * 3600) : null;
      db.query("INSERT INTO webhook_tokens(id, user_id, name, token_hash, prefix, folder_id, max_bytes, expires_at, enabled, created_at) VALUES(?,?,?,?,?,?,?,?,?,?)")
        .run(id, user.id, (body.name ?? "bot upload").slice(0, 60), sha256Hex(token), token.slice(0, 10), folder.id, Math.max(0, Math.floor(body.max_bytes ?? 0)), expires, 1, now());
      const row = db.query<TokenRow & { folder_path: string }, [string]>(
        "SELECT t.*, d.path AS folder_path FROM webhook_tokens t JOIN folders d ON d.id = t.folder_id WHERE t.id = ?",
      ).get(id)!;
      return jsonResponse({ token: tokenJson(row), secret: token, note: "This is the only time the token is shown." }, { status: 201 });
    })();
  });

  app.router.patch("/api/webhooks/tokens/:id", (ctx) => {
    const user = requireUser(ctx.user);
    return (async () => {
      const body = await readJsonBody<{ enabled?: boolean; max_bytes?: number; expires_hours?: number; name?: string }>(ctx.req);
      const row = db.query<TokenRow, [string, string]>("SELECT * FROM webhook_tokens WHERE id = ? AND user_id = ?").get(ctx.params.id, user.id);
      if (!row) throw new HttpError(404, "not_found", "No such webhook token.");
      const enabled = body.enabled === undefined ? row.enabled : body.enabled ? 1 : 0;
      const maxBytes = body.max_bytes === undefined ? row.max_bytes : Math.max(0, Math.floor(body.max_bytes));
      const expires = body.expires_hours === undefined ? row.expires_at : body.expires_hours > 0 ? now() + Math.round(body.expires_hours * 3600) : null;
      const name = body.name ?? row.name;
      db.query("UPDATE webhook_tokens SET enabled = ?, max_bytes = ?, expires_at = ?, name = ? WHERE id = ?").run(enabled, maxBytes, expires, name.slice(0, 60), row.id);
      return jsonResponse({ ok: true });
    })();
  });

  app.router.delete("/api/webhooks/tokens/:id", (ctx) => {
    const user = requireUser(ctx.user);
    db.query("DELETE FROM webhook_tokens WHERE id = ? AND user_id = ?").run(ctx.params.id, user.id);
    return jsonResponse({ ok: true });
  });

  app.router.get("/api/webhooks/tokens/:id/log", (ctx) => {
    const user = requireUser(ctx.user);
    const rows = db.query<Record<string, unknown>, [string, string, number]>(
      "SELECT * FROM webhook_hits WHERE token_id = ? AND user_id = ? ORDER BY ts DESC LIMIT ?",
    ).all(ctx.params.id, user.id, 200);
    return jsonResponse({ hits: rows });
  });

  app.router.get("/api/webhooks/endpoints", (ctx) => {
    const user = requireUser(ctx.user);
    const rows = db.query<EndpointRow, [string]>("SELECT * FROM webhook_endpoints WHERE user_id = ? ORDER BY created_at DESC").all(user.id);
    return jsonResponse({ endpoints: rows.map(endpointJson) });
  });

  app.router.post("/api/webhooks/endpoints", (ctx) => {
    const user = requireUser(ctx.user);
    return (async () => {
      const body = await readJsonBody<{ name?: string; url?: string; events?: string[] | string }>(ctx.req);
      if (!body?.url) throw new HttpError(400, "bad_request", "Send { url, events }.");
      await assertSafeTarget(body.url, app.cfg.webhooks.allow_private_targets).catch((err) => {
        throw new HttpError(400, "unsafe_url", `That URL cannot be used: ${err.message}.`);
      });
      const secret = generateSecret();
      const id = uid();
      db.query("INSERT INTO webhook_endpoints(id, user_id, name, url, secret, events, enabled, created_at) VALUES(?,?,?,?,?,?,?,?)")
        .run(id, user.id, (body.name ?? "endpoint").slice(0, 60), body.url, secret, JSON.stringify(normaliseEvents(body.events)), 1, now());
      const row = db.query<EndpointRow, [string]>("SELECT * FROM webhook_endpoints WHERE id = ?").get(id)!;
      return jsonResponse({ endpoint: endpointJson(row), secret, note: "Store this secret; it signs every delivery." }, { status: 201 });
    })();
  });

  app.router.patch("/api/webhooks/endpoints/:id", (ctx) => {
    const user = requireUser(ctx.user);
    return (async () => {
      const body = await readJsonBody<{ enabled?: boolean; url?: string; events?: string[] | string; name?: string }>(ctx.req);
      const row = db.query<EndpointRow, [string, string]>("SELECT * FROM webhook_endpoints WHERE id = ? AND user_id = ?").get(ctx.params.id, user.id);
      if (!row) throw new HttpError(404, "not_found", "No such endpoint.");
      if (body.url) await assertSafeTarget(body.url, app.cfg.webhooks.allow_private_targets);
      db.query("UPDATE webhook_endpoints SET enabled = ?, url = ?, events = ?, name = ? WHERE id = ?").run(
        body.enabled === undefined ? row.enabled : body.enabled ? 1 : 0,
        body.url ?? row.url,
        body.events ? JSON.stringify(normaliseEvents(body.events)) : row.events,
        (body.name ?? row.name).slice(0, 60),
        row.id,
      );
      const updated = db.query<EndpointRow, [string]>("SELECT * FROM webhook_endpoints WHERE id = ?").get(row.id)!;
      return jsonResponse({ ok: true, endpoint: endpointJson(updated) });
    })();
  });

  app.router.delete("/api/webhooks/endpoints/:id", (ctx) => {
    const user = requireUser(ctx.user);
    db.query("DELETE FROM webhook_endpoints WHERE id = ? AND user_id = ?").run(ctx.params.id, user.id);
    return jsonResponse({ ok: true });
  });

  app.router.get("/api/webhooks/endpoints/:id/log", (ctx) => {
    const user = requireUser(ctx.user);
    const rows = db.query<Record<string, unknown>, [string, string, number]>(
      "SELECT id, event_id, type, state, attempts, last_status, last_error, next_at, created_at, updated_at, payload FROM webhook_deliveries WHERE endpoint_id = ? AND user_id = ? ORDER BY created_at DESC LIMIT ?",
    ).all(ctx.params.id, user.id, 200);
    return jsonResponse({
      deliveries: rows.map((r) => ({
        ...r, payload: parseJsonColumn<unknown>(String(r.payload), null, `webhook_deliveries.payload (${String(r.id)})`),
      })),
    });
  });

  app.router.post("/api/webhooks/endpoints/:id/test", (ctx) => {
    const user = requireUser(ctx.user);
    return (async () => {
      const ep = db.query<EndpointRow, [string, string]>("SELECT * FROM webhook_endpoints WHERE id = ? AND user_id = ?").get(ctx.params.id, user.id);
      if (!ep) throw new HttpError(404, "not_found", "No such endpoint.");
      const body = JSON.stringify({ type: "ping", timestamp: new Date().toISOString(), data: { ownerId: user.id, message: "KFiles test ping" } });
      const id = uid();
      const ts = now();
      let status = 0;
      let error: string | null = null;
      try {
        await assertSafeTarget(ep.url, app.cfg.webhooks.allow_private_targets);
        const res = await fetch(ep.url, {
          method: "POST",
          headers: { "content-type": "application/json", [ID_HEADER]: id, [TIMESTAMP_HEADER]: String(ts), [SIGNATURE_HEADER]: sign(id, ts, body, ep.secret) },
          body,
          signal: AbortSignal.timeout(app.cfg.webhooks.timeout_ms),
          redirect: "manual",
        });
        status = res.status;
        if (!res.ok) error = `HTTP ${res.status}`;
      } catch (err) {
        error = err instanceof Error ? err.message : String(err);
      }
      db.query(
        "INSERT INTO webhook_deliveries(id, endpoint_id, user_id, event_id, type, payload, state, attempts, next_at, last_status, last_error, created_at, updated_at) VALUES(?,?,?,?,?,?,?,?,?,?,?,?,?)",
      ).run(uid(), ep.id, user.id, id, "ping", body, status >= 200 && status < 300 ? "delivered" : "dead", 1, now(), status, error, now(), now());
      return jsonResponse({ ok: status >= 200 && status < 300, status, error });
    })();
  });

  // The spec's API sketch names one log route for both kinds of webhook; it answers
  // for a token id or an endpoint id.
  app.router.get("/api/webhooks/:id/log", (ctx) => {
    const user = requireUser(ctx.user);
    const hits = db.query<Record<string, unknown>, [string, string, number]>("SELECT * FROM webhook_hits WHERE token_id = ? AND user_id = ? ORDER BY ts DESC LIMIT ?").all(ctx.params.id, user.id, 200);
    const deliveries = db.query<Record<string, unknown>, [string, string, number]>(
      "SELECT id, event_id, type, state, attempts, last_status, last_error, created_at, updated_at FROM webhook_deliveries WHERE endpoint_id = ? AND user_id = ? ORDER BY created_at DESC LIMIT ?",
    ).all(ctx.params.id, user.id, 200);
    if (!hits.length && !deliveries.length) {
      const token = db.query<{ id: string }, [string, string]>("SELECT id FROM webhook_tokens WHERE id = ? AND user_id = ?").get(ctx.params.id, user.id);
      const ep = db.query<{ id: string }, [string, string]>("SELECT id FROM webhook_endpoints WHERE id = ? AND user_id = ?").get(ctx.params.id, user.id);
      if (!token && !ep) throw new HttpError(404, "not_found", "No such webhook.");
    }
    return jsonResponse({ hits, deliveries });
  });

  // ---- Inbound bot upload ----
  app.router.post("/hook/:token", (ctx) => inbound(ctx), { public: true });
  app.router.put("/hook/:token", (ctx) => inbound(ctx), { public: true });

  function inbound(ctx: Ctx): Response | Promise<Response> {
    return (async () => {
      const tokenHash = sha256Hex(ctx.params.token);
      const token = db.query<TokenRow & { folder_path: string }, [string]>(
        "SELECT t.*, d.path AS folder_path FROM webhook_tokens t JOIN folders d ON d.id = t.folder_id WHERE t.token_hash = ?",
      ).get(tokenHash);
      const ip = ctx.req.headers.get("x-forwarded-for")?.split(",")[0]?.trim() ?? "127.0.0.1";
      const log = (result: string, status: number, extra: { bytes?: number; filename?: string; path?: string; dedup?: boolean; fileId?: string; detail?: string } = {}) => {
        db.query("INSERT INTO webhook_hits(id, token_id, user_id, ts, ip, bytes, filename, path, result, status, dedup, file_id, detail) VALUES(?,?,?,?,?,?,?,?,?,?,?,?,?)")
          .run(uid(), token?.id ?? "unknown", token?.user_id ?? "", now(), ip, extra.bytes ?? 0, extra.filename ?? null, extra.path ?? null, result, status, extra.dedup ? 1 : 0, extra.fileId ?? null, extra.detail ?? null);
      };
      if (!token) { log("unknown_token", 404); return errorResponse(404, "unknown_token", "No such webhook token."); }
      if (!token.enabled) { log("disabled", 403); return errorResponse(403, "disabled", "This webhook token is disabled."); }
      if (token.expires_at && token.expires_at < now()) { log("expired", 403); return errorResponse(403, "expired", "This webhook token has expired."); }
      db.query("UPDATE webhook_tokens SET last_used_at = ? WHERE id = ?").run(now(), token.id);

      const wanted = normalisePath(ctx.url.searchParams.get("path") ?? token.folder_path);
      if (wanted !== token.folder_path && !wanted.startsWith(token.folder_path === "/" ? "/" : token.folder_path + "/")) {
        log("out_of_scope", 403, { path: wanted });
        return errorResponse(403, "out_of_scope", `This token may only write inside ${token.folder_path}.`);
      }
      const folder = ensureFolder(app, token.user_id, wanted);
      const cap = Math.min(token.max_bytes > 0 ? token.max_bytes : Infinity, app.cfg.webhooks.max_body_bytes);
      const declared = Number(ctx.req.headers.get("content-length") ?? 0);
      if (declared > 0 && declared > cap) {
        log("too_large", 413, { bytes: declared, path: wanted });
        return errorResponse(413, "too_large", `That upload is over the ${cap} byte limit for this token.`);
      }

      const nameHeader = ctx.url.searchParams.get("name") ?? ctx.req.headers.get("x-filename");
      let name = safeName(nameHeader ?? `upload-${Date.now()}.bin`);
      const tmp = join(app.dirs.tmp, `hook-${uid()}`);
      mkdirSync(app.dirs.tmp, { recursive: true });
      const hasher = newHasher();
      let bytes = 0;

      const contentType = ctx.req.headers.get("content-type") ?? "";
      if (contentType.startsWith("multipart/form-data")) {
        const form = await ctx.req.formData();
        const entry = [...form.values()].find((v) => typeof v === "object" && v !== null && "stream" in (v as any)) as File | undefined;
        if (!entry) { log("bad_request", 400); return errorResponse(400, "bad_request", "No file part in the form."); }
        // A bot that posts a form sends the filename with the part; use it unless the
        // query or the header names the file explicitly.
        if (!nameHeader && (entry as File).name) name = safeName((entry as File).name);
        const writer = Bun.file(tmp).writer();
        for await (const chunk of (entry as File).stream() as unknown as AsyncIterable<Uint8Array>) {
          bytes += chunk.length;
          if (bytes > cap) { await writer.end(); rmSync(tmp, { force: true }); log("too_large", 413, { bytes, filename: name, path: wanted }); return errorResponse(413, "too_large", "Over the size limit."); }
          hasher.update(chunk);
          await writer.write(chunk);
        }
        await writer.end();
      } else {
        if (!ctx.req.body) { log("bad_request", 400); return errorResponse(400, "bad_request", "Empty body."); }
        const writer = Bun.file(tmp).writer();
        try {
          for await (const chunk of ctx.req.body as unknown as AsyncIterable<Uint8Array>) {
            bytes += chunk.length;
            if (bytes > cap) { await writer.end(); rmSync(tmp, { force: true }); log("too_large", 413, { bytes, filename: name, path: wanted }); return errorResponse(413, "too_large", "Over the size limit."); }
            hasher.update(chunk);
            await writer.write(chunk);
          }
          await writer.end();
        } catch (err) {
          rmSync(tmp, { force: true });
          throw err;
        }
      }

      const result = await ingestFile(app, { userId: token.user_id, folder, name, tmpPath: tmp, sha256: hasher.digestHex(), size: bytes, source: "webhook" });
      log("ok", 201, { bytes, filename: name, path: wanted, dedup: result.deduped, fileId: result.file.id });
      return jsonResponse({ ok: true, file: fileJson(result.file, folder.path), deduped: result.deduped, saved_bytes: result.savedBytes, name: result.name }, { status: 201 });
    })();
  }
}

function tokenJson(row: TokenRow & { folder_path?: string }) {
  return {
    id: row.id, name: row.name, prefix: row.prefix, folder_id: row.folder_id, path: row.folder_path ?? null,
    max_bytes: row.max_bytes, expires_at: row.expires_at, enabled: !!row.enabled, created_at: row.created_at, last_used_at: row.last_used_at,
    curl: `curl -X POST "$KFILES_URL/hook/<token>${row.folder_path && row.folder_path !== "/" ? `?path=${encodeURIComponent(row.folder_path)}` : ""}" -H "X-Filename: report.pdf" --data-binary @report.pdf`,
  };
}

function endpointJson(row: EndpointRow) {
  const events = parseJsonColumn<string[]>(row.events, ["*"], `webhook_endpoints.events (${row.id})`);
  return { id: row.id, name: row.name, url: row.url, events: normaliseEvents(events), enabled: !!row.enabled, created_at: row.created_at };
}
