import type { App } from "./types.ts";
import { registerAuthRoutes } from "./http/authroutes.ts";
import { registerFileRoutes } from "./http/files.ts";
import { registerUploadRoutes } from "./http/upload.ts";
import { registerShareRoutes } from "./http/shares.ts";
import { registerWebhookRoutes } from "./http/webhooks.ts";
import { registerPairRoutes } from "./http/pair.ts";
import { registerSettingsRoutes } from "./http/settings.ts";
import { jsonResponse } from "./util.ts";

const VERSION = "0.1.0";
const started = Date.now();

export function registerRoutes(app: App): void {
  app.router.get("/api/health", () => jsonResponse({
    ok: true,
    product: "KFiles",
    version: VERSION,
    uptime_s: Math.floor((Date.now() - started) / 1000),
    rss_bytes: process.memoryUsage.rss(),
  }), { public: true });

  registerAuthRoutes(app);
  registerFileRoutes(app);
  registerUploadRoutes(app);
  registerShareRoutes(app);
  registerWebhookRoutes(app);
  registerPairRoutes(app);
  registerSettingsRoutes(app);
}
