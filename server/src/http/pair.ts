// Phone pairing: one-time code + QR, device registration with a device API token.
import type { App, Ctx } from "../types.ts";
import { readJsonBody } from "./common.ts";
import { getJsonSetting, setJsonSetting } from "../db.ts";
import { HttpError, newApiToken, requireUser } from "./auth.ts";
import { errorResponse, jsonResponse, now } from "../util.ts";

type ServerKey = { public_raw_b64: string; private_pem: string };

/** The server's identity as the other clients show it. Nothing in this repository imports it:
 *  the phone draws it under the pairing code and the desktop client puts it on screen for a
 *  person to compare with what the phone says, both in their own languages, against the
 *  `fingerprint` field these endpoints return. It stays exported because it is the one place
 *  that name is derived, and a reader following docs/API.md here should find a name, not a
 *  one-line expression inlined at three call sites. */
export async function serverFingerprint(app: App): Promise<string> { return (await serverKey(app)).fingerprint; }

async function serverKey(app: App): Promise<{ publicRaw: string; fingerprint: string }> {
  let key = getJsonSetting<ServerKey | null>(app.db, "server_key", null);
  if (!key) {
    const { generateKeyPairSync } = await import("node:crypto");
    const { publicKey, privateKey } = generateKeyPairSync("ed25519");
    const raw = publicKey.export({ type: "spki", format: "der" }).subarray(-32);
    key = { public_raw_b64: raw.toString("base64"), private_pem: privateKey.export({ type: "pkcs8", format: "pem" }).toString() };
    setJsonSetting(app.db, "server_key", key);
  }
  const raw = Buffer.from(key.public_raw_b64, "base64");
  const fp = new Bun.CryptoHasher("sha256").update(raw).digest("hex").slice(0, 32).match(/.{4}/g)!.join(":");
  return { publicRaw: key.public_raw_b64, fingerprint: fp };
}


export function registerPairRoutes(app: App): void {
  const db = app.db;

  app.router.post("/api/pair/qr", (ctx) => {
    const user = requireUser(ctx.user);
    return (async () => {
      const code = Buffer.from(crypto.getRandomValues(new Uint8Array(5))).toString("hex").toUpperCase();
      const expires = now() + 300;
      db.query("INSERT INTO pair_codes(code, user_id, created_at, expires_at) VALUES(?,?,?,?)").run(code, user.id, now(), expires);
      const { fingerprint } = await serverKey(app);
      const base = app.cfg.server.public_url || `http://${ctx.req.headers.get("host") ?? `127.0.0.1:${app.cfg.server.port}`}`;
      const payload = JSON.stringify({ v: 1, url: base, code, fp: fingerprint });
      const QRCode = (await import("qrcode")).default;
      const svg = await QRCode.toString(payload, { type: "svg", margin: 1, width: 240, color: { dark: "#111113", light: "#FFFFFF" } });
      return jsonResponse({ code, payload, svg, expires_at: expires, fingerprint, url: base });
    })();
  });

  app.router.post("/api/pair/claim", (ctx) => {
    return (async () => {
      const body = await readJsonBody<{ code?: string; name?: string; platform?: string; pubkey?: string }>(ctx.req);
      if (!body?.code) throw new HttpError(400, "bad_request", "Send { code, name }.");
      const row = db.query<{ code: string; user_id: string; expires_at: number; claimed_at: number | null }, [string]>(
        "SELECT * FROM pair_codes WHERE code = ?",
      ).get(body.code.trim().toUpperCase());
      if (!row) return errorResponse(404, "bad_code", "That pairing code is not valid.");
      if (row.claimed_at) return errorResponse(409, "already_claimed", "That code has already been used. Generate a new one.");
      if (row.expires_at < now()) return errorResponse(410, "expired", "That code expired. Generate a new one.");
      const deviceId = crypto.randomUUID();
      const name = (body.name ?? "Android device").slice(0, 80);
      const token = newApiToken(db, row.user_id, `device: ${name}`);
      // The platform is what the client said, and "unknown" when it said nothing. It used to
      // be `body.platform ?? "android"`, which is why every device in the list read Android:
      // the app sent no platform field at all (kotlinx.serialization omits a value equal to its
      // default) and the server filled the gap with a guess. A missing field is not an error,
      // because installs that predate the field must still pair; it is simply not a fact.
      const platform = (body.platform ?? "").trim().toLowerCase().slice(0, 20) || "unknown";
      db.query("INSERT INTO devices(id, user_id, name, platform, pubkey, token_id, created_at, last_seen_at) VALUES(?,?,?,?,?,?,?,?)")
        .run(deviceId, row.user_id, name, platform, body.pubkey ?? null, token.id, now(), now());
      db.query("UPDATE pair_codes SET claimed_at = ?, device_id = ? WHERE code = ?").run(now(), deviceId, row.code);
      return jsonResponse({
        ok: true, device_id: deviceId, token: token.token,
        server: { url: app.cfg.server.public_url || `http://${ctx.req.headers.get("host") ?? "127.0.0.1"}`, fingerprint: (await serverKey(app)).fingerprint },
      }, { status: 201 });
    })();
  }, { public: true });

  app.router.get("/api/devices", (ctx) => {
    const user = requireUser(ctx.user);
    return (async () => {
      const rows = db.query<{ id: string; name: string; platform: string; created_at: number; last_seen_at: number | null; revoked_at: number | null }, [string]>(
        "SELECT id, name, platform, created_at, last_seen_at, revoked_at FROM devices WHERE user_id = ? ORDER BY created_at DESC",
      ).all(user.id);
      return jsonResponse({ devices: rows, fingerprint: (await serverKey(app)).fingerprint });
    })();
  });

  app.router.patch("/api/devices/:id", (ctx) => {
    const user = requireUser(ctx.user);
    return (async () => {
      const body = await readJsonBody<{ seen?: boolean; name?: string }>(ctx.req);
      if (body.seen) db.query("UPDATE devices SET last_seen_at = ? WHERE id = ? AND user_id = ?").run(now(), ctx.params.id, user.id);
      if (body.name) db.query("UPDATE devices SET name = ? WHERE id = ? AND user_id = ?").run(body.name.slice(0, 80), ctx.params.id, user.id);
      return jsonResponse({ ok: true });
    })();
  });

  app.router.delete("/api/devices/:id", (ctx) => {
    const user = requireUser(ctx.user);
    const dev = db.query<{ token_id: string | null }, [string, string]>("SELECT token_id FROM devices WHERE id = ? AND user_id = ?").get(ctx.params.id, user.id);
    if (dev?.token_id) db.query("UPDATE api_tokens SET revoked_at = ? WHERE id = ?").run(now(), dev.token_id);
    db.query("UPDATE devices SET revoked_at = ? WHERE id = ? AND user_id = ?").run(now(), ctx.params.id, user.id);
    return jsonResponse({ ok: true });
  });
}
