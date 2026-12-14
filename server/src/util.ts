// Small shared helpers: ids, mime, names, time, sizes, hashing.
import { extname } from "node:path";

export const now = () => Math.floor(Date.now() / 1000);
export const uid = () => Bun.randomUUIDv7();

export function sha256Hex(data: Uint8Array | string): string {
  return new Bun.CryptoHasher("sha256").update(data).digest("hex");
}

export function newHasher() {
  const h = new Bun.CryptoHasher("sha256");
  return { update(c: Uint8Array) { h.update(c); }, digestHex() { return h.digest("hex"); } };
}

const MIME: Record<string, string> = {
  ".txt": "text/plain; charset=utf-8", ".md": "text/markdown; charset=utf-8", ".json": "application/json",
  ".csv": "text/csv; charset=utf-8", ".html": "text/html; charset=utf-8", ".css": "text/css; charset=utf-8",
  ".js": "text/javascript; charset=utf-8", ".ts": "text/plain; charset=utf-8", ".log": "text/plain; charset=utf-8",
  ".png": "image/png", ".jpg": "image/jpeg", ".jpeg": "image/jpeg", ".gif": "image/gif", ".webp": "image/webp",
  ".avif": "image/avif", ".svg": "image/svg+xml", ".heic": "image/heic", ".bmp": "image/bmp",
  ".mp4": "video/mp4", ".webm": "video/webm", ".mov": "video/quicktime", ".mkv": "video/x-matroska",
  ".mp3": "audio/mpeg", ".m4a": "audio/mp4", ".ogg": "audio/ogg", ".opus": "audio/opus", ".wav": "audio/wav", ".flac": "audio/flac",
  ".pdf": "application/pdf", ".zip": "application/zip", ".gz": "application/gzip", ".tar": "application/x-tar",
  ".apk": "application/vnd.android.package-archive", ".jar": "application/java-archive", ".wasm": "application/wasm",
  ".docx": "application/vnd.openxmlformats-officedocument.wordprocessingml.document",
  ".xlsx": "application/vnd.openxmlformats-officedocument.spreadsheetml.sheet",
  ".pptx": "application/vnd.openxmlformats-officedocument.presentationml.presentation",
};

export function mimeFor(name: string, fallback = "application/octet-stream"): string {
  return MIME[extname(name).toLowerCase()] ?? fallback;
}

export function isTextMime(mime: string): boolean {
  return mime.startsWith("text/") || mime === "application/json" || mime === "image/svg+xml";
}
export function isImageMime(mime: string): boolean { return mime.startsWith("image/"); }
export function isVideoMime(mime: string): boolean { return mime.startsWith("video/"); }

/** Keep a display name safe for the filesystem tree and URLs. */
export function safeName(raw: string): string {
  let name = (raw ?? "").replace(/[\u0000-\u001f\u007f]/g, "").replace(/[/\\]/g, "-").trim();
  name = name.replace(/^\.+$/, "").slice(0, 200);
  if (!name) throw new Error("invalid name");
  return name;
}

/** Normalise a folder path: leading slash, no trailing slash, no "." or "..". */
export function normalisePath(raw: string | null | undefined): string {
  const parts = (raw ?? "").split("/").filter((p) => p !== "" && p !== ".");
  if (parts.some((p) => p === "..")) throw new Error("invalid path");
  return "/" + parts.join("/");
}

export function formatBytes(n: number): string {
  if (n < 1024) return `${n} B`;
  const units = ["KB", "MB", "GB", "TB", "PB"];
  let v = n / 1024, i = 0;
  while (v >= 1024 && i < units.length - 1) { v /= 1024; i++; }
  return `${v.toFixed(v < 10 ? 1 : 0)} ${units[i]}`;
}

/** A count that reads as a sentence: "1 chunk", "3 chunks". The web client has the same
 *  helper; a server sentence that says "chunk(s)" is a form field talking to a person. */
export function countOf(n: number, one: string, many?: string): string {
  return `${n} ${n === 1 ? one : many ?? `${one}s`}`;
}

export function csvEscape(v: unknown): string {
  let s = v === null || v === undefined ? "" : String(v);
  // A cell a spreadsheet would run as a formula. Every value here is something a person or a
  // bot put in a name, and a file called =HYPERLINK("http://example.test","open").pdf becomes
  // a live formula in the export the moment someone opens it in Excel. The apostrophe is the
  // standard neutraliser and it stays visible in the cell.
  if (/^[=+\-@\t\r]/.test(s)) s = `'${s}`;
  return /[",\n\r]/.test(s) ? `"${s.replace(/"/g, '""')}"` : s;
}

/**
 * Read a JSON column the server wrote itself. A row that cannot be parsed is reported
 * with the record it came from and takes the caller's fallback: one corrupt row is not
 * a reason to answer 500 for the whole list it sits in.
 */
export function parseJsonColumn<T>(raw: string | null | undefined, fallback: T, where: string): T {
  if (raw === null || raw === undefined || raw === "") return fallback;
  try {
    return JSON.parse(raw) as T;
  } catch (err) {
    console.warn(`[kfiles] unreadable json in ${where}; using the fallback`, err);
    return fallback;
  }
}

/**
 * Rows to CSV. [columns] lets an empty table still say what it would have held: an
 * export with no shares used to write a zero-byte file, which a reader cannot tell
 * apart from a broken one.
 */
export function toCsv(rows: Record<string, unknown>[], columns?: string[]): string {
  const cols = columns ?? (rows.length === 0 ? [] : Object.keys(rows[0]));
  if (cols.length === 0) return "";
  const lines = [cols.join(",")];
  for (const r of rows) lines.push(cols.map((c) => csvEscape(r[c])).join(","));
  return lines.join("\n") + "\n";
}

export function jsonResponse(data: unknown, init: ResponseInit = {}): Response {
  const headers = new Headers(init.headers);
  headers.set("content-type", "application/json; charset=utf-8");
  headers.set("cache-control", "no-store");
  return new Response(JSON.stringify(data), { ...init, headers });
}

export function errorResponse(status: number, code: string, message: string, extra: Record<string, unknown> = {}): Response {
  return jsonResponse({ error: code, message, ...extra }, { status });
}

export function clientIp(req: Request): string {
  return req.headers.get("x-forwarded-for")?.split(",")[0]?.trim() || req.headers.get("x-real-ip") || "127.0.0.1";
}

export function constantTimeEqual(a: string, b: string): boolean {
  const ab = new TextEncoder().encode(a), bb = new TextEncoder().encode(b);
  if (ab.length !== bb.length) return false;
  let diff = 0;
  for (let i = 0; i < ab.length; i++) diff |= ab[i] ^ bb[i];
  return diff === 0;
}
