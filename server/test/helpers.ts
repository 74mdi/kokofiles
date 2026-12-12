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

export async function startTestServer(opts: { ftpPort?: number; allowPrivateWebhooks?: boolean; pasvMin?: number; pasvMax?: number } = {}) {
  const dir = mkdtempSync(join(tmpdir(), "kfiles-test-"));
  const ftpPort = opts.ftpPort ?? 20000 + Math.floor(Math.random() * 20000);
  // The passive ports have to belong to this server alone. The default window
  // (50000-50100) is shared with any dev server on the machine and with any other test
  // server, and an FTP transfer that cannot find a free passive port dies with "no
  // passive port free". That is what made one suite run red while the machine was busy
  // and green immediately after, and it is why this window is random per server and
  // retried if the listener still cannot bind.
  const start = (pasvBase: number) => startServer({
    port: 0,
    dataDir: dir,
    config: {
      ftp: {
        host: "127.0.0.1",
        port: ftpPort,
        pasv_min: opts.pasvMin ?? pasvBase,
        pasv_max: opts.pasvMax ?? pasvBase + 40,
      },
      webhooks: { allow_private_targets: !!opts.allowPrivateWebhooks },
    },
  });
  let s: Awaited<ReturnType<typeof startServer>> | null = null;
  let lastError: unknown = null;
  for (let attempt = 0; attempt < 4 && !s; attempt++) {
    const pasvBase = 25000 + Math.floor(Math.random() * 25000);
    try {
      s = await start(pasvBase);
    } catch (err) {
      lastError = err;
      if (!/passive port/i.test(String((err as Error)?.message ?? err))) throw err;
    }
  }
  if (!s) throw lastError ?? new Error("could not start a test server with a free passive port range");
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
