// Hash-free routing with the View Transitions API when the browser has it.
import { personMessage } from "./ui.ts";
type RouteContext = { params: Record<string, string>; query: URLSearchParams };
type RouteHandler = (outlet: HTMLElement, ctx: RouteContext) => void | Promise<void>;

type Route = { pattern: string; segments: string[]; handler: RouteHandler };

export class Router {
  private routes: Route[] = [];
  private outlet: HTMLElement | null = null;
  private current = "";

  on(pattern: string, handler: RouteHandler): void {
    this.routes.push({ pattern, segments: pattern.split("/").filter(Boolean), handler });
  }

  mount(outlet: HTMLElement): void {
    this.outlet = outlet;
    window.addEventListener("popstate", () => void this.render());
    document.addEventListener("click", (e) => {
      const link = (e.target as HTMLElement | null)?.closest("a[data-link]") as HTMLAnchorElement | null;
      if (!link) return;
      if (link.target === "_blank" || e.metaKey || e.ctrlKey || e.shiftKey) return;
      e.preventDefault();
      void this.navigate(link.getAttribute("href") ?? "/");
    });
  }

  async navigate(path: string, opts: { replace?: boolean } = {}): Promise<void> {
    if (path === location.pathname + location.search) return;
    if (opts.replace) history.replaceState(null, "", path);
    else history.pushState(null, "", path);
    await this.render();
  }

  async render(): Promise<void> {
    const outlet = this.outlet;
    if (!outlet) return;
    const path = location.pathname;
    const match = this.match(path);
    const run = async () => {
      outlet.replaceChildren();
      if (!match) {
        // A wrong address ended at a sentence with no way back into the app.
        const missing = document.createElement("div");
        missing.className = "p-10 text-center";
        const said = document.createElement("p");
        said.className = "text-[13px] mb-3";
        said.textContent = "That page does not exist.";
        const home = document.createElement("a");
        home.className = "kf-btn kf-btn-primary";
        home.href = "/files";
        home.textContent = "Open files";
        missing.append(said, home);
        outlet.append(missing);
        return;
      }
      // Every screen reads its data before it draws, so between the click and the answer
      // there was nothing at all on the page. A slow link looked like a dead one.
      const loading = document.createElement("div");
      loading.className = "p-10 text-center kf-mono text-[12px]";
      loading.style.color = "var(--kf-muted)";
      loading.setAttribute("data-kf-loading", "");
      loading.setAttribute("role", "status");
      loading.textContent = "Loading…";
      outlet.append(loading);
      try {
        await match.route.handler(outlet, { params: match.params, query: new URLSearchParams(location.search) });
        loading.remove();
        this.current = path;
      } catch (err) {
        loading.remove();
        // A screen that cannot load says so and offers a retry. A blank page
        // looks like the server is down when it is one bad record.
        const message = personMessage(err, "Something on this screen failed. Try again, and if it keeps happening, the server log will say why.");
        const panel = document.createElement("div");
        panel.className = "kf-card p-6 max-w-lg";
        const title = document.createElement("p");
        title.className = "kf-display text-[17px] mb-1";
        title.textContent = "This screen could not load";
        const detail = document.createElement("p");
        detail.className = "kf-mono text-[12px] break-words";
        detail.style.color = "var(--kf-muted)";
        detail.textContent = message;
        const retry = document.createElement("button");
        retry.className = "kf-btn kf-btn-primary mt-4";
        retry.textContent = "Try again";
        retry.addEventListener("click", () => void this.render());
        panel.append(title, detail, retry);
        outlet.replaceChildren(panel);
        console.error("view failed:", path, err);
      }
    };
    if (!document.startViewTransition || window.matchMedia("(prefers-reduced-motion: reduce)").matches) {
      await run();
      return;
    }
    // `finished` rejects when the browser skips or interrupts the transition, which is not a
    // failure: the DOM work already ran inside `run` and the page is correct either way.
    await (document.startViewTransition(run) as any).finished.catch(() => {});
  }

  private match(path: string): { route: Route; params: Record<string, string> } | null {
    const parts = path.split("/").filter(Boolean);
    for (const route of this.routes) {
      const params: Record<string, string> = {};
      let ok = true;
      for (let i = 0; i < route.segments.length; i++) {
        const seg = route.segments[i];
        if (seg === "*") { params["*"] = parts.slice(i).join("/"); break; }
        if (parts[i] === undefined) { ok = false; break; }
        if (seg.startsWith(":")) { params[seg.slice(1)] = decodeURIComponent(parts[i]); continue; }
        if (seg !== parts[i]) { ok = false; break; }
      }
      if (ok && (route.segments.length === parts.length || route.segments[route.segments.length - 1] === "*")) {
        return { route, params };
      }
    }
    return null;
  }
}
