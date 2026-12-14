// Outbound webhook delivery: 15 s timeout, retries only on transient failures, backoff with jitter, dead-letter.
import type { App } from "../types.ts";
import { now, uid } from "../util.ts";
import { ID_HEADER, SIGNATURE_HEADER, TIMESTAMP_HEADER, sign } from "./sign.ts";

export type WebhookPayload = { type: string; timestamp: string; data: Record<string, unknown> };

const PRIVATE_V4 = [
  /^10\./, /^127\./, /^169\.254\./, /^192\.168\./, /^172\.(1[6-9]|2\d|3[01])\./, /^0\./, /^100\.(6[4-9]|[7-9]\d|1[01]\d|12[0-7])\./,
];

export async function assertSafeTarget(url: string, allowPrivate: boolean): Promise<void> {
  let parsed: URL;
  try { parsed = new URL(url); } catch { throw new Error("not a valid URL"); }
  if (parsed.protocol !== "https:" && parsed.protocol !== "http:") throw new Error("only http and https are allowed");
  if (allowPrivate) return;
  const host = parsed.hostname.replace(/^\[|\]$/g, "");
  if (host === "localhost" || host.endsWith(".localhost") || host.endsWith(".internal")) throw new Error("private host blocked");
  if (/^[\d.]+$/.test(host) && (PRIVATE_V4.some((re) => re.test(host)) || host === "0.0.0.0")) throw new Error("private address blocked");
  if (host.includes(":")) {
    if (host === "::1" || host.startsWith("fc") || host.startsWith("fd") || host.startsWith("fe80")) throw new Error("private address blocked");
  }
  // A resolver that never answers must not hold the delivery job open: every delivery
  // resolves its target first, and the job runs on a timer.
  const { lookup } = await import("node:dns/promises");
  // The rejection timer is the deadline, and it is unref'd so a pending delivery cannot
  // hold the process open. A second empty timer used to sit here and be cleared in a
  // finally, which did nothing at all.
  let deadline: ReturnType<typeof setTimeout> | undefined;
  const addrs = await Promise.race([
    lookup(host, { all: true }).catch(() => [] as { address: string; family: number }[]),
    new Promise<never>((_, reject) => {
      deadline = setTimeout(() => reject(new Error("the host did not resolve in 5 s")), 5000);
      deadline.unref?.();
    }),
  ]).finally(() => clearTimeout(deadline));
  for (const a of addrs) {
    if (a.family === 4 && PRIVATE_V4.some((re) => re.test(a.address))) throw new Error("host resolves to a private address");
    if (a.family === 6 && (a.address === "::1" || a.address.startsWith("fc") || a.address.startsWith("fd") || a.address.startsWith("fe80"))) throw new Error("host resolves to a private address");
  }
}

export function enqueueEvent(app: App, type: string, payload: WebhookPayload): void {
  const ownerId = (payload.data?.ownerId as string) ?? "";
  const endpoints = app.db.query<{ id: string; events: string; enabled: number }, [string]>(
    "SELECT id, events, enabled FROM webhook_endpoints WHERE user_id = ? AND enabled = 1",
  ).all(ownerId);
  const t = now();
  for (const ep of endpoints) {
    let events: string[] = [];
    try { events = JSON.parse(ep.events) as string[]; } catch { events = ["*"]; }
    if (!events.includes("*") && !events.includes(type)) continue;
    app.db.query(
      "INSERT INTO webhook_deliveries(id, endpoint_id, user_id, event_id, type, payload, state, attempts, next_at, created_at, updated_at) VALUES(?,?,?,?,?,?,?,?,?,?,?)",
    ).run(uid(), ep.id, ownerId, uid(), type, JSON.stringify(payload), "pending", 0, t, t, t);
  }
}

export function backoffMs(attempt: number): number {
  const base = Math.min(60_000, 1000 * 2 ** attempt);
  return base + Math.floor(Math.random() * 250);
}

export async function deliverDue(app: App, limit = 10): Promise<number> {
  const due = app.db.query<{ id: string; endpoint_id: string; event_id: string; type: string; payload: string; attempts: number }, [number, number]>(
    "SELECT id, endpoint_id, event_id, type, payload, attempts FROM webhook_deliveries WHERE state = 'pending' AND next_at <= ? ORDER BY next_at LIMIT ?",
  ).all(now(), limit);
  let delivered = 0;
  for (const row of due) {
    const ep = app.db.query<{ url: string; secret: string; enabled: number }, [string]>("SELECT url, secret, enabled FROM webhook_endpoints WHERE id = ?").get(row.endpoint_id);
    if (!ep || !ep.enabled) {
      app.db.query("UPDATE webhook_deliveries SET state = 'dead', last_error = ?, updated_at = ? WHERE id = ?").run("endpoint removed or disabled", now(), row.id);
      continue;
    }
    const body = row.payload;
    const id = row.event_id;
    const ts = now();
    let status = 0;
    let error: string | null = null;
    try {
      await assertSafeTarget(ep.url, app.cfg.webhooks.allow_private_targets);
      const res = await fetch(ep.url, {
        method: "POST",
        headers: {
          "content-type": "application/json",
          "user-agent": "KFiles-Webhooks/1",
          [ID_HEADER]: id,
          [TIMESTAMP_HEADER]: String(ts),
          [SIGNATURE_HEADER]: sign(id, ts, body, ep.secret),
        },
        body,
        signal: AbortSignal.timeout(app.cfg.webhooks.timeout_ms),
        redirect: "manual",
      });
      status = res.status;
      if (!res.ok) error = `HTTP ${res.status}`;
    } catch (err) {
      error = err instanceof Error ? err.message : String(err);
      status = 0;
    }
    const attempts = row.attempts + 1;
    if (status >= 200 && status < 300) {
      app.db.query("UPDATE webhook_deliveries SET state = 'delivered', attempts = ?, last_status = ?, last_error = NULL, updated_at = ? WHERE id = ?")
        .run(attempts, status, now(), row.id);
      delivered++;
      continue;
    }
    const transient = status === 0 || status === 429 || status >= 500;
    const retryable = transient && attempts < app.cfg.webhooks.retry_attempts;
    app.db.query("UPDATE webhook_deliveries SET state = ?, attempts = ?, last_status = ?, last_error = ?, next_at = ?, updated_at = ? WHERE id = ?")
      .run(retryable ? "pending" : "dead", attempts, status, error, now() + Math.floor(backoffMs(attempts) / 1000) + 1, now(), row.id);
  }
  return delivered;
}
