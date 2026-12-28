// Shell: rail on desktop, bottom nav on phones, and the route table.
import { api, setUnauthorizedHandler } from "./api.ts";
import { Router } from "./router.ts";
import { applyAppearance, loadSession, saveSettings, store } from "./state.ts";
import { copyText, countOf, failureNotice, formatBytes, h, icon, mountNotices, toast } from "./ui.ts";
import { filesView } from "./views/files.ts";
import { sharesView } from "./views/shares.ts";
import { webhooksView } from "./views/webhooks.ts";
import { connectView } from "./views/connect.ts";
import { trashView } from "./views/trash.ts";
import { settingsView } from "./views/settings.ts";
import { shareView } from "./views/share.ts";
import { renderLogin } from "./views/login.ts";

const NAV = [
  { href: "/files", label: "Files", icon: "files" },
  { href: "/shares", label: "Shares", icon: "share" },
  { href: "/webhooks", label: "Webhooks", icon: "webhook" },
  { href: "/connect", label: "Connect phone", icon: "phone" },
  { href: "/trash", label: "Trash", icon: "trash" },
  { href: "/settings", label: "Settings", icon: "settings" },
];

const router = new Router();
let rejectionHookInstalled = false;

export function nav(href: string): void {
  void router.navigate(href);
}

/** Copy, then say which of the two happened: a "copied" toast that lied is worse than none. */
export async function copyAndSay(text: string, done: string): Promise<void> {
  const copied = await copyText(text);
  toast(copied ? done : "Could not copy: select it and copy by hand", { tone: copied ? "ok" : "bad" });
}

export function refreshChrome(): void {
  const storageEl = document.querySelector<HTMLElement>("[data-storage-summary]");
  if (storageEl) {
    // One file read "1 files": the count and the noun agree now, the way every other
    // count on the site does (countOf in ui.ts).
    storageEl.textContent = `${countOf(store.storage.files, "file")} · ${formatBytes(store.storage.logical_bytes)}`;
  }
  const active = NAV.find((n) => location.pathname === n.href || (n.href === "/files" && location.pathname.startsWith("/files")));
  for (const link of document.querySelectorAll<HTMLAnchorElement>("[data-nav-link]")) {
    if (active && link.getAttribute("href") === active.href) link.setAttribute("aria-current", "page");
    else link.removeAttribute("aria-current");
  }
}

function rail(): HTMLElement {
  return h("aside", { class: "kf-rail fixed inset-y-0 left-0 w-[220px] border-r flex flex-col", style: "border-color: var(--kf-line); background: var(--kf-bg)" },
    h("div", { class: "px-4 pt-5 pb-4" },
      h("a", { href: "/files", "data-link": "", class: "flex items-baseline gap-2 ink-only" },
        h("span", { class: "kf-display text-[19px] tracking-tight" }, "KFiles"),
        // Branding, not a name: a screen reader reading the link aloud should say "KFiles".
        h("span", { class: "kf-label", "aria-hidden": "true" }, "koko"),
      ),
      h("a", { href: "/files", "data-link": "", class: "block trove-only" },
        h("span", { class: "kf-display text-[20px] tracking-tight block" }, "Trove"),
        h("span", { class: "kf-mono text-[11px] block", style: "color: var(--kf-muted)" }, location.host),
      ),
      h("div", { class: "kf-status-card mt-3 trove-only" },
        h("div", { class: "flex items-center gap-2" },
          h("span", { class: "kf-dot" }),
          h("span", { class: "text-[12px] font-medium" }, "Home server"),
        ),
        h("p", { class: "kf-mono text-[11px] mt-1", style: "color: var(--kf-muted)" }, `Connected · ${location.host}`),
      ),
    ),
    h("nav", { class: "px-2 space-y-0.5", "aria-label": "Main" },
      ...NAV.map((item) =>
        h("a", { href: item.href, "data-link": "", "data-nav-link": "", class: "kf-nav-link" },
          icon(item.icon, 16),
          h("span", {}, item.label),
        ),
      ),
    ),
    h("div", { class: "mt-auto px-4 pb-5 space-y-3" },
      h("div", { class: "kf-rule pt-3" },
        h("p", { class: "kf-label kf-field-label mb-1" }, "Storage"),
        h("p", { class: "kf-mono text-[12px]", "data-storage-summary": "" }, `${countOf(store.storage.files, "file")} · ${formatBytes(store.storage.logical_bytes)}`),
        store.storage.saved_bytes > 0
          ? h("p", { class: "kf-mono text-[11px]", style: "color: var(--kf-muted)" }, `${formatBytes(store.storage.saved_bytes)} saved by dedup`)
          : null,
        h("div", { class: "kf-progress mt-2 trove-only" },
          h("span", { style: `width:${Math.min(100, Math.round((store.storage.stored_bytes / Math.max(1, store.storage.logical_bytes)) * 100))}%` }),
        ),
        h("p", { class: "kf-mono text-[10px] mt-1 trove-only", style: "color: var(--kf-muted)" },
          `${formatBytes(store.storage.stored_bytes)} on disk of ${formatBytes(store.storage.logical_bytes)}`),
      ),
    ),
  );
}

function mobileNav(): HTMLElement {
  return h("nav", { class: "kf-mobile-nav fixed bottom-0 inset-x-0 border-t z-40 items-stretch", style: "border-color: var(--kf-line); background: var(--kf-bg)", "aria-label": "Main" },
    ...NAV.map((item) =>
      h("a", {
        href: item.href,
        "data-link": "",
        "data-nav-link": "",
        class: "kf-mobile-link flex-1 flex flex-col items-center gap-1 py-2",
        // The label is hidden below 360px, so the name has to live on the link itself:
        // an icon-only tab with no name is a puzzle, not a shortcut.
        "aria-label": item.label,
        title: item.label,
      },
        icon(item.icon, 18),
        h("span", {}, item.label.replace("Connect phone", "Connect")),
      ),
    ),
  );
}

export async function boot(): Promise<void> {
  applyAppearance();
  const root = document.getElementById("app")!;

  // A share link is opened by someone with no account, so /s/<slug> draws its own page and
  // is routed here, before the sign-in gate below. Nothing else moves: /, /shares,
  // /webhooks, /connect, /trash and /settings still need a session, and a stranger on any
  // of them still lands on the sign-in screen.
  if (location.pathname.startsWith("/s/")) {
    router.on("/s/:slug", (el, ctx) => shareView(el, ctx.params.slug));
    router.mount(root);
    await router.render();
    return;
  }

  // A first-time visitor gets the sign-in screen on the first paint, without
  // waiting for a round trip: it is what they are going to see anyway, and the
  // largest element on the page should not wait on the network. A browser that
  // signed in before waits for the session so the app never flashes in.
  const seenBefore = localStorage.getItem("kf_signed") === "1";
  // Read at paint time, not captured above: the 401 that sends us here arrives from inside
  // the very request this function is waiting on, and two boots can be in flight at once.
  const showLogin = () => {
    root.replaceChildren();
    renderLogin(root, () => onSignedIn(root), loginNotice);
  };

  if (!seenBefore) {
    showLogin();
    if (await loadSession()) await bootApp(root);
    return;
  }

  if (!(await loadSession())) {
    // The browser remembered a session and the server no longer has it: an expired cookie
    // is the ordinary way here, and landing on a blank sign-in screen with no sentence made
    // it look like the app had forgotten who they were for no reason.
    if (seenBefore && !loginNotice) loginNotice = "Your session ended. Sign in again.";
    showLogin();
    return;
  }
  await bootApp(root);
}

async function onSignedIn(root: HTMLElement): Promise<void> {
  localStorage.setItem("kf_signed", "1");
  loginNotice = "";
  await loadSession();
  await bootApp(root);
  await router.navigate(location.pathname === "/" ? "/files" : location.pathname, { replace: true });
}

async function bootApp(root: HTMLElement): Promise<void> {
  root.replaceChildren();

  const notices = h("div", { class: "px-5 md:px-8 pt-4 max-w-[1160px]" });
  const outlet = h("main", { class: "kf-app-main px-5 md:px-8 py-6 pb-24 md:pb-10 max-w-[1160px]" });
  const shell = h("div", { class: "min-h-dvh md:ml-[220px]" }, notices, outlet);
  root.append(rail(), shell, mobileNav());
  mountNotices(notices);

  // The query string is part of this screen's state: a search, a sort and a
  // direction live in the URL. These two routes used to hand the view an empty
  // URLSearchParams, so ?q= was dropped and the search box on the root folder did
  // nothing at all: it navigated, then rendered the same unfiltered list.
  router.on("/", (el, ctx) => filesView(el, ctx, "/"));
  router.on("/files", (el, ctx) => filesView(el, ctx, "/"));
  router.on("/files/*", (el, ctx) => filesView(el, ctx, `/${ctx.params["*"] ?? ""}`));
  router.on("/shares", (el) => sharesView(el));
  router.on("/webhooks", (el) => webhooksView(el));
  router.on("/connect", (el) => connectView(el));
  router.on("/trash", (el) => trashView(el));
  router.on("/settings", (el) => settingsView(el));
  router.on("/s/:slug", (el, ctx) => shareView(el, ctx.params.slug));
  // Signed in already: say so and give the person somewhere to go. The page used to end
  // at the sentence, with the nav the only way out of it.
  router.on("/login", (el) => el.append(h("div", { class: "p-8" },
    h("p", { class: "text-[13px] mb-3" }, "You are signed in."),
    h("a", { class: "kf-btn kf-btn-primary", href: "/files" }, "Open files"))));

  router.mount(outlet);
  await router.render();
  refreshChrome();

  // A rejection nobody caught is still something a person needs to know: an onClick that
  // awaited a failed request used to leave the screen exactly as it was, with the reason
  // in a console they never open. One listener, once, for every handler in the client.
  if (!rejectionHookInstalled) {
    rejectionHookInstalled = true;
    window.addEventListener("unhandledrejection", (e) => {
      failureNotice(e.reason, "");
    });
  }

  document.addEventListener("click", (e) => {
    const link = (e.target as HTMLElement | null)?.closest("a[href^='/']") as HTMLAnchorElement | null;
    if (link && !link.hasAttribute("data-link")) {
      e.preventDefault();
      void router.navigate(link.getAttribute("href")!);
    }
  });
}

export function signOut(): void {
  void api.logout().finally(() => {
    store.user = null;
    localStorage.removeItem("kf_signed");
    // A session that ends mid-use used to leave the whole shell on screen with every action
// answering "Sign in first." and no way to sign in again: the 401 hook in api.ts existed and
// nothing had ever installed it. Once per page, not once per request, because several calls
// can fail together.
let sessionEnded = false;
let loginNotice = "";
setUnauthorizedHandler(() => {
  if (sessionEnded) return;
  sessionEnded = true;
  store.user = null;
  localStorage.removeItem("kf_signed");
  loginNotice = "Your session ended. Sign in again.";
  void boot();
});

void boot();
  });
}

// A session that ends mid-use used to leave the whole shell on screen with every action
// answering "Sign in first." and no way to sign in again: the 401 hook in api.ts existed and
// nothing had ever installed it. Once per page, not once per request, because several calls
// can fail together.
let sessionEnded = false;
let loginNotice = "";
setUnauthorizedHandler(() => {
  if (sessionEnded) return;
  sessionEnded = true;
  store.user = null;
  localStorage.removeItem("kf_signed");
  loginNotice = "Your session ended. Sign in again.";
  void boot();
});

void boot();
