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
