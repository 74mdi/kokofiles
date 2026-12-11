// Lazy thumbnails via ffmpeg. If ffmpeg is missing the API says so instead of failing the file.
import type { App } from "./types.ts";
import type { FileRow } from "./http/common.ts";
import { isImageMime, isVideoMime } from "./util.ts";
import { existsSync, mkdirSync } from "node:fs";
import { join } from "node:path";

export async function thumbFor(app: App, file: FileRow): Promise<string | null> {
  if (!app.cfg.storage.thumbnails) return null;
  if (!isImageMime(file.mime) && !isVideoMime(file.mime)) return null;
  const out = join(app.dirs.thumbs, `${file.sha256}_320.jpg`);
  if (existsSync(out)) return out;
  mkdirSync(app.dirs.thumbs, { recursive: true });
  const src = app.blobs.blobPath(file.sha256);
  const args = isVideoMime(file.mime)
    ? ["-y", "-ss", "1", "-i", src, "-vf", "scale=320:-1", "-frames:v", "1", "-q:v", "4", out]
    : ["-y", "-i", src, "-vf", "scale='min(320,iw)':-1", "-frames:v", "1", "-q:v", "4", out];
  try {
    const proc = Bun.spawn([app.cfg.storage.ffmpeg, ...args], { stdout: "ignore", stderr: "ignore" });
    const timer = setTimeout(() => proc.kill(), 15000);
    const code = await proc.exited;
    clearTimeout(timer);
    if (code !== 0 || !existsSync(out)) return null;
    return out;
  } catch {
    return null;
  }
}
