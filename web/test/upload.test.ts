// The upload state machine: the part of the client where a wrong transition loses a file
// or lies about progress. Hashing runs in a worker and the network calls live on `api`, so
// both are replaced here with the smallest fakes that behave like the real thing.
import { afterEach, beforeEach, describe, expect, test } from "bun:test";
import { api } from "../src/api.ts";
import { Uploads, type UploadItem } from "../src/upload.ts";

const realApi = { ...api };
const realWorker = globalThis.Worker;
const realStorage = (globalThis as any).localStorage;

let store: Map<string, string>;
let workerSha = "sha-of-the-bytes";
let calls: string[];

class FakeWorker {
  onmessage: ((e: { data: unknown }) => void) | null = null;
  onerror: ((e: { message: string }) => void) | null = null;
  postMessage(): void {
    queueMicrotask(() => this.onmessage?.({ data: { type: "done", sha256: workerSha } }));
  }
  terminate(): void {}
}

function file(name: string, size: number): File {
  return new File([new Uint8Array(size)], name, { lastModified: 1 });
}

function item(over: Partial<UploadItem> = {}): UploadItem {
  return {
    key: "k", file: file("a.bin", 4), name: "a.bin", path: "/", size: 4, state: "queued",
    hashed: 0, sent: 0, chunkCount: 1, chunkSize: 4, ...over,
  };
}

function withPending(map: Record<string, string>): void {
  store.set("kf-pending-uploads", JSON.stringify(map));
}

beforeEach(() => {
  store = new Map();
  calls = [];
  workerSha = "sha-of-the-bytes";
  (globalThis as any).Worker = FakeWorker as unknown as typeof Worker;
  (globalThis as any).localStorage = {
    getItem: (k: string) => store.get(k) ?? null,
    setItem: (k: string, v: string) => { store.set(k, v); },
    removeItem: (k: string) => { store.delete(k); },
  };
  (api as any).initUpload = async (body: any) => {
    calls.push(`init:${body.name}`);
    return { id: "up-1", chunk_count: 1, chunk_size: 4 };
  };
  (api as any).putChunk = async (_id: string, n: number) => { calls.push(`chunk:${n}`); };
  (api as any).finishUpload = async () => { calls.push("finish"); return { deduped: false, saved_bytes: 0 }; };
  (api as any).uploadState = async () => ({ status: "open", received: [], chunk_count: 1, chunk_size: 4 });
});

afterEach(() => {
  Object.assign(api, realApi);
  (globalThis as any).Worker = realWorker;
  (globalThis as any).localStorage = realStorage;
});

async function settle(uploads: Uploads): Promise<void> {
  for (let i = 0; i < 50; i += 1) {
    const busy = uploads.items.some((i2) => i2.state === "queued" || i2.state === "hashing" || i2.state === "uploading");
    if (!busy) return;
    await new Promise((r) => setTimeout(r, 5));
  }
}

describe("a fresh upload", () => {
  test("goes from queued to done and sends the one chunk it has", async () => {
    const uploads = new Uploads();
    uploads.enqueue([file("a.bin", 4)], "/");
    await settle(uploads);
    expect(uploads.items[0].state).toBe("done");
    expect(calls).toEqual(["init:a.bin", "chunk:0", "finish"]);
  });

  test("remembers the upload id while it runs and forgets it when it finishes", async () => {
    const uploads = new Uploads();
    uploads.enqueue([file("a.bin", 4)], "/");
    await settle(uploads);
    expect(store.get("kf-pending-uploads")).toBe("{}");
  });

  test("the same file queued twice is one transfer", async () => {
    const uploads = new Uploads();
    const f = file("a.bin", 4);
    uploads.enqueue([f], "/");
    uploads.enqueue([f], "/");
    expect(uploads.items).toHaveLength(1);
    await settle(uploads);
  });
});

describe("an upload that was interrupted", () => {
  test("resumes from the chunk after the last one the server has", async () => {
    const uploads = new Uploads();
    // A previous page load registered this file and got the first two chunks in.
    withPending({ k: "up-old" });
    (api as any).uploadState = async () => ({ status: "open", received: [0, 1], chunk_count: 4, chunk_size: 4 });
    uploads.items = [item({ key: "k", file: file("a.bin", 16), size: 16 })];
    await (uploads as any).pump();
    expect(calls).not.toContain("init:a.bin");
    expect(calls).toEqual(["chunk:2", "chunk:3", "finish"]);
    expect(uploads.items[0].resumed).toBe(true);
    expect(uploads.items[0].sent).toBe(16);
  });

  test("when the progress cannot be read it says so instead of quietly starting over", async () => {
    const uploads = new Uploads();
    (api as any).uploadState = async () => { throw new Error("the server said 500"); };
    withPending({ "k": "up-old" });
    uploads.items = [item({ key: "k" })];
    await (uploads as any).pump();
    expect(uploads.items[0].state).toBe("done");
    expect(uploads.items[0].notice).toContain("could not read the upload's progress");
    expect(uploads.items[0].notice).toContain("the server said 500");
    expect(calls[0]).toBe("init:a.bin");
  });
});

describe("an upload that fails", () => {
  test("lands in error with the server's sentence, and does not claim to be done", async () => {
    const uploads = new Uploads();
    (api as any).putChunk = async () => { throw new Error("The disk is full."); };
    uploads.enqueue([file("a.bin", 4)], "/");
    await settle(uploads);
    expect(uploads.items[0].state).toBe("error");
    expect(uploads.items[0].error).toBe("The disk is full.");
  });
});

describe("clearing finished transfers", () => {
  test("keeps what is still moving and drops the rest", () => {
    const uploads = new Uploads();
    uploads.items = [item({ key: "a", state: "done" }), item({ key: "b", state: "error" }), item({ key: "c", state: "uploading" })];
    uploads.clearFinished();
    expect(uploads.items.map((i) => i.key)).toEqual(["c"]);
  });
});
