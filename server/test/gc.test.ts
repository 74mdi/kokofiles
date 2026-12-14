// The rule the blob GC follows, tested without the race it exists to survive.
//
// An upload commits its blob and only then inserts the row that points at it, so a pass that
// lands between those two statements sees a live blob with no reference. The rule is a grace
// window, and the rule is what these tests check: young and unreferenced stays, old and
// unreferenced goes, and referenced never goes whatever its age.
import { afterAll, beforeAll, describe, expect, test } from "bun:test";
import { existsSync, mkdirSync, utimesSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { collectUnreferencedBlobs } from "../src/jobs.ts";
import { startTestServer } from "./helpers.ts";

let s: Awaited<ReturnType<typeof startTestServer>>;

beforeAll(async () => { s = await startTestServer(); await s.client.login(); });
afterAll(async () => { await s.stop(); });

const HOUR = 3600 * 1000;

/** A blob file with the shape the store uses: <root>/<2>/<2>/<64 hex>. */
function strayBlob(ageMs: number): string {
  const sha = Array.from({ length: 64 }, (_, i) => "0123456789abcdef"[(i * 7 + ageMs) % 16]).join("");
  const path = join(s.app.dirs.files, sha.slice(0, 2), sha.slice(2, 4), sha);
  mkdirSync(join(s.app.dirs.files, sha.slice(0, 2), sha.slice(2, 4)), { recursive: true });
  writeFileSync(path, new Uint8Array(1024));
  const when = (Date.now() - ageMs) / 1000;
  utimesSync(path, when, when);
  return path;
}

describe("the blob GC", () => {
  test("leaves a just-written blob alone even with nothing pointing at it", () => {
    const young = strayBlob(5_000);
    expect(collectUnreferencedBlobs(s.app)).toBe(0);
    expect(existsSync(young)).toBe(true);
  });

  test("removes an unreferenced blob once it is older than the window", () => {
    const old = strayBlob(2 * HOUR);
    expect(collectUnreferencedBlobs(s.app)).toBe(1);
    expect(existsSync(old)).toBe(false);
  });

  test("never removes a blob a file row points at, however old", async () => {
    const data = new Uint8Array(2048);
    for (let i = 0; i < data.length; i++) data[i] = (i * 11 + 2) % 251;
    const up = await s.client.raw("/api/files/raw?path=%2F&name=kept.bin", { method: "POST", body: data });
    expect(up.status).toBe(201);
    const listing = await s.client.call("GET", "/api/files?path=/");
    const sha = (listing.json.files as { name: string; sha256: string }[]).find((f) => f.name === "kept.bin")!.sha256;
    const path = join(s.app.dirs.files, sha.slice(0, 2), sha.slice(2, 4), sha);
    const when = (Date.now() - 2 * HOUR) / 1000;
    utimesSync(path, when, when);
    collectUnreferencedBlobs(s.app);
    expect(existsSync(path)).toBe(true);
  });
});
