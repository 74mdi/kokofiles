import type { Ctx } from "../types.ts";

export type Handler = (ctx: Ctx) => Response | Promise<Response>;

type Route = { method: string; segs: string[]; handler: Handler; publicRoute: boolean };

export class Router {
  private routes: Route[] = [];

  add(method: string, pattern: string, handler: Handler, opts: { public?: boolean } = {}): void {
    this.routes.push({ method: method.toUpperCase(), segs: pattern.split("/").filter(Boolean), handler, publicRoute: !!opts.public });
  }

  get(pattern: string, handler: Handler, opts?: { public?: boolean }) { this.add("GET", pattern, handler, opts); }
  post(pattern: string, handler: Handler, opts?: { public?: boolean }) { this.add("POST", pattern, handler, opts); }
  put(pattern: string, handler: Handler, opts?: { public?: boolean }) { this.add("PUT", pattern, handler, opts); }
  patch(pattern: string, handler: Handler, opts?: { public?: boolean }) { this.add("PATCH", pattern, handler, opts); }
  delete(pattern: string, handler: Handler, opts?: { public?: boolean }) { this.add("DELETE", pattern, handler, opts); }

  match(method: string, pathname: string): { handler: Handler; params: Record<string, string>; publicRoute: boolean } | null {
    const parts = pathname.split("/").filter(Boolean);
    for (const r of this.routes) {
      if (r.method !== method.toUpperCase() && !(r.method === "GET" && method === "HEAD")) continue;
      const params: Record<string, string> = {};
      let ok = true;
      for (let i = 0; i < r.segs.length; i++) {
        const seg = r.segs[i];
        if (seg === "*") { params["*"] = parts.slice(i).join("/"); break; }
        const p = parts[i];
        if (p === undefined) { ok = false; break; }
        if (seg.startsWith(":")) { params[seg.slice(1)] = decodeURIComponent(p); continue; }
        if (seg !== p) { ok = false; break; }
        if (i === r.segs.length - 1 && parts.length > r.segs.length) { ok = false; break; }
      }
      if (ok && (r.segs.length === parts.length || r.segs[r.segs.length - 1] === "*")) return { handler: r.handler, params, publicRoute: r.publicRoute };
    }
    return null;
  }
}
