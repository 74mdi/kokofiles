// Lazy thumbnails via ffmpeg. A type that has no thumbnail answers 415; a thumbnail that
// could not be made answers 503, because a missing or broken ffmpeg is not a property of
// the person's file.
import type { App } from "./types.ts";
import type { FileRow } from "./http/common.ts";
import { HttpError } from "./http/auth.ts";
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
  let code: number | null = null;
  let failure = "";
  try {
    const proc = Bun.spawn([app.cfg.storage.ffmpeg, ...args], { stdout: "ignore", stderr: "ignore" });
    const timer = setTimeout(() => proc.kill(), 15000);
    code = await proc.exited;
    clearTimeout(timer);
  } catch (err) {
    failure = err instanceof Error ? err.message : String(err);
  }
  if (code === 0 && existsSync(out)) return out;
  console.warn(`[kfiles] no thumbnail for ${file.name} (${file.mime}): ${failure || `ffmpeg exited ${code}`}`);
  throw new HttpError(503, "thumb_failed", "KFiles could not make a thumbnail for this file. Check that ffmpeg is installed and can read it.");
}
