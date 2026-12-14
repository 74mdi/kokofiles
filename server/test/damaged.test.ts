// A blob that lost bytes is refused with a sentence on every surface that reads it.
//
// The dedup bug was a name treated as proof. These tests are the other half of that fix: the
// read paths all checked only that the blob path existed, so a file truncated by a crash was
// served, zipped and exported as if it were whole. Each surface is checked here against the
// same damage, so the next version of this bug fails a test instead of shipping.
import { afterAll, beforeAll, describe, expect, test } from "bun:test";
import { statSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { sha256, startTestServer, type Client } from "./helpers.ts";

let s: Awaited<ReturnType<typeof startTestServer>>;
let c: Client;

beforeAll(async () => {
  s = await startTestServer();
  c = s.client;
  await c.login();
});
afterAll(async () => { await s.stop(); });

const DATA = (() => {
  const out = new Uint8Array(64 * 1024);
  for (let i = 0; i < out.length; i++) out[i] = (i * 7 + 3) % 251;
  return out;
})();

/** Upload the same bytes under a unique name and then shorten the blob on disk. */
async function damagedFile(name: string): Promise<{ id: string; blob: string }> {
  const r = await c.raw(`/api/files/raw?path=%2F&name=${encodeURIComponent(name)}`, { method: "POST", body: DATA });
  expect(r.status).toBe(201);
  const body = (await r.json()) as { file: { id: string } };
  const blob = join(s.app.dirs.files, sha256(DATA).slice(0, 2), sha256(DATA).slice(2, 4), sha256(DATA));
  expect(statSync(blob).size).toBe(DATA.length);
  writeFileSync(blob, DATA.slice(0, 4096));
  return { id: body.file.id, blob };
}

describe("a blob that lost bytes", () => {
  test("the download refuses it with both numbers instead of serving it", async () => {
    const { id } = await damagedFile("damaged-download.bin");
    const res = await c.raw(`/api/files/${id}?inline=1`);
    expect(res.status).toBe(500);
    const body = (await res.json()) as { error: string; message: string };
    expect(body.error).toBe("damaged");
    expect(body.message).toContain("damaged on the server");
    expect(body.message).toContain("4096");
    expect(body.message).toContain(String(DATA.length));
  });

  test("a public share link refuses it with the same sentence", async () => {
    const { id } = await damagedFile("damaged-share.bin");
    const created = await c.call("POST", "/api/shares", { file_id: id, expires_hours: 24 });
    expect(created.status).toBe(201);
    const slug = created.json.share.slug as string;
    const res = await fetch(`${s.url}/api/share/${slug}/download`);
    expect(res.status).toBe(500);
    const body = (await res.json()) as { message: string };
    expect(body.message).toContain("damaged on the server");
  });

  test("a folder zip refuses it rather than leaving the file out", async () => {
    await damagedFile("damaged-zip.bin");
    const listing = await c.call("GET", "/api/files?path=/");
    const folderId = listing.json.folder.id as string;
    const res = await c.raw(`/api/folders/${folderId}/zip`);
    expect(res.status).toBe(500);
    const body = (await res.json()) as { message: string };
    expect(body.message).toContain("damaged on the server");
  });

  test("export-all refuses it rather than writing a backup with a hole in it", async () => {
    await damagedFile("damaged-export.bin");
    const res = await c.raw("/api/backup/all");
    expect(res.status).toBe(500);
    const body = (await res.json()) as { message: string };
    expect(body.message).toContain("damaged on the server");
  });
});

describe("a share link follows the file it points at", () => {
  test("trashing the file ends the link, and restoring it brings the link back", async () => {
    const data = new Uint8Array(4096);
    for (let i = 0; i < data.length; i++) data[i] = (i * 3 + 1) % 251;
    const up = await c.raw("/api/files/raw?path=%2F&name=trash-share.bin", { method: "POST", body: data });
    expect(up.status).toBe(201);
    const file = (await up.json()) as { file: { id: string } };
    const created = await c.call("POST", "/api/shares", { file_id: file.file.id, expires_hours: 24 });
    expect(created.status).toBe(201);
    const slug = created.json.share.slug as string;

    const before = await fetch(`${s.url}/api/share/${slug}/download`);
    expect(before.status).toBe(200);
    expect((await before.arrayBuffer()).byteLength).toBe(data.length);

    const trashed = await c.call("DELETE", `/api/files/${file.file.id}`);
    expect(trashed.status).toBe(200);
    const after = await fetch(`${s.url}/api/share/${slug}/download`);
    expect(after.status).toBe(404);
    const body = (await after.json()) as { message: string };
    expect(body.message).toBe("The file behind this link is gone.");

    const restored = await c.call("POST", `/api/trash/${file.file.id}/restore`);
    expect(restored.status).toBe(200);
    const back = await fetch(`${s.url}/api/share/${slug}/download`);
    expect(back.status).toBe(200);
    expect((await back.arrayBuffer()).byteLength).toBe(data.length);
  });
});
