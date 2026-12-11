import type { Config } from "./config.ts";
import type { DB } from "./db.ts";
import type { BlobStore } from "./storage/blobs.ts";
import type { Router } from "./http/router.ts";

export type User = { id: string; username: string; is_owner: number };

export type Ctx = {
  req: Request;
  url: URL;
  params: Record<string, string>;
  user?: User;
  authKind: "session" | "token" | "none";
  app: App;
};

export type App = {
  cfg: Config;
  db: DB;
  blobs: BlobStore;
  router: Router;
  dirs: { root: string; files: string; tree: string; tmp: string; thumbs: string; db: string };
  handle(req: Request): Promise<Response>;
  emit(type: string, data: Record<string, unknown>): void;
};
