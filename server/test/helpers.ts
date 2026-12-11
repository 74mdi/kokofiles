// Test harness: a real server on an ephemeral port with a throwaway data dir.
import { mkdtempSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";

process.env.KFILES_PASSWORD = "testpass123";

const { startServer } = await import("../src/index.ts");

export type Client = {
  base: string;
  cookie: string;
  call(method: string, path: string, body?: unknown, headers?: Record<string, string>): Promise<{ status: number; json: any; res: Response }>;
  raw(path: string, init?: RequestInit): Promise<Response>;
  login(): Promise<void>;
};

export async function startTestServer(opts: { ftpPort?: number; allowPrivateWebhooks?: boolean } = {}) {
  const dir = mkdtempSync(join(tmpdir(), "kfiles-test-"));
  const ftpPort = opts.ftpPort ?? 20000 + Math.floor(Math.random() * 20000);
  const s = await startServer({
    port: 0,
    dataDir: dir,
    config: {
      ftp: { host: "127.0.0.1", port: ftpPort },
      webhooks: { allow_private_targets: !!opts.allowPrivateWebhooks },
    },
  });
  const base = `http://127.0.0.1:${s.server.port}`;
  const client: Client = {
    base,
    cookie: "",
    async call(method, path, body, headers = {}) {
      const isBytes = body instanceof Uint8Array;
      const res = await fetch(base + path, {
        method,
        headers: {
          ...(body !== undefined && !isBytes ? { "content-type": "application/json" } : {}),
          ...(client.cookie ? { cookie: client.cookie } : {}),
          ...headers,
        },
        body: body === undefined ? undefined : isBytes ? (body as any) : JSON.stringify(body),
      });
      const setCookie = res.headers.get("set-cookie");
      if (setCookie) client.cookie = setCookie.split(";")[0];
      const text = await res.text();
      let json: any = null;
      try { json = JSON.parse(text); } catch { json = text; }
      return { status: res.status, json, res };
    },
    raw(path, init) {
      return fetch(base + path, { ...init, headers: { ...(init?.headers ?? {}), ...(client.cookie ? { cookie: client.cookie } : {}) } });
    },
    async login() {
      const r = await client.call("POST", "/api/auth/login", { username: "owner", password: "testpass123" });
      if (r.status !== 200) throw new Error(`login failed: ${r.status} ${JSON.stringify(r.json)}`);
    },
  };
  return {
    ...s,
    client,
    async stop() {
      s.jobs.stop();
      s.ftp?.stop();
      s.server.stop(true);
      rmSync(dir, { recursive: true, force: true });
    },
  };
}

export function bytesOf(text: string): Uint8Array {
  return new TextEncoder().encode(text);
}

export function sha256(data: Uint8Array): string {
  return new Bun.CryptoHasher("sha256").update(data).digest("hex");
}
