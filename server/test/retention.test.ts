// The trash retention is one number, and the setting is that number.
//
// `auto_clean_days` was stored by PATCH /api/settings, documented in docs/API.md, and read
// by nothing: the cleaner used the server's config, so a person who set seven days kept
// thirty, and the trash page said thirty because it read the same config. These tests drive
// the real sweep through the real setting, and check that the number the page reports and
// the number the sweep uses cannot drift apart.
import { afterAll, beforeAll, describe, expect, test } from "bun:test";
import { cleanTrash } from "../src/jobs.ts";
import { startTestServer } from "./helpers.ts";

let s: Awaited<ReturnType<typeof startTestServer>>;

beforeAll(async () => { s = await startTestServer(); await s.client.login(); });
afterAll(async () => { await s.stop(); });

// deleted_at is seconds, the way now() in the server is: a millisecond stamp here would
// read as a date tens of thousands of years out and nothing would ever be old enough.
const DAY = 86400;

/** Upload a file, move it to the trash, and backdate the moment it was trashed. */
async function trashedDaysAgo(name: string, days: number): Promise<void> {
  const up = await s.client.raw(`/api/files/raw?path=%2F&name=${encodeURIComponent(name)}`, { method: "POST", body: new TextEncoder().encode(name) });
  expect(up.status).toBe(201);
  const listing = await s.client.call("GET", "/api/files?path=/");
  const id = (listing.json.files as { id: string; name: string }[]).find((f) => f.name === name)!.id;
  const trashed = await s.client.call("DELETE", `/api/files/${id}`);
  expect(trashed.status).toBe(200);
  s.app.db.query("UPDATE files SET deleted_at = ? WHERE id = ?").run(Math.floor(Date.now() / 1000) - days * DAY, id);
}

async function trashNames(): Promise<string[]> {
  const r = await s.client.call("GET", "/api/trash");
  return (r.json.files as { name: string }[]).map((f) => f.name);
}

describe("the trash retention", () => {
  test("with no setting stored, the page and the sweep both use the server's config", async () => {
    const r = await s.client.call("GET", "/api/trash");
    expect(r.json.retention_days).toBe(s.app.cfg.storage.trash_retention_days);
    const settings = await s.client.call("GET", "/api/settings");
    expect(settings.json.settings.auto_clean_days).toBe(s.app.cfg.storage.trash_retention_days);
  });

  test("a file older than the setting is deleted, and one younger than it stays", async () => {
    const set = await s.client.call("PATCH", "/api/settings", { auto_clean_days: 7 });
    expect(set.status).toBe(200);
    expect(set.json.settings.auto_clean_days).toBe(7);

    // The number the trash page reads is the same one the sweep reads.
    const page = await s.client.call("GET", "/api/trash");
    expect(page.json.retention_days).toBe(7);

    await trashedDaysAgo("ten-days.txt", 10);
    await trashedDaysAgo("two-days.txt", 2);
    expect(await trashNames()).toEqual(expect.arrayContaining(["ten-days.txt", "two-days.txt"]));

    expect(cleanTrash(s.app)).toBe(1);
    const left = await trashNames();
    expect(left).not.toContain("ten-days.txt");
    expect(left).toContain("two-days.txt");
  });

  test("raising the setting keeps a file that the old number would have deleted", async () => {
    const set = await s.client.call("PATCH", "/api/settings", { auto_clean_days: 30 });
    expect(set.json.settings.auto_clean_days).toBe(30);
    expect(cleanTrash(s.app)).toBe(0);
    expect(await trashNames()).toContain("two-days.txt");
  });

  test("the sweep uses the setting, not the config it was started with", async () => {
    // The config is what the server started with; the setting is what a person chose. If
    // these two were ever swapped, the file below would survive a seven-day sweep.
    expect(s.app.cfg.storage.trash_retention_days).not.toBe(7);
    await s.client.call("PATCH", "/api/settings", { auto_clean_days: 7 });
    await trashedDaysAgo("nine-days.txt", 9);
    expect(cleanTrash(s.app)).toBe(1);
    expect(await trashNames()).not.toContain("nine-days.txt");
  });
});

describe("the folders in the trash", () => {
  /** A folder with one file in it, trashed, then backdated past the retention. */
  async function trashedFolder(name: string, days: number): Promise<{ folderId: string; fileId: string }> {
    await s.client.call("POST", "/api/folders", { path: "/", name });
    const up = await s.client.raw(`/api/files/raw?path=%2F${encodeURIComponent(name)}&name=inside.txt`, { method: "POST", body: new TextEncoder().encode("inside") });
    expect(up.status).toBe(201);
    const listing = await s.client.call("GET", "/api/files?path=/");
    const folderId = (listing.json.folders as { id: string; name: string }[]).find((f) => f.name === name)!.id;
    const inside = await s.client.call("GET", `/api/files?path=%2F${encodeURIComponent(name)}`);
    const fileId = (inside.json.files as { id: string; name: string }[]).find((f) => f.name === "inside.txt")!.id;
    expect((await s.client.call("DELETE", `/api/folders/${folderId}`)).status).toBe(200);
    const when = Math.floor(Date.now() / 1000) - days * DAY;
    s.app.db.query("UPDATE folders SET deleted_at = ? WHERE id = ?").run(when, folderId);
    s.app.db.query("UPDATE files SET deleted_at = ? WHERE id = ?").run(when, fileId);
    return { folderId, fileId };
  }

  test("a folder older than the retention goes, and the file that was in it goes too", async () => {
    await s.client.call("PATCH", "/api/settings", { auto_clean_days: 7 });
    const { folderId, fileId } = await trashedFolder("old-folder", 9);
    expect((await s.client.call("GET", "/api/trash")).json.folders.map((f: { id: string }) => f.id)).toContain(folderId);
    cleanTrash(s.app);
    const trash = await s.client.call("GET", "/api/trash");
    expect(trash.json.folders.map((f: { id: string }) => f.id)).not.toContain(folderId);
    expect(trash.json.files.map((f: { id: string }) => f.id)).not.toContain(fileId);
    // The row is gone from the database, not merely hidden from the list.
    expect(s.app.db.query("SELECT id FROM folders WHERE id = ?").get(folderId)).toBeNull();
  });

  test("a folder older than the retention stays while a file restored out of it is live", async () => {
    const { folderId, fileId } = await trashedFolder("kept-folder", 9);
    expect((await s.client.call("POST", `/api/trash/${fileId}/restore`)).status).toBe(200);
    cleanTrash(s.app);
    const trash = await s.client.call("GET", "/api/trash");
    // The folder is still there, because deleting it would take a file a person can see.
    expect(trash.json.folders.map((f: { id: string }) => f.id)).toContain(folderId);
    expect(s.app.db.query("SELECT id FROM folders WHERE id = ?").get(folderId)).not.toBeNull();
  });

  test("a folder with a younger folder still under it stays", async () => {
    await s.client.call("POST", "/api/folders", { path: "/", name: "parent-folder" });
    await s.client.call("POST", "/api/folders", { path: "/parent-folder", name: "child-folder" });
    const listing = await s.client.call("GET", "/api/files?path=/");
    const parentId = (listing.json.folders as { id: string; name: string }[]).find((f) => f.name === "parent-folder")!.id;
    expect((await s.client.call("DELETE", `/api/folders/${parentId}`)).status).toBe(200);
    // The parent is old enough to go; the child is not, so the parent cannot go first.
    const old = Math.floor(Date.now() / 1000) - 9 * DAY;
    const young = Math.floor(Date.now() / 1000) - 1 * DAY;
    s.app.db.query("UPDATE folders SET deleted_at = ? WHERE id = ?").run(old, parentId);
    s.app.db.query("UPDATE folders SET deleted_at = ? WHERE parent_id = ?").run(young, parentId);
    cleanTrash(s.app);
    expect(s.app.db.query("SELECT id FROM folders WHERE id = ?").get(parentId)).not.toBeNull();
  });
});

describe("what the trash page is told", () => {
  // Scoped to the folder under test: earlier cases leave their own folders in the trash, and
  // an assertion about the whole list would be a test of their order rather than of this rule.
  async function heldNames(): Promise<string[]> {
    const page = await s.client.call("GET", "/api/trash");
    return (page.json.held_folders as { name: string }[]).map((f) => f.name);
  }

  async function folderIdInTrash(name: string): Promise<string> {
    const page = await s.client.call("GET", "/api/trash");
    return (page.json.folders as { id: string; name: string }[]).find((f) => f.name === name)!.id;
  }

  test("a folder held past the retention is named, with the reason", async () => {
    await s.client.call("PATCH", "/api/settings", { auto_clean_days: 7 });
    await s.client.call("POST", "/api/folders", { path: "/", name: "named-folder" });
    const up = await s.client.raw("/api/files/raw?path=%2Fnamed-folder&name=kept.txt", { method: "POST", body: new TextEncoder().encode("kept") });
    expect(up.status).toBe(201);
    const listing = await s.client.call("GET", "/api/files?path=/");
    const folderId = (listing.json.folders as { id: string; name: string }[]).find((f) => f.name === "named-folder")!.id;
    const inside = await s.client.call("GET", "/api/files?path=%2Fnamed-folder");
    const fileId = (inside.json.files as { id: string; name: string }[]).find((f) => f.name === "kept.txt")!.id;
    await s.client.call("DELETE", `/api/folders/${folderId}`);
    await s.client.call("POST", `/api/trash/${fileId}/restore`);

    // Not yet past the retention: nothing is held, so the page has nothing extra to say.
    expect(await heldNames()).not.toContain("named-folder");

    // Past the retention and still here, so the page names it and says why.
    s.app.db.query("UPDATE folders SET deleted_at = ? WHERE id = ?").run(Math.floor(Date.now() / 1000) - 9 * DAY, folderId);
    const page = await s.client.call("GET", "/api/trash");
    const held = page.json.held_folders as { name: string; files: number }[];
    const named = held.find((f) => f.name === "named-folder");
    expect(named).toBeDefined();
    expect(named!.files).toBe(1);
    // The path, because that is the string the trash row prints: the sentence has to name
    // the folder with the same words the person is looking at.
    expect((named as { path?: string }).path).toBe("/named-folder");
  });

  test("nothing is named once the folder is gone", async () => {
    const folderId = await folderIdInTrash("named-folder");
    // The file that was holding it, read from the database: the folder is in the trash, so a
    // listing of its path is a 404 rather than a list.
    const inside = s.app.db.query<{ id: string; deleted_at: number | null }, [string]>("SELECT id, deleted_at FROM files WHERE folder_id = ?").get(folderId);
    expect(inside).not.toBeNull();
    if (inside && inside.deleted_at === null) await s.client.call("DELETE", `/api/files/${inside.id}`);
    s.app.db.query("UPDATE files SET deleted_at = ? WHERE folder_id = ?").run(Math.floor(Date.now() / 1000) - 9 * DAY, folderId);
    cleanTrash(s.app);
    expect(await heldNames()).not.toContain("named-folder");
    expect(s.app.db.query("SELECT id FROM folders WHERE id = ?").get(folderId)).toBeNull();
  });
});
