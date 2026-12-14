// Chunked, resumable uploads: hash in a worker, register, send 4 MiB chunks, resume after a reload.
import { api } from "./api.ts";
import { toHex } from "./sha256.ts";
import { personMessage } from "./ui.ts";

type UploadState = "queued" | "hashing" | "uploading" | "done" | "error";

export type UploadItem = {
  key: string;
  file: File;
  name: string;
  path: string;
  size: number;
  state: UploadState;
  hashed: number;
  sent: number;
  chunkCount: number;
  chunkSize: number;
  error?: string;
  deduped?: boolean;
  savedBytes?: number;
  uploadId?: string;
  resumed?: boolean;
  /** Something the person should know about this transfer, in their words. */
  notice?: string;
};

type Listener = (items: UploadItem[]) => void;

const STORAGE_KEY = "kf-pending-uploads";
const CHUNK = 4 * 1024 * 1024;

function keyFor(path: string, file: File): string {
  return `${path}\u0000${file.name}\u0000${file.size}\u0000${file.lastModified}`;
}

/** The record that lets a reload pick an upload up where it stopped. `null` means the
 *  record could not be read, which is not the same as no record: the difference is a
 *  resumed transfer and one that starts again. */
function readPending(): Record<string, string> | null {
  try {
    const raw = localStorage.getItem(STORAGE_KEY) ?? "{}";
    const parsed = JSON.parse(raw);
    return parsed && typeof parsed === "object" ? parsed : null;
  } catch { return null; }
}
/** False when the browser refused to store it - a full quota, or storage blocked in
 *  private mode - which means this transfer cannot be resumed after a reload. */
function writePending(map: Record<string, string>): boolean {
  try { localStorage.setItem(STORAGE_KEY, JSON.stringify(map)); return true; } catch { return false; }
}

function hashFile(file: File, onProgress: (hashed: number) => void): Promise<string> {
  return new Promise((resolve, reject) => {
    const worker = new Worker("/assets/hash.js");
    worker.onmessage = (event: MessageEvent) => {
      const data = event.data as { type: string; hashed?: number; sha256?: string; message?: string };
      if (data.type === "progress") onProgress(data.hashed ?? 0);
      else if (data.type === "done") { worker.terminate(); resolve(data.sha256!); }
      else if (data.type === "error") { worker.terminate(); reject(new Error(data.message)); }
    };
    // A worker error is a bug in this page, not something the person can act on.
    worker.onerror = (err) => { worker.terminate(); console.error("[kfiles] hash worker failed:", err.message); reject(new Error("This browser could not read the file to hash it.")); };
    worker.postMessage({ file });
  });
}

async function chunkHash(blob: Blob): Promise<string> {
  const buf = await blob.arrayBuffer();
  return toHex(new Uint8Array(await crypto.subtle.digest("SHA-256", buf)));
}

export class Uploads {
  items: UploadItem[] = [];
  private listeners = new Set<Listener>();
  private running = false;

  subscribe(fn: Listener): () => void {
    this.listeners.add(fn);
    fn(this.items);
    return () => this.listeners.delete(fn);
  }

  private emit(): void {
    for (const fn of this.listeners) fn([...this.items]);
  }

  enqueue(files: File[], path: string): void {
    for (const file of files) {
      const key = keyFor(path, file);
      if (this.items.some((i) => i.key === key && i.state !== "done" && i.state !== "error")) continue;
      this.items.push({
        key, file, name: file.name, path, size: file.size, state: "queued",
        hashed: 0, sent: 0, chunkCount: Math.max(1, Math.ceil(file.size / CHUNK)), chunkSize: CHUNK,
      });
    }
    this.emit();
    void this.pump();
  }

  clearFinished(): void {
    this.items = this.items.filter((i) => i.state === "uploading" || i.state === "hashing" || i.state === "queued");
    this.emit();
  }

  private async pump(): Promise<void> {
    if (this.running) return;
    this.running = true;
    try {
      for (;;) {
        const next = this.items.find((i) => i.state === "queued");
        if (!next) break;
        await this.runOne(next);
      }
    } finally {
      this.running = false;
      this.emit();
    }
  }

  private async runOne(item: UploadItem): Promise<void> {
    // The only notice that stops being true when the transfer lands: the file is on the
    // server, so nothing can be lost by closing the tab. The others record what happened.
    let resumeWarning = false;
    try {
      item.state = "hashing";
      item.hashed = 0;
      this.emit();
      const sha256 = await hashFile(item.file, (hashed) => { item.hashed = hashed; this.emit(); });

      const stored = readPending();
      const pending = stored ?? {};
      if (stored === null) {
        item.notice = "this browser's saved progress record could not be read, so this file starts from the beginning";
      }
      let uploadId: string | undefined = pending[item.key];
      let startChunk = 0;

      if (uploadId) {
        try {
          const state = await api.uploadState(uploadId);
          if (state.status === "open") {
            startChunk = state.received.length ? Math.max(...state.received) + 1 : 0;
            item.resumed = state.received.length > 0;
            item.sent = state.received.length * state.chunk_size;
            item.chunkCount = state.chunk_count;
            item.chunkSize = state.chunk_size;
          } else {
            uploadId = undefined;
          }
        } catch (err) {
          // The lookup failed, so this transfer starts at the first chunk. Say so: an
          // upload that silently begins again reads as lost progress.
          item.notice = `could not read the upload's progress (${personMessage(err, "the server did not answer usefully")}); sending from the start`;
          uploadId = undefined;
        }
      }

      if (!uploadId) {
        const init = await api.initUpload({
          path: item.path, name: item.name, size: item.size, sha256, chunk_size: CHUNK,
        });
        uploadId = init.id;
        item.chunkCount = init.chunk_count;
        item.chunkSize = init.chunk_size;
        pending[item.key] = uploadId;
        // The drop zone promises that dropping the same file again continues from the last
        // chunk kept. That promise needs this record: without it a reload starts at zero, so
        // say so now rather than after the work is lost.
        if (!writePending(pending)) {
          item.notice = "this browser would not save the transfer's progress, so it cannot be resumed after a reload; keep this tab open until it finishes";
          resumeWarning = true;
        }
      }

      item.uploadId = uploadId;
      item.state = "uploading";
      this.emit();

      for (let n = startChunk; n < item.chunkCount; n++) {
        const start = n * item.chunkSize;
        const blob = item.file.slice(start, Math.min(start + item.chunkSize, item.size));
        const hash = await chunkHash(blob);
        await api.putChunk(uploadId, n, blob, hash);
        item.sent = Math.min(start + blob.size, item.size);
        this.emit();
      }

      const done = await api.finishUpload(uploadId);
      item.state = "done";
      if (resumeWarning) item.notice = undefined;
      item.deduped = done.deduped;
      item.savedBytes = done.saved_bytes;
      const map = readPending() ?? {};
      delete map[item.key];
      writePending(map);
      this.emit();
    } catch (err) {
      item.state = "error";
      item.error = personMessage(err, "The upload failed. Try again.");
      this.emit();
    }
  }
}

export const uploads = new Uploads();
