// Robustness: restart mid-upload, corrupt index rows, a read-only data dir, concurrent dedup,
// and trash/backup over a large tree. These are the failures a self-hosted box actually meets.
import { afterAll, beforeAll, describe, expect, test } from "bun:test";
import { chmodSync, existsSync, readdirSync, rmSync } from "node:fs";
import { startTestServer, sha256, bytesOf } from "./helpers.ts";

let s: Awaited<ReturnType<typeof startTestServer>>;

beforeAll(async () => { s = await startTestServer(); await s.client.login(); });
afterAll(async () => { await s.stop(); });

const CHUNK = 4 * 1024 * 1024;
function blob(size: number, seed = 3): Uint8Array {
  const out = new Uint8Array(size);
  for (let i = 0; i < size; i++) out[i] = (i * seed + 7) % 251;
  return out;
}

describe("restart safety", () => {
  test("an upload interrupted by a server restart resumes and finishes", async () => {
    const data = blob(9 * 1024 * 1024, 5);
    const t = await startTestServer();
    await t.client.login();
    const init = await t.client.call("POST", "/api/upload/init", {
      path: "/", name: "restart.bin", size: data.length, sha256: sha256(data), chunk_size: CHUNK,
    });
    const id = init.json.id;
    const first = data.slice(0, CHUNK);
    const put = await t.client.call("PUT", `/api/upload/${id}/0`, first, { "x-chunk-sha256": sha256(first) });
    expect(put.status).toBe(200);

    // stop everything the way SIGTERM does, then start a new process-equivalent server on the same data dir
    const dir = t.dirs.root;
    t.jobs.stop();
    t.ftp?.stop();
    t.server.stop(true);
    t.db.close();

    const { startServer } = await import("../src/index.ts");
    const again = await startServer({ port: 0, dataDir: dir, config: { ftp: { enabled: false } } });
    const base = `http://127.0.0.1:${again.server.port}`;
    const login = await fetch(`${base}/api/auth/login`, {
      method: "POST", headers: { "content-type": "application/json" },
      body: JSON.stringify({ username: "owner", password: "testpass123" }),
    });
    const cookie = login.headers.get("set-cookie")!.split(";")[0];

    const state = await (await fetch(`${base}/api/upload/${id}/state`, { headers: { cookie } })).json();
    expect(state.received).toEqual([0]);
    expect(state.missing).toEqual([1, 2]);

    for (const n of [1, 2]) {
      const slice = data.slice(n * CHUNK, Math.min((n + 1) * CHUNK, data.length));
      const res = await fetch(`${base}/api/upload/${id}/${n}`, {
        method: "PUT", headers: { cookie, "x-chunk-sha256": sha256(slice) }, body: slice,
      });
      expect(res.status).toBe(200);
    }
    const done = await fetch(`${base}/api/upload/${id}/finish`, { method: "POST", headers: { cookie } });
    expect(done.status).toBe(201);
    const body = await done.json();
    expect(body.file.sha256).toBe(sha256(data));

    const dl = await fetch(`${base}/api/files/${body.file.id}`, { headers: { cookie } });
    expect(dl.status).toBe(200);
    expect(sha256(new Uint8Array(await dl.arrayBuffer()))).toBe(sha256(data));

    again.jobs.stop();
    again.ftp?.stop();
    again.server.stop(true);
    again.db.close();
    rmSync(dir, { recursive: true, force: true });
  }, 20000);
});

describe("corrupt index rows", () => {
  test("a row whose blob vanished still lists, downloads with a clear error, and does not break a backup", async () => {
    const up = await s.client.call("POST", "/api/files/raw?path=/&name=vanishing.txt", bytesOf("here for a moment"));
    expect(up.status).toBe(201);
    const id = up.json.file.id;
    const sha = up.json.file.sha256;
    const blobPath = s.app.blobs.blobPath(sha);
    expect(existsSync(blobPath)).toBe(true);
    rmSync(blobPath, { force: true });

    const list = await s.client.call("GET", "/api/files?path=/");
    expect(list.status).toBe(200);
    expect(list.json.files.map((f: any) => f.id)).toContain(id);

    const dl = await s.client.raw(`/api/files/${id}`);
    expect(dl.status).toBe(410);
    expect((await dl.json()).error).toBe("gone");

    const backup = await s.client.raw("/api/backup/all");
    expect(backup.status).toBe(200);
    expect(backup.headers.get("content-type")).toBe("application/zip");
    expect(Number(backup.headers.get("x-kfiles-missing"))).toBeGreaterThanOrEqual(1);
    const buf = new Uint8Array(await backup.arrayBuffer());
    expect(buf[0]).toBe(0x50);
    expect(buf[1]).toBe(0x4b);
  });

  test("a row pointing at a folder that is gone does not 500 the listing", async () => {
    const made = await s.client.call("POST", "/api/folders", { path: "/", name: "doomed" });
    const up = await s.client.call("POST", "/api/files/raw?path=/doomed&name=orphan.txt", bytesOf("orphan"));
    const id = up.json.file.id;
    const folderId = made.json.folder.id;
    // pull the row out from under the index, the way a half-restored database would
    s.db.query("DELETE FROM folders WHERE id = ?").run(folderId);
    const list = await s.client.call("GET", "/api/files?path=/");
    expect(list.status).toBe(200);
    const trash = await s.client.call("GET", "/api/trash");
    expect(trash.status).toBe(200);
    // the orphan is invisible to listing but the server keeps answering
    const del = await s.client.call("DELETE", `/api/files/${id}`);
    expect([200, 404]).toContain(del.status);
  });
});

describe("read-only data directory", () => {
  test("an upload into a read-only store fails cleanly and leaves no row", async () => {
    const filesDir = s.dirs.files;
    chmodSync(filesDir, 0o500);
    try {
      const before = await s.client.call("GET", "/api/files?path=/");
      const res = await s.client.call("POST", "/api/files/raw?path=/&name=readonly.txt", bytesOf("no room"));
      expect([500, 507]).toContain(res.status);
      expect(["read_only", "no_space", "internal"]).toContain(res.json.error);
      const after = await s.client.call("GET", "/api/files?path=/");
      expect(after.json.files.length).toBe(before.json.files.length);
      const leftovers = readdirSync(s.dirs.tmp).filter((n) => n.startsWith("raw-"));
      expect(leftovers.length).toBe(0);
    } finally {
      chmodSync(filesDir, 0o755);
    }
  });
});

describe("concurrent identical uploads", () => {
  test("two clients uploading the same bytes at once both succeed and store one blob", async () => {
    const data = blob(5 * 1024 * 1024, 13);
    const init = async (name: string) =>
      (await s.client.call("POST", "/api/upload/init", { path: "/", name, size: data.length, sha256: sha256(data), chunk_size: CHUNK })).json.id as string;
    const [a, b] = await Promise.all([init("race-a.bin"), init("race-b.bin")]);
    const send = async (id: string) => {
      for (let n = 0; n < 2; n++) {
        const slice = data.slice(n * CHUNK, Math.min((n + 1) * CHUNK, data.length));
        await s.client.call("PUT", `/api/upload/${id}/${n}`, slice, { "x-chunk-sha256": sha256(slice) });
      }
      return s.client.call("POST", `/api/upload/${id}/finish`);
    };
    const [ra, rb] = await Promise.all([send(a), send(b)]);
    expect(ra.status).toBe(201);
    expect(rb.status).toBe(201);
    const deduped = [ra.json.deduped, rb.json.deduped];
    expect(deduped.filter(Boolean).length).toBeGreaterThanOrEqual(1);
    const stored = readdirSync(s.dirs.files, { recursive: true } as any)
      .map((n: any) => String(n).split("/").pop()!)
      .filter((n: string) => n === sha256(data));
    expect(stored.length).toBe(1);
  }, 15000);
});

describe("large trees", () => {
  test("200 files: listing, zip, trash, restore and backup all keep working", async () => {
    const folder = await s.client.call("POST", "/api/folders", { path: "/", name: "bulk" });
    expect(folder.status).toBe(201);
    const ids: string[] = [];
    for (let i = 0; i < 200; i++) {
      const up = await s.client.call("POST", `/api/files/raw?path=/bulk&name=note-${String(i).padStart(3, "0")}.txt`, bytesOf(`note ${i}\n`));
      if (up.status === 201) ids.push(up.json.file.id);
    }
    expect(ids.length).toBe(200);
    const list = await s.client.call("GET", "/api/files?path=/bulk");
    expect(list.json.files.length).toBe(200);

    const zip = await s.client.raw(`/api/folders/${list.json.folder.id}/zip`);
    expect(zip.status).toBe(200);
    const zipBytes = new Uint8Array(await zip.arrayBuffer());
    expect(zipBytes.length).toBeGreaterThan(200 * 10);

    const backup = await s.client.raw("/api/backup/all");
    expect(backup.status).toBe(200);
    expect(Number(backup.headers.get("x-kfiles-files"))).toBeGreaterThanOrEqual(200);

    await s.client.call("DELETE", `/api/folders/${list.json.folder.id}`);
    const trash = await s.client.call("GET", "/api/trash");
    expect(trash.json.files.length).toBeGreaterThanOrEqual(200);

    const restored = await s.client.call("POST", `/api/trash/${list.json.folder.id}/restore`);
    expect(restored.status).toBe(200);
    const after = await s.client.call("GET", "/api/files?path=/bulk");
    expect(after.json.files.length).toBe(200);

    const emptied = await s.client.call("POST", "/api/trash/empty");
    expect(emptied.status).toBe(200);
  }, 60000);
});
