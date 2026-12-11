// Owner account, cookie sessions, API tokens. Single owner first; user_id columns are ready for multi-user.
import type { DB } from "../db.ts";
import { getSetting, setSetting } from "../db.ts";
import type { Config } from "../config.ts";
import type { User } from "../types.ts";
import { constantTimeEqual, now, sha256Hex, uid } from "../util.ts";
import { chmodSync, writeFileSync } from "node:fs";

const SESSION_COOKIE = "kf_session";
const TOKEN_PREFIX = "kf_";

export async function ensureOwner(db: DB, cfg: Config, dataDir: string): Promise<User> {
  const existing = db.query<{ id: string; username: string; is_owner: number }, []>("SELECT id, username, is_owner FROM users LIMIT 1").get();
  if (existing) return existing;
  let password = cfg.auth.password || process.env.KFILES_PASSWORD || "";
  let generated = false;
  if (!password) {
    password = Buffer.from(crypto.getRandomValues(new Uint8Array(12))).toString("base64url");
    generated = true;
  }
  const id = uid();
  const hash = await Bun.password.hash(password, { algorithm: "argon2id", memoryCost: 19456, timeCost: 2 });
  db.query("INSERT INTO users(id, username, password_hash, is_owner, created_at) VALUES(?,?,?,?,?)").run(id, "owner", hash, 1, now());
  if (generated) {
    const path = `${dataDir}/INITIAL_PASSWORD`;
    writeFileSync(path, `${password}\n`, { mode: 0o600 });
    try { chmodSync(path, 0o600); } catch {}
    console.log(`[kfiles] owner account created. Initial password written to ${path}`);
  }
  return { id, username: "owner", is_owner: 1 };
}

export async function verifyPassword(db: DB, username: string, password: string): Promise<User | null> {
  const row = db.query<{ id: string; username: string; password_hash: string; is_owner: number }, [string]>(
    "SELECT id, username, password_hash, is_owner FROM users WHERE username = ?",
  ).get(username);
  if (!row) return null;
  const ok = await Bun.password.verify(password, row.password_hash);
  return ok ? { id: row.id, username: row.username, is_owner: row.is_owner } : null;
}

export function createSession(db: DB, userId: string, userAgent: string | null, days: number): string {
  const id = crypto.randomUUID().replace(/-/g, "") + crypto.randomUUID().replace(/-/g, "");
  const t = now();
  db.query("INSERT INTO sessions(id, user_id, created_at, expires_at, user_agent) VALUES(?,?,?,?,?)")
    .run(id, userId, t, t + days * 86400, userAgent);
  return id;
}

export function sessionCookie(sessionId: string, days: number, secure: boolean): string {
  return `${SESSION_COOKIE}=${sessionId}; Path=/; HttpOnly; SameSite=Lax; Max-Age=${days * 86400}${secure ? "; Secure" : ""}`;
}

export function clearCookie(secure: boolean): string {
  return `${SESSION_COOKIE}=; Path=/; HttpOnly; SameSite=Lax; Max-Age=0${secure ? "; Secure" : ""}`;
}

export function readCookie(req: Request, name: string): string | null {
  const raw = req.headers.get("cookie");
  if (!raw) return null;
  for (const part of raw.split(";")) {
    const [k, ...v] = part.trim().split("=");
    if (k === name) return v.join("=");
  }
  return null;
}

export function newApiToken(db: DB, userId: string, name: string): { id: string; token: string } {
  const secret = Buffer.from(crypto.getRandomValues(new Uint8Array(24))).toString("base64url");
  const token = `${TOKEN_PREFIX}${secret}`;
  const id = uid();
  db.query("INSERT INTO api_tokens(id, user_id, name, token_hash, created_at) VALUES(?,?,?,?,?)")
    .run(id, userId, name, sha256Hex(token), now());
  return { id, token };
}

/** Resolve the caller from a session cookie or a bearer token. */
export function authenticate(db: DB, req: Request): { user: User; kind: "session" | "token" } | null {
  const auth = req.headers.get("authorization");
  if (auth?.startsWith("Bearer ")) {
    const token = auth.slice(7).trim();
    const hash = sha256Hex(token);
    const row = db.query<{ id: string; user_id: string; revoked_at: number | null }, [string]>(
      "SELECT id, user_id, revoked_at FROM api_tokens WHERE token_hash = ?",
    ).get(hash);
    if (row && !row.revoked_at) {
      const user = db.query<{ id: string; username: string; is_owner: number }, [string]>(
        "SELECT id, username, is_owner FROM users WHERE id = ?",
      ).get(row.user_id);
      if (user) {
        db.query("UPDATE api_tokens SET last_used_at = ? WHERE id = ?").run(now(), row.id);
        return { user, kind: "token" };
      }
    }
    return null;
  }
  const sid = readCookie(req, SESSION_COOKIE);
  if (!sid) return null;
  const row = db.query<{ user_id: string; expires_at: number }, [string]>("SELECT user_id, expires_at FROM sessions WHERE id = ?").get(sid);
  if (!row || row.expires_at < now()) return null;
  const user = db.query<{ id: string; username: string; is_owner: number }, [string]>(
    "SELECT id, username, is_owner FROM users WHERE id = ?",
  ).get(row.user_id);
  return user ? { user, kind: "session" } : null;
}

export function requireUser(user: User | undefined): User {
  if (!user) throw new HttpError(401, "unauthorized", "Sign in first.");
  return user;
}

export class HttpError extends Error {
  constructor(public status: number, public code: string, message: string, public extra: Record<string, unknown> = {}) {
    super(message);
  }
}

/** Tiny in-memory login throttle: 8 failures per IP per 10 minutes. */
const failures = new Map<string, { count: number; until: number }>();

export function noteLoginFailure(ip: string): void {
  const cur = failures.get(ip);
  const t = Date.now();
  if (!cur || cur.until < t) failures.set(ip, { count: 1, until: t + 600_000 });
  else cur.count++;
}

export function loginBlocked(ip: string): boolean {
  const cur = failures.get(ip);
  return !!cur && cur.count >= 8 && cur.until > Date.now();
}

export function settingOr(db: DB, key: string, fallback: string): string {
  return getSetting(db, key) ?? fallback;
}
export { setSetting, getSetting, constantTimeEqual };
