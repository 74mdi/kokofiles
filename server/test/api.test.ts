import { afterAll, beforeAll, describe, expect, test } from "bun:test";
import { startTestServer, bytesOf, zipEntryNames, type Client } from "./helpers.ts";

let s: Awaited<ReturnType<typeof startTestServer>>;
let c: Client;

beforeAll(async () => {
  s = await startTestServer();
  c = s.client;
  await c.login();
});
afterAll(async () => { await s.stop(); });

describe("health and auth", () => {
  test("health is public", async () => {
    const r = await fetch(s.client.base + "/api/health");
    expect(r.status).toBe(200);
    const j = await r.json();
    expect(j.ok).toBe(true);
    expect(j.product).toBe("KFiles");
  });

  test("api needs a session", async () => {
    const r = await fetch(s.client.base + "/api/files");
    expect(r.status).toBe(401);
  });

  test("wrong password is rejected", async () => {
    const r = await c.call("POST", "/api/auth/login", { username: "owner", password: "nope" });
    expect(r.status).toBe(401);
  });
});

describe("files and folders", () => {
  test("creates a folder and uploads a file", async () => {
    const mk = await c.call("POST", "/api/folders", { path: "/", name: "photos" });
    expect(mk.status).toBe(201);
    expect(mk.json.folder.path).toBe("/photos");

    const up = await c.call("POST", "/api/files/raw?path=/photos&name=hello.txt", bytesOf("hello kfiles\n"));
    expect(up.status).toBe(201);
    expect(up.json.file.name).toBe("hello.txt");
    expect(up.json.file.size).toBe(13);
    expect(up.json.file.mime).toStartWith("text/plain");
  });

  test("dedupes identical bytes and reports the saving", async () => {
    const up = await c.call("POST", "/api/files/raw?path=/&name=copy.txt", bytesOf("hello kfiles\n"));
    expect(up.status).toBe(201);
    expect(up.json.deduped).toBe(true);
    expect(up.json.saved_bytes).toBe(13);
  });

  test("lists a folder with breadcrumbs", async () => {
    const r = await c.call("GET", "/api/files?path=/photos");
    expect(r.status).toBe(200);
    expect(r.json.breadcrumbs.map((b: any) => b.path)).toEqual(["/", "/photos"]);
    expect(r.json.files.length).toBe(1);
  });

  test("names the ids a batch could not find", async () => {
    // A row the listing still shows, whose file another session deleted before the press:
    // the batch acts on what it finds and names what it could not, so a client can say
    // which row did not move instead of counting the ones it asked for.
    const stay = await c.call("POST", "/api/files/raw?path=/&name=batch-stay.txt", bytesOf("stay\n"));
    expect(stay.status).toBe(201);
    const gone = await c.call("POST", "/api/files/raw?path=/&name=batch-gone.txt", bytesOf("gone\n"));
    expect(gone.status).toBe(201);
    const goneId = gone.json.file.id;
    expect((await c.call("DELETE", `/api/files/${goneId}`)).status).toBe(200);

    const r = await c.call("POST", "/api/files/batch", {
      ids: [stay.json.file.id, goneId],
      op: "delete",
    });
    expect(r.status).toBe(200);
    expect(r.json.count).toBe(1);
    expect(r.json.skipped).toEqual([goneId]);
  });

  test("searches by name across folders", async () => {
    const r = await c.call("GET", "/api/files?q=hello");
    expect(r.status).toBe(200);
    expect(r.json.files.map((f: any) => f.name)).toContain("hello.txt");
    // The row says where the file is, not where the search was run from: a client that
    // draws this path would otherwise name a folder the file is not in.
    const row = r.json.files.find((f: any) => f.name === "hello.txt");
    expect(row.path).toBe("/photos/hello.txt");
  });

  test("downloads with Range and ETag", async () => {
    const list = await c.call("GET", "/api/files?path=/photos");
    const id = list.json.files[0].id;
    const part = await c.raw(`/api/files/${id}`, { headers: { range: "bytes=0-4" } });
    expect(part.status).toBe(206);
    expect(await part.text()).toBe("hello");
    expect(part.headers.get("content-range")).toBe("bytes 0-4/13");

    const full = await c.raw(`/api/files/${id}`);
    expect(await full.text()).toBe("hello kfiles\n");
    const etag = full.headers.get("etag")!;
    const cached = await c.raw(`/api/files/${id}`, { headers: { "if-none-match": etag } });
    expect(cached.status).toBe(304);
  });

  test("renames and moves a file", async () => {
    const list = await c.call("GET", "/api/files?path=/photos");
    const id = list.json.files[0].id;
    const r = await c.call("PATCH", `/api/files/${id}`, { name: "renamed.txt", path: "/" });
    expect(r.status).toBe(200);
    expect(r.json.file.name).toBe("renamed.txt");
    expect(r.json.file.path).toBe("/renamed.txt");
    const back = await c.call("PATCH", `/api/files/${id}`, { name: "hello.txt", path: "/photos" });
    expect(back.status).toBe(200);
  });

  test("trash, restore and purge", async () => {
    const up = await c.call("POST", "/api/files/raw?path=/&name=throwaway.txt", bytesOf("bye"));
    const id = up.json.file.id;
    expect((await c.call("DELETE", `/api/files/${id}`)).status).toBe(200);
    const trash = await c.call("GET", "/api/trash");
    expect(trash.json.files.map((f: any) => f.id)).toContain(id);
    expect((await c.call("POST", `/api/trash/${id}/restore`)).status).toBe(200);
    const list = await c.call("GET", "/api/files?path=/");
    expect(list.json.files.map((f: any) => f.id)).toContain(id);
    expect((await c.call("DELETE", `/api/files/${id}`)).status).toBe(200);
    expect((await c.call("DELETE", `/api/trash/${id}`)).status).toBe(200);
  });

  test("zips a folder", async () => {
    const list = await c.call("GET", "/api/files?path=/photos");
    const folderId = list.json.folder.id;
    const res = await c.raw(`/api/folders/${folderId}/zip`);
    expect(res.status).toBe(200);
    expect(res.headers.get("content-type")).toBe("application/zip");
    const buf = new Uint8Array(await res.arrayBuffer());
    expect(zipEntryNames(buf)).toEqual(["photos/hello.txt"]);
  });
});

describe("shares", () => {
  test("creates a public link and downloads through it", async () => {
    const list = await c.call("GET", "/api/files?path=/photos");
    const id = list.json.files[0].id;
    const made = await c.call("POST", "/api/shares", { file_id: id, expires_hours: 1 });
    expect(made.status).toBe(201);
    const slug = made.json.share.slug;
    const meta = await fetch(`${c.base}/api/share/${slug}`);
    expect(meta.status).toBe(200);
    const dl = await fetch(`${c.base}/api/share/${slug}/download`);
    expect(dl.status).toBe(200);
    expect(await dl.text()).toBe("hello kfiles\n");
  });

  test("password protected links need the password", async () => {
    const list = await c.call("GET", "/api/files?path=/photos");
    const id = list.json.files[0].id;
    const made = await c.call("POST", "/api/shares", { file_id: id, password: "sesame" });
    const slug = made.json.share.slug;
    expect((await fetch(`${c.base}/api/share/${slug}`)).status).toBe(401);
    expect((await fetch(`${c.base}/api/share/${slug}?password=wrong`)).status).toBe(403);
    expect((await fetch(`${c.base}/api/share/${slug}?password=sesame`)).status).toBe(200);
  });

  // Three ways a link stops working, three answers: the sender turned it off, it timed
  // out, or the file behind it is gone. The page says which, so a person holding the link
  // knows whether to ask the sender for a new one. A slug that never existed stays the
  // generic answer, which tells a stranger nothing about what is in the account.
  test("revoked links stop working", async () => {
    const list = await c.call("GET", "/api/files?path=/photos");
    const made = await c.call("POST", "/api/shares", { file_id: list.json.files[0].id });
    await c.call("DELETE", `/api/shares/${made.json.share.id}`);
    const res = await fetch(`${c.base}/api/share/${made.json.share.slug}`);
    expect(res.status).toBe(410);
    expect((await res.json()).error).toBe("revoked");
  });

  test("an expired link says it expired", async () => {
    const list = await c.call("GET", "/api/files?path=/photos");
    const made = await c.call("POST", "/api/shares", { file_id: list.json.files[0].id, expires_hours: 0.0001 });
    const slug = made.json.share.slug;
    let res = await fetch(`${c.base}/api/share/${slug}`);
    for (let i = 0; i < 30 && res.status === 200; i++) {
      await Bun.sleep(100);
      res = await fetch(`${c.base}/api/share/${slug}`);
    }
    expect(res.status).toBe(410);
    expect((await res.json()).error).toBe("expired");
  });

  test("a link to a trashed file says the file is gone", async () => {
    const up = await c.call("POST", "/api/files/raw?path=/&name=gone.txt", bytesOf("gone soon\n"));
    const made = await c.call("POST", "/api/shares", { file_id: up.json.file.id });
    const slug = made.json.share.slug;
    expect((await fetch(`${c.base}/api/share/${slug}`)).status).toBe(200);
    expect((await c.call("DELETE", `/api/files/${up.json.file.id}`)).status).toBe(200);
    const res = await fetch(`${c.base}/api/share/${slug}`);
    expect(res.status).toBe(404);
    expect((await res.json()).error).toBe("gone");
    // The link has to be revoked before the file can be purged for good, and a purged
    // file would otherwise sit in the trash and change what a later test sees there.
    expect((await c.call("DELETE", `/api/shares/${made.json.share.id}`)).status).toBe(200);
    expect((await c.call("DELETE", `/api/trash/${up.json.file.id}`)).status).toBe(200);
  });

  test("a slug nobody made is not found", async () => {
    const res = await fetch(`${c.base}/api/share/never-made-this-one`);
    expect(res.status).toBe(404);
    expect((await res.json()).error).toBe("not_found");
  });
});

describe("pairing", () => {
  test("a QR code pairs a device and the device token works", async () => {
    const qr = await c.call("POST", "/api/pair/qr");
    expect(qr.status).toBe(200);
    expect(qr.json.svg).toStartWith("<svg");
    expect(qr.json.fingerprint).toMatch(/^[0-9a-f]{4}:/);

    const claim = await fetch(`${c.base}/api/pair/claim`, {
      method: "POST",
      headers: { "content-type": "application/json" },
      body: JSON.stringify({ code: qr.json.code, name: "Pixel test", platform: "android" }),
    });
    expect(claim.status).toBe(201);
    const claimed = await claim.json();
    const me = await fetch(`${c.base}/api/auth/me`, { headers: { authorization: `Bearer ${claimed.token}` } });
    expect(me.status).toBe(200);

    const again = await fetch(`${c.base}/api/pair/claim`, {
      method: "POST",
      headers: { "content-type": "application/json" },
      body: JSON.stringify({ code: qr.json.code }),
    });
    expect(again.status).toBe(409);

    const devices = await c.call("GET", "/api/devices");
    expect(devices.json.devices.map((d: any) => d.name)).toContain("Pixel test");
    const deviceId = devices.json.devices[0].id;
    expect((await c.call("DELETE", `/api/devices/${deviceId}`)).status).toBe(200);
    const revoked = await fetch(`${c.base}/api/auth/me`, { headers: { authorization: `Bearer ${claimed.token}` } });
    expect(revoked.status).toBe(401);
  });
});

describe("settings and backup", () => {
  test("design switch persists", async () => {
    const r = await c.call("PATCH", "/api/settings", { design: "trove", theme: "dark", scale: "stone" });
    expect(r.status).toBe(200);
    const me = await c.call("GET", "/api/auth/me");
    expect(me.json.settings.design).toBe("trove");
    expect(me.json.settings.theme).toBe("dark");
    await c.call("PATCH", "/api/settings", { design: "ink", theme: "system" });
  });

  test("a body that will not parse is refused, not treated as an empty patch", async () => {
    const before = (await c.call("GET", "/api/settings")).json.settings;
    const res = await c.raw("/api/settings", { method: "PATCH", headers: { "content-type": "application/json" }, body: "{not json" });
    expect(res.status).toBe(400);
    expect((await res.json()).error).toBe("bad_json");
    const after = (await c.call("GET", "/api/settings")).json.settings;
    expect(after).toEqual(before);
  });

  test("export-all is a zip with the index", async () => {
    const res = await c.raw("/api/settings/export-all");
    expect(res.status).toBe(200);
    const names = zipEntryNames(new Uint8Array(await res.arrayBuffer()));
    expect(names).toContain("index.json");
    expect(names).toContain("files.csv");
    expect(names).toContain("folders.csv");
    expect(names).toContain("shares.csv");
  });

  test("backup-all estimates and streams", async () => {
    const est = await c.call("GET", "/api/backup/all/estimate");
    expect(est.json.files).toBeGreaterThan(0);
    const res = await c.raw("/api/backup/all");
    expect(res.status).toBe(200);
    // the bytes, under the path each file lives at, not just a header
    expect(zipEntryNames(new Uint8Array(await res.arrayBuffer()))).toContain("photos/hello.txt");
  });
});

describe("storage numbers", () => {
  // The Storage card's "On disk" figure has to be the space the disk really
  // carries. A trashed blob still occupies it until the purge, so a summary that
  // leaves trash out prints a number nobody can reconcile with df.
  test("counts the bytes held by the trash in on-disk storage", async () => {
    const body = bytesOf("trash me: 27 bytes exactly\n");
    const up = await c.call("POST", "/api/files/raw?path=/&name=trash-me.txt", body);
    expect(up.status).toBe(201);
    const before = (await c.call("GET", "/api/settings")).json.storage;
    const del = await c.call("DELETE", "/api/files/" + up.json.file.id);
    expect(del.status).toBe(200);
    const after = (await c.call("GET", "/api/settings")).json.storage;
    expect(after.trash_files).toBe(before.trash_files + 1);
    expect(after.trash_bytes).toBe(before.trash_bytes + body.length);
    expect(after.stored_bytes).toBe(before.stored_bytes - body.length);
    // live logical bytes lose the file; the disk keeps its blob until the purge
    expect(after.logical_bytes).toBe(before.logical_bytes - body.length);
    expect(after.stored_bytes + after.trash_bytes).toBe(before.stored_bytes + before.trash_bytes);
  });
});

// A share row points at its file with a foreign key, so before this the delete was refused
// by SQLite and the person saw "the server hit an error": a file that had ever been shared
// could never be deleted for good, revoked or not.
describe("purging a file that has a link", () => {
  const makeFile = async (name: string) => {
    const up = await c.call("POST", `/api/files/raw?path=/&name=${name}`, bytesOf(`${name}\n`));
    return up.json.file.id as string;
  };
  const shareOf = async (fileId: string) => {
    const made = await c.call("POST", "/api/shares", { file_id: fileId });
    return made.json.share as { id: string; slug: string };
  };

  test("a revoked link does not stop the file being deleted for good", async () => {
    const id = await makeFile("revoked-then-purged.txt");
    const share = await shareOf(id);
    expect((await c.call("DELETE", `/api/shares/${share.id}`)).status).toBe(200);
    expect((await c.call("DELETE", `/api/files/${id}`)).status).toBe(200);

    const purge = await c.call("DELETE", `/api/trash/${id}`);
    expect(purge.status).toBe(200);

    const shares = await c.call("GET", "/api/shares");
    expect(shares.json.shares.map((s: any) => s.id)).not.toContain(share.id);
    const trash = await c.call("GET", "/api/trash");
    expect(trash.json.files.map((f: any) => f.id)).not.toContain(id);
  });

  test("a live link keeps the file, and the refusal says why", async () => {
    const id = await makeFile("live-then-purged.txt");
    const share = await shareOf(id);
    expect((await c.call("DELETE", `/api/files/${id}`)).status).toBe(200);

    const purge = await c.call("DELETE", `/api/trash/${id}`);
    expect(purge.status).toBe(409);
    expect(purge.json.error).toBe("has_live_share");
    expect(purge.json.message).toContain("Revoke the link first");

    const trash = await c.call("GET", "/api/trash");
    expect(trash.json.files.map((f: any) => f.id)).toContain(id);
    const shares = await c.call("GET", "/api/shares");
    expect(shares.json.shares.map((s: any) => s.id)).toContain(share.id);
    expect((await c.call("GET", `/api/share/${share.slug}`)).status).toBe(404);

    expect((await c.call("DELETE", `/api/shares/${share.id}`)).status).toBe(200);
    expect((await c.call("DELETE", `/api/trash/${id}`)).status).toBe(200);
  });

  test("empty trash removes the rest and names what it kept", async () => {
    const free = await makeFile("empty-trash-free.txt");
    const held = await makeFile("empty-trash-held.txt");
    const share = await shareOf(held);
    expect((await c.call("DELETE", `/api/files/${free}`)).status).toBe(200);
    expect((await c.call("DELETE", `/api/files/${held}`)).status).toBe(200);

    const emptied = await c.call("POST", "/api/trash/empty");
    expect(emptied.status).toBe(200);
    expect(emptied.json.kept_with_live_link.map((f: any) => f.id)).toEqual([held]);
    expect(emptied.json.message).toContain("empty-trash-held.txt");
    expect(emptied.json.message).toContain("Revoke the link");

    const trash = await c.call("GET", "/api/trash");
    const ids = trash.json.files.map((f: any) => f.id);
    expect(ids).toContain(held);
    expect(ids).not.toContain(free);

    await c.call("DELETE", `/api/shares/${share.id}`);
    expect((await c.call("DELETE", `/api/trash/${held}`)).status).toBe(200);
  });
});
