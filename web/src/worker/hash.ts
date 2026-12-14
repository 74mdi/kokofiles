// Runs in a worker: hashes a File in 4 MB slices so the main thread stays responsive.
import { Sha256, toHex } from "../sha256.ts";

self.onmessage = async (event: MessageEvent) => {
  const { file } = event.data as { file: File };
  const hasher = new Sha256();
  const step = 4 * 1024 * 1024;
  try {
    for (let offset = 0; offset < file.size; offset += step) {
      const slice = new Uint8Array(await file.slice(offset, offset + step).arrayBuffer());
      hasher.update(slice);
      (self as unknown as Worker).postMessage({ type: "progress", hashed: Math.min(offset + slice.length, file.size) });
    }
    (self as unknown as Worker).postMessage({ type: "done", sha256: toHex(hasher.digest()) });
  } catch (err) {
    // The person cannot act on "Cannot read properties of null": the detail goes to the
    // console and the screen gets a sentence about what to do.
    console.error("[kfiles] hash worker failed:", err);
    (self as unknown as Worker).postMessage({ type: "error", message: "This browser could not read the file to hash it." });
  }
};
