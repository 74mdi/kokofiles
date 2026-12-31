import { afterAll, beforeAll, describe, expect, test } from "bun:test";
import { statSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { startTestServer, sha256, type Client } from "./helpers.ts";

let s: Awaited<ReturnType<typeof startTestServer>>;
let c: Client;

beforeAll(async () => {
  s = await startTestServer();
  c = s.client;
  await c.login();
});
afterAll(async () => { await s.stop(); });

const CHUNK = 4 * 1024 * 1024;

function blob(size: number, seed = 1): Uint8Array {
  const out = new Uint8Array(size);
  for (let i = 0; i < size; i++) out[i] = (i * seed + 13) % 251;
  return out;
}

async function initUpload(name: string, data: Uint8Array, path = "/") {
  const r = await c.call("POST", "/api/upload/init", {
    path, name, size: data.length, sha256: sha256(data), chunk_size: CHUNK,
  });
  expect(r.status).toBe(201);
  return r.json as { id: string; chunk_size: number; chunk_count: number };
}

async function putChunk(id: string, n: number, data: Uint8Array, chunkSize: number, corruptHash = false) {
  const slice = data.slice(n * chunkSize, Math.min((n + 1) * chunkSize, data.length));
  return c.call("PUT", `/api/upload/${id}/${n}`, slice, { "x-chunk-sha256": corruptHash ? "0".repeat(64) : sha256(slice) });
}

describe("resumable uploads", () => {
  test("uploads a 10 MB file in chunks and commits it", async () => {
    const data = blob(10 * 1024 * 1024 + 1234);
    const up = await initUpload("big.bin", data);
    expect(up.chunk_count).toBe(3);
    for (let n = 0; n < up.chunk_count; n++) {
      const r = await putChunk(up.id, n, data, up.chunk_size);
      expect(r.status).toBe(200);
    }
    const done = await c.call("POST", `/api/upload/${up.id}/finish`);
    expect(done.status).toBe(201);
    expect(done.json.file.size).toBe(data.length);
    expect(done.json.file.sha256).toBe(sha256(data));
    const dl = await c.raw(`/api/files/${done.json.file.id}`);
    const got = new Uint8Array(await dl.arrayBuffer());
    expect(got.length).toBe(data.length);
    expect(sha256(got)).toBe(sha256(data));
  });

  test("resumes after an interrupted upload without resending chunks", async () => {
    const data = blob(9 * 1024 * 1024, 7);
    const up = await initUpload("resume.bin", data);
    await putChunk(up.id, 0, data, up.chunk_size);
    await putChunk(up.id, 2, data, up.chunk_size);

    const state = await c.call("GET", `/api/upload/${up.id}/state`);
    expect(state.json.received).toEqual([0, 2]);
    expect(state.json.missing).toEqual([1]);

    const early = await c.call("POST", `/api/upload/${up.id}/finish`);
    expect(early.status).toBe(409);
    expect(early.json.missing).toEqual([1]);

    await putChunk(up.id, 1, data, up.chunk_size);
    const done = await c.call("POST", `/api/upload/${up.id}/finish`);
    expect(done.status).toBe(201);
    expect(done.json.file.sha256).toBe(sha256(data));
  });

  test("rejects a chunk whose hash does not match", async () => {
    const data = blob(5 * 1024 * 1024, 3);
    const up = await initUpload("bad-chunk.bin", data);
    const r = await putChunk(up.id, 0, data, up.chunk_size, true);
    expect(r.status).toBe(400);
    expect(r.json.error).toBe("chunk_hash");
    const state = await c.call("GET", `/api/upload/${up.id}/state`);
    expect(state.json.received).toEqual([]);
  });

  test("clears chunks when the assembled file fails its sha256", async () => {
    const data = blob(5 * 1024 * 1024, 5);
    const up = await initUpload("liar.bin", data);
    // declare the right size and hash but send different bytes
    const wrong = blob(5 * 1024 * 1024, 11);
    for (let n = 0; n < up.chunk_count; n++) await putChunk(up.id, n, wrong, up.chunk_size);
    const done = await c.call("POST", `/api/upload/${up.id}/finish`);
    expect(done.status).toBe(400);
    expect(done.json.error).toBe("hash_mismatch");
    const state = await c.call("GET", `/api/upload/${up.id}/state`);
    expect(state.json.received).toEqual([]);
  });

  test("chunks sent in parallel are all counted, so the upload can finish", async () => {
    const data = blob(10 * 1024 * 1024 + 999, 7);
    const up = await initUpload("parallel.bin", data);
    expect(up.chunk_count).toBe(3);
    const results = await Promise.all([0, 1, 2].map((n) => putChunk(up.id, n, data, up.chunk_size)));
    for (const r of results) expect(r.status).toBe(200);
    const state = await c.call("GET", `/api/upload/${up.id}/state`);
    expect(state.json.missing).toEqual([]);
    const done = await c.call("POST", `/api/upload/${up.id}/finish`);
    expect(done.status).toBe(201);
    expect(done.json.file.size).toBe(data.length);
  });

  test("reports dedup saved bytes on a second identical upload", async () => {
    const data = blob(1024 * 1024 * 3, 9);
    const first = await initUpload("dup-a.bin", data);
    for (let n = 0; n < first.chunk_count; n++) await putChunk(first.id, n, data, first.chunk_size);
    const a = await c.call("POST", `/api/upload/${first.id}/finish`);
    expect(a.status).toBe(201);
    expect(a.json.deduped).toBe(false);

    const second = await initUpload("dup-b.bin", data);
    for (let n = 0; n < second.chunk_count; n++) await putChunk(second.id, n, data, second.chunk_size);
    const b = await c.call("POST", `/api/upload/${second.id}/finish`);
    expect(b.status).toBe(201);
    expect(b.json.deduped).toBe(true);
    expect(b.json.saved_bytes).toBe(data.length);
  });

  test("an upload interrupted after two chunks resumes from those two and keeps the bytes intact", async () => {
    // The browser path this covers: the client hashes the file, registers the upload,
    // sends chunks, then the tab closes. On return it asks the server which chunks it
    // already has and starts at the first one missing. The resumed offset and the final
    // hash are the two things that were wrong when a field name was read wrongly.
    const data = blob(4 * 1024 * 1024 * 5 + 12345, 21);
    const up = await initUpload("interrupted.bin", data);
    expect(up.chunk_count).toBe(6);

    // Two chunks, then the connection is gone: nothing else is sent.
    await putChunk(up.id, 0, data, up.chunk_size);
    await putChunk(up.id, 1, data, up.chunk_size);

    const state = await c.call("GET", `/api/upload/${up.id}/state`);
    expect(state.json.status).toBe("open");
    expect(state.json.received).toEqual([0, 1]);
    expect(state.json.missing).toEqual([2, 3, 4, 5]);
    expect(state.json.chunk_count).toBe(6);
    expect(state.json.chunk_size).toBe(up.chunk_size);

    // What the client computes as the resumed offset: bytes already held, and the
    // first chunk to send again.
    const resumedBytes = state.json.received.length * state.json.chunk_size;
    expect(resumedBytes).toBe(2 * up.chunk_size);
    const firstMissing = state.json.missing[0];
    expect(firstMissing).toBe(2);

    for (let n = firstMissing; n < state.json.chunk_count; n++) await putChunk(up.id, n, data, up.chunk_size);
    const done = await c.call("POST", `/api/upload/${up.id}/finish`);
    expect(done.status).toBe(201);
    expect(done.json.file.size).toBe(data.length);
    expect(done.json.file.sha256).toBe(sha256(data));
    expect(done.json.file.name).toBe("interrupted.bin");

    // The server hashes the assembled bytes itself and refuses the upload if they do
    // not match the declared hash, so this record is the proof that the bytes that
    // landed are the bytes that left, however many chunks were resent.
  });

  test("the same bytes under the same name in the same folder stay one record", async () => {
    const data = blob(1024 * 1024 * 2, 11);
    const first = await initUpload("same-name.bin", data);
    for (let n = 0; n < first.chunk_count; n++) await putChunk(first.id, n, data, first.chunk_size);
    const a = await c.call("POST", `/api/upload/${first.id}/finish`);
    expect(a.status).toBe(201);
    expect(a.json.file.name).toBe("same-name.bin");

    // The second upload is what a retry, a resumed upload or an overlapping pass does.
    const second = await initUpload("same-name.bin", data);
    for (let n = 0; n < second.chunk_count; n++) await putChunk(second.id, n, data, second.chunk_size);
    const b = await c.call("POST", `/api/upload/${second.id}/finish`);
    expect(b.status).toBe(201);
    expect(b.json.deduped).toBe(true);
    expect(b.json.file.name).toBe("same-name.bin");
    expect(b.json.file.id).toBe(a.json.file.id);

    const listed = await c.call("GET", `/api/files?path=/`);
    const rows = (listed.json.files as { name: string }[]).filter((f) => f.name.startsWith("same-name"));
    expect(rows.length).toBe(1);
  });

  test("finishing the same upload twice at once commits one file, not two", async () => {
    const data = blob(10 * 1024 * 1024 + 321, 21);
    const up = await initUpload("race-finish.bin", data);
    for (let n = 0; n < up.chunk_count; n++) expect((await putChunk(up.id, n, data, up.chunk_size)).status).toBe(200);
    // A phone that loses the response to `finish` sends it again while the first is still running.
    const [a, b] = await Promise.all([
      c.call("POST", `/api/upload/${up.id}/finish`),
      c.call("POST", `/api/upload/${up.id}/finish`),
    ]);
    const winner = a.status === 201 ? a : b;
    const loser = a.status === 201 ? b : a;
    expect(winner.status).toBe(201);
    // The loser either sees the finished upload or is told to wait; both are honest answers.
    expect([200, 409]).toContain(loser.status);
    if (loser.status === 200) expect(loser.json.file_id).toBe(winner.json.file.id);
    const listed = await c.call("GET", `/api/files?path=/`);
    const rows = (listed.json.files as { name: string }[]).filter((f) => f.name === "race-finish.bin");
    expect(rows.length).toBe(1);
    // And once the winner is done, a later retry is answered rather than refused.
    const later = await c.call("POST", `/api/upload/${up.id}/finish`);
    expect(later.status).toBe(200);
    expect(later.json.file_id).toBe(winner.json.file.id);
  });

  test("the same bytes under a different name are two files", async () => {
    const data = blob(1024 * 512, 12);
    const first = await initUpload("twin-a.bin", data);
    for (let n = 0; n < first.chunk_count; n++) await putChunk(first.id, n, data, first.chunk_size);
    expect((await c.call("POST", `/api/upload/${first.id}/finish`)).status).toBe(201);
    const second = await initUpload("twin-b.bin", data);
    for (let n = 0; n < second.chunk_count; n++) await putChunk(second.id, n, data, second.chunk_size);
    const b = await c.call("POST", `/api/upload/${second.id}/finish`);
    expect(b.status).toBe(201);
    expect(b.json.file.name).toBe("twin-b.bin");
    expect(b.json.file.id).not.toBe(first.id);
  });
});

describe("dedup", () => {
  test("a stored blob that lost bytes is replaced, not trusted", async () => {
    const data = blob(64 * 1024, 11);
    const sha = sha256(data);
    const first = await c.raw("/api/files/raw?path=%2F&name=repair.bin", { method: "POST", body: data });
    expect(first.status).toBe(201);
    const blobPath = join(s.app.dirs.files, sha.slice(0, 2), sha.slice(2, 4), sha);
    expect(statSync(blobPath).size).toBe(data.length);

    // A crash or a full disk can leave the blob short under the right name. Dedup keys on
    // the name, so the next upload of the same bytes is the only thing that can notice.
    writeFileSync(blobPath, data.slice(0, 4096));
    const second = await c.raw("/api/files/raw?path=%2F&name=repair-2.bin", { method: "POST", body: data });
    expect(second.status).toBe(201);
    expect(statSync(blobPath).size).toBe(data.length);

    const body = (await second.json()) as { file: { id: string } };
    const got = await c.raw(`/api/files/${body.file.id}?inline=1`);
    expect((await got.arrayBuffer()).byteLength).toBe(data.length);
  });
});

describe("a file with no bytes", () => {
  test("the single-shot upload takes an empty body", async () => {
    // A .gitkeep, a fresh touch, anything a tool leaves behind: a file of no bytes is a file.
    // This used to be refused with "Empty body.", so it could not be uploaded at all.
    const r = await c.raw("/api/files/raw?path=%2F&name=empty-raw.bin", { method: "POST", body: new Uint8Array(0) });
    expect(r.status).toBe(201);
    const body = (await r.json()) as { file: { id: string; name: string; size: number } };
    expect(body.file.name).toBe("empty-raw.bin");
    expect(body.file.size).toBe(0);
    const got = await c.raw(`/api/files/${body.file.id}`);
    expect(got.status).toBe(200);
    expect((await got.arrayBuffer()).byteLength).toBe(0);
  });

  test("the chunked upload finishes with a real file of no bytes", async () => {
    const empty = new Uint8Array(0);
    const init = await c.call("POST", "/api/upload/init", {
      path: "/", name: "empty-chunked.bin", size: 0, sha256: sha256(empty), chunk_size: CHUNK,
    });
    expect(init.status).toBe(201);
    expect(init.json.chunk_count).toBe(1);
    const put = await c.raw(`/api/upload/${init.json.id}/0`, {
      method: "PUT", body: empty, headers: { "x-chunk-sha256": sha256(empty) },
    });
    expect(put.status).toBe(200);
    const fin = await c.call("POST", `/api/upload/${init.json.id}/finish`);
    expect(fin.status).toBe(201);
    expect(fin.json.file.size).toBe(0);
    const got = await c.raw(`/api/files/${fin.json.file.id}`);
    expect(got.status).toBe(200);
    expect((await got.arrayBuffer()).byteLength).toBe(0);
  });
});
