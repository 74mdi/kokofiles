// Standard Webhooks signing: HMAC-SHA256 over "{id}.{timestamp}.{raw body}" with a whsec_ secret.

export const SIGNATURE_HEADER = "webhook-signature";
export const ID_HEADER = "webhook-id";
export const TIMESTAMP_HEADER = "webhook-timestamp";

export function generateSecret(): string {
  return "whsec_" + Buffer.from(crypto.getRandomValues(new Uint8Array(24))).toString("base64");
}

function keyBytes(secret: string): Buffer {
  const raw = secret.startsWith("whsec_") ? secret.slice("whsec_".length) : secret;
  return Buffer.from(raw, "base64");
}

export function sign(id: string, timestamp: number, body: string, secret: string): string {
  const hasher = new Bun.CryptoHasher("sha256", keyBytes(secret));
  hasher.update(`${id}.${timestamp}.${body}`);
  return `v1,${hasher.digest("base64")}`;
}

function timingSafeEqualStr(a: string, b: string): boolean {
  if (a.length !== b.length) return false;
  let diff = 0;
  for (let i = 0; i < a.length; i++) diff |= a.charCodeAt(i) ^ b.charCodeAt(i);
  return diff === 0;
}

/** Constant-time verification with a replay window, the same code docs/WEBHOOKS.md hands to bot authors. */
export function verify(opts: { id: string; timestamp: string | number; body: string; secret: string; signature: string; toleranceSeconds?: number }): boolean {
  const ts = Number(opts.timestamp);
  if (!Number.isFinite(ts)) return false;
  const tolerance = opts.toleranceSeconds ?? 300;
  if (Math.abs(Math.floor(Date.now() / 1000) - ts) > tolerance) return false;
  const expected = sign(opts.id, ts, opts.body, opts.secret);
  const given = opts.signature.split(" ").map((s) => s.trim());
  for (const sig of given) {
    if (timingSafeEqualStr(sig, expected)) return true;
  }
  return false;
}
