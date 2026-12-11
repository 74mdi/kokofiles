// KFiles config: kfiles.config.toml + KFILES_* env overrides.
import { existsSync, readFileSync } from "node:fs";

export type Config = {
  server: { port: number; host: string; data_dir: string; public_url: string; tls: boolean; tls_cert: string; tls_key: string };
  auth: { password: string; session_days: number };
  storage: { chunk_size: number; trash_retention_days: number; thumbnails: boolean; ffmpeg: string };
  ftp: { enabled: boolean; host: string; port: number; pasv_min: number; pasv_max: number; pasv_host: string; user: string; password: string };
  webhooks: { max_body_bytes: number; retry_attempts: number; timeout_ms: number; allow_private_targets: boolean };
  backup: { enabled: boolean; schedule: string; folders: string[]; destination: string };
  limits: { max_upload_bytes: number };
};

const DEFAULTS: Config = {
  server: { port: 8787, host: "127.0.0.1", data_dir: "./data", public_url: "", tls: false, tls_cert: "", tls_key: "" },
  auth: { password: "", session_days: 30 },
  storage: { chunk_size: 4 * 1024 * 1024, trash_retention_days: 30, thumbnails: true, ffmpeg: "ffmpeg" },
  ftp: { enabled: true, host: "0.0.0.0", port: 2121, pasv_min: 50000, pasv_max: 50100, pasv_host: "127.0.0.1", user: "kfiles", password: "" },
  webhooks: { max_body_bytes: 5 * 1024 * 1024 * 1024, retry_attempts: 5, timeout_ms: 15000, allow_private_targets: false },
  backup: { enabled: false, schedule: "daily", folders: [], destination: "" },
  limits: { max_upload_bytes: 0 },
};

/** Minimal TOML reader: sections, key = value, strings, numbers, booleans, arrays, # comments. */
export function parseToml(src: string): Record<string, any> {
  const out: Record<string, any> = {};
  let table = out;
  for (const rawLine of src.split(/\r?\n/)) {
    const line = stripComment(rawLine).trim();
    if (!line) continue;
    if (line.startsWith("[[")) continue;
    if (line.startsWith("[")) {
      const path = line.slice(1, line.indexOf("]")).trim().split(".").map((s) => s.trim());
      table = out;
      for (const seg of path) table = (table[seg] ??= {});
      continue;
    }
    const eq = line.indexOf("=");
    if (eq < 0) continue;
    const key = line.slice(0, eq).trim().replace(/^["']|["']$/g, "");
    table[key] = parseValue(line.slice(eq + 1).trim());
  }
  return out;
}

function stripComment(line: string): string {
  let quote: string | null = null;
  for (let i = 0; i < line.length; i++) {
    const c = line[i];
    if (quote) { if (c === quote && line[i - 1] !== "\\") quote = null; continue; }
    if (c === '"' || c === "'") { quote = c; continue; }
    if (c === "#") return line.slice(0, i);
  }
  return line;
}

function parseValue(v: string): any {
  if (v.startsWith('"') && v.endsWith('"')) return JSON.parse(v);
  if (v.startsWith("'") && v.endsWith("'")) return v.slice(1, -1);
  if (v === "true") return true;
  if (v === "false") return false;
  if (v.startsWith("[") && v.endsWith("]")) {
    const inner = v.slice(1, -1).trim();
    if (!inner) return [];
    return inner.split(",").map((s) => parseValue(s.trim()));
  }
  const n = Number(v);
  if (!Number.isNaN(n) && v !== "") return n;
  return v;
}

function merge<T>(base: T, over: any): T {
  const out: any = Array.isArray(base) ? [...(base as any)] : { ...base };
  for (const [k, v] of Object.entries(over ?? {})) {
    if (v && typeof v === "object" && !Array.isArray(v) && typeof (out as any)[k] === "object" && !Array.isArray((out as any)[k])) {
      out[k] = merge((out as any)[k], v);
    } else {
      out[k] = v;
    }
  }
  return out;
}

export function loadConfig(path = process.env.KFILES_CONFIG ?? "kfiles.config.toml"): Config {
  let cfg: Config = structuredClone(DEFAULTS);
  if (existsSync(path)) cfg = merge(cfg, parseToml(readFileSync(path, "utf8")));
  for (const [k, v] of Object.entries(process.env)) {
    if (!k.startsWith("KFILES_") || k === "KFILES_CONFIG" || v === undefined) continue;
    const parts = k.slice("KFILES_".length).toLowerCase().split("_");
    let node: any = cfg;
    let ok = true;
    for (let i = 0; i < parts.length - 1; i++) {
      node = node?.[parts[i]];
      if (node === undefined) { ok = false; break; }
    }
    if (!ok) continue;
    const leaf = parts[parts.length - 1];
    const cur = node[leaf];
    if (typeof cur === "number") node[leaf] = Number(v);
    else if (typeof cur === "boolean") node[leaf] = v === "1" || v.toLowerCase() === "true";
    else if (Array.isArray(cur)) node[leaf] = v.split(",").map((s) => s.trim()).filter(Boolean);
    else node[leaf] = v;
  }
  if (process.env.KFILES_DATA_DIR) cfg.server.data_dir = process.env.KFILES_DATA_DIR;
  return cfg;
}
