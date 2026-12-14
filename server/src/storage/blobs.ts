// Content-addressed blob store plus a hard-linked, human-browsable tree.
import { mkdirSync, rmSync, existsSync, statSync, renameSync, linkSync, copyFileSync } from "node:fs";
import { dirname, join } from "node:path";

export class BlobStore {
  constructor(readonly root: string, readonly treeRoot: string) {}

  blobPath(sha: string): string {
    return join(this.root, sha.slice(0, 2), sha.slice(2, 4), sha);
  }

  async has(sha: string): Promise<boolean> {
    return Bun.file(this.blobPath(sha)).exists();
  }

  /** Move a verified temp file into the store. Returns whether the bytes were already stored. */
  async commit(tmpPath: string, sha: string): Promise<{ deduped: boolean; size: number }> {
    const dest = this.blobPath(sha);
    const size = statSync(tmpPath).size;
    if (existsSync(dest)) {
      // The name is the sha of the bytes, so two files with that name should be the same
      // bytes. They are not if a crash, a full disk or a killed process left the blob short
      // under the right name: trusting the name then hands every reader of that file a
      // truncated copy for good, and the upload that could have repaired it is thrown away.
      // The temp file is already verified against this sha, so the length is the check.
      const stored = statSync(dest).size;
      if (stored === size) {
        rmSync(tmpPath, { force: true });
        return { deduped: true, size };
      }
      console.error(`[kfiles] stored blob ${sha} is ${stored} bytes, expected ${size}: replacing it with the verified upload`);
    }
    try {
      mkdirSync(dirname(dest), { recursive: true });
      try {
        renameSync(tmpPath, dest);
      } catch {
        // a different filesystem, or a store that cannot be written: copy instead
        copyFileSync(tmpPath, dest);
        rmSync(tmpPath, { force: true });
      }
    } catch (err) {
      // never leave a half-committed temp file behind when the store refuses the write
      rmSync(tmpPath, { force: true });
      throw err;
    }
    return { deduped: false, size };
  }

  treePath(userId: string, folderPath: string, name: string): string {
    const clean = folderPath.replace(/^\/+/, "");
    return join(this.treeRoot, userId, clean, name);
  }

  /** Hard-link the blob into the folder tree so the data dir stays browsable outside KFiles. */
  async link(userId: string, folderPath: string, name: string, sha: string): Promise<string> {
    const target = this.treePath(userId, folderPath, name);
    mkdirSync(dirname(target), { recursive: true });
    if (existsSync(target)) rmSync(target, { force: true });
    try {
      linkSync(this.blobPath(sha), target);
    } catch {
      copyFileSync(this.blobPath(sha), target);
    }
    return target;
  }

  async unlink(userId: string, folderPath: string, name: string): Promise<void> {
    rmSync(this.treePath(userId, folderPath, name), { force: true });
  }
}
