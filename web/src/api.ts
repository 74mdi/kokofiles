// Typed wrapper over the KFiles API. One place that knows about errors and auth.
export class ApiError extends Error {
  constructor(public status: number, public code: string, message: string, public body: any = null) {
    super(message);
  }
}

export type FileRow = {
  id: string;
  name: string;
  size: number;
  mime: string;
  sha256: string;
  tags: string[];
  thumb: boolean;
  path: string;
  created_at: number;
  updated_at: number;
};

export type FolderRow = { id: string; name: string; path: string; created_at: number; updated_at: number };

export type Listing = {
  path: string;
  folder: FolderRow;
  breadcrumbs: { name: string; path: string }[];
  folders: FolderRow[];
  files: FileRow[];
  // What the folder actually holds, which is not always what fits in the page.
  total_files: number;
  total_folders: number;
};

export type Settings = {
  /** Any design id the server knows: the list is the server s, not this file s. */
  design: string;
  theme: "light" | "dark" | "system";
  scale: "zinc" | "stone" | "neutral" | "slate";
  accent: string;
  density: "comfortable" | "compact";
  reduced_motion: "auto" | "reduce";
  auto_clean_days: number;
};

let onUnauthorized: (() => void) | null = null;
export function setUnauthorizedHandler(fn: () => void) {
  onUnauthorized = fn;
}

/** Long enough for a slow phone, short enough that a dead server is a message and not a
 *  wait with no end. Uploads and the assemble step ask for their own budget. */
const DEFAULT_TIMEOUT_MS = 30_000;

export async function request<T>(path: string, init: RequestInit & { timeoutMs?: number; skipUnauthorized?: boolean } = {}): Promise<T> {
  const headers = new Headers(init.headers);
  if (init.body && typeof init.body === "string" && !headers.has("content-type")) {
    headers.set("content-type", "application/json");
  }
  const { timeoutMs = DEFAULT_TIMEOUT_MS, signal, ...rest } = init;
  let res: Response;
  try {
    res = await fetch(path, {
      ...rest, headers, credentials: "same-origin",
      signal: signal ?? AbortSignal.timeout(timeoutMs),
    });
  } catch (err) {
    const name = err instanceof Error ? err.name : "";
    if (name === "TimeoutError" || name === "AbortError") {
      throw new ApiError(0, "timeout", `The server did not answer within ${Math.round(timeoutMs / 1000)} s. Check the connection and try again.`);
    }
    throw new ApiError(0, "offline", "The server could not be reached. Check the connection and try again.");
  }
  const text = await res.text();
  let body: any = null;
  if (text) {
    try { body = JSON.parse(text); } catch { body = text; }
  }
  if (!res.ok) {
    // A rejected sign-in is not an ended session: the login form has its own sentence for it,
    // and bouncing to the login screen the person is already looking at would erase it.
    if (res.status === 401 && !init.skipUnauthorized) onUnauthorized?.();
    throw new ApiError(res.status, body?.error ?? "error", body?.message ?? `Request failed (${res.status}).`, body);
  }
  return body as T;
}

const get = <T>(path: string) => request<T>(path);
const post = <T>(path: string, body?: unknown) => request<T>(path, { method: "POST", body: body === undefined ? undefined : JSON.stringify(body) });
const patch = <T>(path: string, body?: unknown) => request<T>(path, { method: "PATCH", body: body === undefined ? undefined : JSON.stringify(body) });
const del = <T>(path: string) => request<T>(path, { method: "DELETE" });

export const api = {
  /** Every design the server knows: tokens, and the optional sheet a design names. */
  designJson: () => get<{ version: number; designs: Record<string, any> }>("/api/design.json"),
  authState: () => get<{ signed_in: boolean }>("/api/auth/state"),
  me: () => get<{ user: { id: string; username: string }; settings: Settings; storage: Storage }>("/api/auth/me"),
  login: (username: string, password: string) =>
    request<{ ok: boolean }>("/api/auth/login", { method: "POST", body: JSON.stringify({ username, password }), skipUnauthorized: true }),
  logout: () => post<{ ok: boolean }>("/api/auth/logout"),

  list: (path: string, params: Record<string, string> = {}) => {
    const q = new URLSearchParams({ path, limit: "2000", ...params });
    return get<Listing>(`/api/files?${q}`);
  },
  downloadUrl: (id: string, inline = false) => `/api/files/${id}${inline ? "?inline=1" : ""}`,
  thumbUrl: (id: string) => `/api/files/${id}/thumb`,
  rename: (id: string, body: { name?: string; path?: string }) => patch<{ file: FileRow }>(`/api/files/${id}`, body),
  trashFile: (id: string) => del<{ ok: boolean }>(`/api/files/${id}`),
  batch: (ids: string[], op: "copy" | "move" | "delete", path?: string) => post<{ count: number }>("/api/files/batch", { ids, op, path }),
  newFolder: (path: string, name: string) => post<{ folder: FolderRow }>("/api/folders", { path, name }),
  trashFolder: (id: string) => del<{ ok: boolean }>(`/api/folders/${id}`),
  folderZipUrl: (id: string) => `/api/folders/${id}/zip`,

  trash: () => get<{
    files: (FileRow & { deleted_at: number })[];
    folders: (FolderRow & { deleted_at: number })[];
    retention_days: number;
    // Folders past the retention that the sweep will not take because something in them is
    // live; the page names these rather than hedging its sentence for everyone.
    held_folders: { id: string; name: string; path: string; files: number; folders: number }[];
  }>("/api/trash"),
  restore: (id: string) => post<{ ok: boolean }>(`/api/trash/${id}/restore`),
  purge: (id: string) => del<{ ok: boolean }>(`/api/trash/${id}`),
  emptyTrash: () => post<{ deleted: number }>("/api/trash/empty"),

  shares: () => get<{ shares: Share[] }>("/api/shares"),
  createShare: (file_id: string, opts: { expires_hours?: number; password?: string }) => post<{ share: Share }>("/api/shares", { file_id, ...opts }),
  revokeShare: (id: string) => del<{ ok: boolean }>(`/api/shares/${id}`),

  // The events the server can emit, from the server, so a form and a sentence cannot disagree.
  webhookEvents: () => get<{ events: string[] }>("/api/webhooks/events"),
  webhookTokens: () => get<{ tokens: WebhookToken[] }>("/api/webhooks/tokens"),
  createWebhookToken: (body: { name: string; path: string; max_bytes?: number; expires_hours?: number }) => post<{ token: WebhookToken; secret: string }>("/api/webhooks/tokens", body),
  updateWebhookToken: (id: string, body: Record<string, unknown>) => patch<{ ok: boolean }>(`/api/webhooks/tokens/${id}`, body),
  deleteWebhookToken: (id: string) => del<{ ok: boolean }>(`/api/webhooks/tokens/${id}`),
  webhookTokenLog: (id: string) => get<{ hits: WebhookHit[] }>(`/api/webhooks/tokens/${id}/log`),
  endpoints: () => get<{ endpoints: Endpoint[] }>("/api/webhooks/endpoints"),
  createEndpoint: (body: { name: string; url: string; events: string[] }) => post<{ endpoint: Endpoint; secret: string }>("/api/webhooks/endpoints", body),
  updateEndpoint: (id: string, body: Record<string, unknown>) => patch<{ ok: boolean }>(`/api/webhooks/endpoints/${id}`, body),
  deleteEndpoint: (id: string) => del<{ ok: boolean }>(`/api/webhooks/endpoints/${id}`),
  endpointLog: (id: string) => get<{ deliveries: Delivery[] }>(`/api/webhooks/endpoints/${id}/log`),
  testEndpoint: (id: string) => post<{ ok: boolean; status: number; error: string | null }>(`/api/webhooks/endpoints/${id}/test`),

  pairQr: () => post<{ code: string; payload: string; svg: string; expires_at: number; fingerprint: string; url: string }>("/api/pair/qr"),
  devices: () => get<{ devices: Device[]; fingerprint: string }>("/api/devices"),
  revokeDevice: (id: string) => del<{ ok: boolean }>(`/api/devices/${id}`),

  settings: () => get<{ settings: Settings; storage: Storage }>("/api/settings"),
  saveSettings: (body: Partial<Settings>) => patch<{ settings: Settings }>("/api/settings", body),
  stats: () => get<{ storage: Storage; by_folder: { path: string; bytes: number; files: number }[]; by_type: { mime: string; bytes: number; files: number }[] }>("/api/settings/stats"),
  activity: () => get<{ events: { id: string; type: string; at: number; data: Record<string, any> }[] }>("/api/activity"),
  exportUrl: () => "/api/settings/export-all",
  backupUrl: () => "/api/backup/all",
  backupEstimate: () => get<{ bytes: number; files: number }>("/api/backup/all/estimate"),

  initUpload: (body: { path: string; name: string; size: number; sha256: string; chunk_size: number }) => post<{ id: string; chunk_size: number; chunk_count: number }>("/api/upload/init", body),
  uploadState: (id: string) => get<{ id: string; received: number[]; missing: number[]; chunk_size: number; chunk_count: number; status: string }>(`/api/upload/${id}/state`),
  // A 4 MiB chunk on a slow uplink, and the finish that assembles the whole file
  // server-side, both outlast a plain JSON call by design.
  putChunk: (id: string, n: number, chunk: Blob, hash: string) =>
    request<{ ok: boolean }>(`/api/upload/${id}/${n}`, { method: "PUT", body: chunk, headers: { "x-chunk-sha256": hash }, timeoutMs: 5 * 60_000 }),
  finishUpload: (id: string) =>
    request<{ file: FileRow; deduped: boolean; saved_bytes: number }>(`/api/upload/${id}/finish`, { method: "POST", timeoutMs: 5 * 60_000 }),
};

export type Storage = { files: number; logical_bytes: number; stored_bytes: number; saved_bytes: number; blobs: number; trash_files?: number; trash_bytes?: number };
export type Share = { id: string; slug: string; name: string; file_id: string; expires_at: number | null; password: boolean; downloads: number; created_at: number; revoked: boolean; url: string };
export type WebhookToken = { id: string; name: string; prefix: string; path: string; max_bytes: number; expires_at: number | null; enabled: boolean; created_at: number; last_used_at: number | null; curl: string };
export type WebhookHit = { id: string; ts: number; ip: string; bytes: number; filename: string | null; result: string; status: number; dedup: number };
export type Endpoint = { id: string; name: string; url: string; events: string[]; enabled: boolean; created_at: number };
export type Delivery = { id: string; event_id: string; type: string; state: string; attempts: number; last_status: number | null; last_error: string | null; created_at: number; payload: any };
export type Device = { id: string; name: string; platform: string; created_at: number; last_seen_at: number | null; revoked_at: number | null };
