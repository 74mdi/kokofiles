// DOM helpers, the inline icon set, formatting, and the small interaction primitives.
import { gsap } from "gsap";
import { ApiError } from "./api.ts";

export function h<K extends keyof HTMLElementTagNameMap>(
  tag: K,
  props: Record<string, any> = {},
  ...children: (Node | string | null | undefined | false)[]
): HTMLElementTagNameMap[K] {
  const el = document.createElement(tag);
  for (const [k, v] of Object.entries(props)) {
    if (v === null || v === undefined || v === false) continue;
    if (k === "class") el.className = String(v);
    else if (k === "html") el.innerHTML = String(v);
    else if (k.startsWith("on") && typeof v === "function") el.addEventListener(k.slice(2).toLowerCase(), v as EventListener);
    else if (k === "dataset") Object.assign(el.dataset, v);
    else if (k in el && typeof v !== "string") (el as any)[k] = v;
    else el.setAttribute(k, String(v));
  }
  for (const child of children) {
    if (child === null || child === undefined || child === false) continue;
    el.append(typeof child === "string" ? document.createTextNode(child) : child);
  }
  return el;
}

const ICONS: Record<string, string> = {
  files: '<path d="M3 6.5A1.5 1.5 0 0 1 4.5 5h4l1.5 2h6.5A1.5 1.5 0 0 1 18 8.5v8A1.5 1.5 0 0 1 16.5 18h-12A1.5 1.5 0 0 1 3 16.5z"/>',
  folder: '<path d="M3 7a1 1 0 0 1 1-1h4.6l1.6 2H19a1 1 0 0 1 1 1v8a1 1 0 0 1-1 1H4a1 1 0 0 1-1-1z"/>',
  file: '<path d="M6 3h7l5 5v13H6z"/><path d="M13 3v5h5"/>',
  share: '<circle cx="6" cy="12" r="2.5"/><circle cx="17" cy="6" r="2.5"/><circle cx="17" cy="18" r="2.5"/><path d="M8.3 10.8 14.7 7.2M8.3 13.2l6.4 3.6"/>',
  webhook: '<path d="M12 3v6"/><path d="M7 8a5 5 0 1 0 10 0"/><path d="M4 21h16"/>',
  phone: '<rect x="7" y="2.5" width="10" height="19" rx="2"/><path d="M11 18.5h2"/>',
  trash: '<path d="M4 7h16"/><path d="M9 7V4h6v3"/><path d="M6 7l1 14h10l1-14"/>',
  // A gear, because a circle with eight ticks around it reads as a sun or an asterisk
  // at 18px in a monochrome bar, and Settings is the one tab a person must find.
  settings: '<circle cx="12" cy="12" r="3"/><path d="M19.4 15a1.65 1.65 0 0 0 .33 1.82l.06.06a2 2 0 0 1 0 2.83 2 2 0 0 1-2.83 0l-.06-.06a1.65 1.65 0 0 0-1.82-.33 1.65 1.65 0 0 0-1 1.51V21a2 2 0 0 1-2 2 2 2 0 0 1-2-2v-.09A1.65 1.65 0 0 0 9 19.4a1.65 1.65 0 0 0-1.82.33l-.06.06a2 2 0 0 1-2.83 0 2 2 0 0 1 0-2.83l.06-.06a1.65 1.65 0 0 0 .33-1.82 1.65 1.65 0 0 0-1.51-1H3a2 2 0 0 1-2-2 2 2 0 0 1 2-2h.09A1.65 1.65 0 0 0 4.6 9a1.65 1.65 0 0 0-.33-1.82l-.06-.06a2 2 0 0 1 0-2.83 2 2 0 0 1 2.83 0l.06.06a1.65 1.65 0 0 0 1.82.33H9a1.65 1.65 0 0 0 1-1.51V3a2 2 0 0 1 2-2 2 2 0 0 1 2 2v.09a1.65 1.65 0 0 0 1 1.51 1.65 1.65 0 0 0 1.82-.33l.06-.06a2 2 0 0 1 2.83 0 2 2 0 0 1 0 2.83l-.06.06a1.65 1.65 0 0 0-.33 1.82V9a1.65 1.65 0 0 0 1.51 1H21a2 2 0 0 1 2 2 2 2 0 0 1-2 2h-.09a1.65 1.65 0 0 0-1.51 1z"/>',
  upload: '<path d="M12 16V4"/><path d="m7 9 5-5 5 5"/><path d="M4 16v3a1 1 0 0 0 1 1h14a1 1 0 0 0 1-1v-3"/>',
  download: '<path d="M12 4v12"/><path d="m7 11 5 5 5-5"/><path d="M4 20h16"/>',
  search: '<circle cx="11" cy="11" r="6.5"/><path d="m16 16 4.5 4.5"/>',
  plus: '<path d="M12 5v14M5 12h14"/>',
  close: '<path d="M6 6l12 12M18 6 6 18"/>',
  grid: '<rect x="4" y="4" width="6.5" height="6.5"/><rect x="13.5" y="4" width="6.5" height="6.5"/><rect x="4" y="13.5" width="6.5" height="6.5"/><rect x="13.5" y="13.5" width="6.5" height="6.5"/>',
  list: '<path d="M4 7h16M4 12h16M4 17h16"/>',
  chevron: '<path d="m9 6 6 6-6 6"/>',
  check: '<path d="m5 13 4 4L19 7"/>',
  copy: '<rect x="8" y="8" width="12" height="12" rx="1.5"/><path d="M16 8V5.5A1.5 1.5 0 0 0 14.5 4h-9A1.5 1.5 0 0 0 4 5.5v9A1.5 1.5 0 0 0 5.5 16H8"/>',
  qr: '<rect x="3.5" y="3.5" width="6" height="6"/><rect x="14.5" y="3.5" width="6" height="6"/><rect x="3.5" y="14.5" width="6" height="6"/><path d="M14.5 14.5h2v2h-2zM19 14.5h1.5M19 19h1.5M14.5 19H19"/>',
  back: '<path d="m14 6-6 6 6 6"/>',
  play: '<path d="M7 4.5v15l13-7.5z"/>',
  refresh: '<path d="M20 12a8 8 0 1 1-2.3-5.6"/><path d="M20 4v4h-4"/>',
  more: '<circle cx="12" cy="5" r="1.2"/><circle cx="12" cy="12" r="1.2"/><circle cx="12" cy="19" r="1.2"/>',
  // The destinations menu: a rail that has folded away. Distinct from `more`, which
  // means "more actions for this row" in every row below it.
  menu: '<path d="M4 7h16"/><path d="M4 12h16"/><path d="M4 17h16"/>',
  code: '<path d="m9 8-4 4 4 4"/><path d="m15 8 4 4-4 4"/>',
  power: '<path d="M12 4v8"/><path d="M7.5 6.8a7 7 0 1 0 9 0"/>',
};

export function icon(name: keyof typeof ICONS, size = 16): SVGSVGElement {
  const svg = document.createElementNS("http://www.w3.org/2000/svg", "svg");
  svg.setAttribute("viewBox", "0 0 24 24");
  svg.setAttribute("width", String(size));
  svg.setAttribute("height", String(size));
  svg.setAttribute("fill", "none");
  svg.setAttribute("stroke", "currentColor");
  svg.setAttribute("stroke-width", "1.4");
  svg.setAttribute("stroke-linecap", "round");
  svg.setAttribute("stroke-linejoin", "round");
  svg.setAttribute("aria-hidden", "true");
  svg.innerHTML = ICONS[name];
  return svg;
}

export function formatBytes(n: number): string {
  if (!Number.isFinite(n) || n < 0) return "—";
  if (n < 1024) return `${n} B`;
  const units = ["KB", "MB", "GB", "TB"];
  let v = n / 1024;
  let i = 0;
  while (v >= 1024 && i < units.length - 1) { v /= 1024; i++; }
  return `${v.toFixed(v < 10 ? 1 : 0)} ${units[i]}`;
}

export function relativeTime(unix: number): string {
  const diff = Math.round(Date.now() / 1000 - unix);
  if (diff < 60) return "just now";
  if (diff < 3600) return `${Math.floor(diff / 60)} min ago`;
  if (diff < 86400) return `${Math.floor(diff / 3600)} h ago`;
  if (diff < 86400 * 30) return `${Math.floor(diff / 86400)} d ago`;
  return new Date(unix * 1000).toISOString().slice(0, 10);
}

/**
 * The same age, short enough for a 360-wide row: the long form wraps on a phone and
 * leaves "ago" alone on a second line. The long form stays in the desktop column and
 * the tooltip; the phone gets "57 MB · 16m".
 */
export function relativeTimeCompact(unix: number): string {
  const diff = Math.floor(Date.now() / 1000) - unix;
  if (diff < 60) return "now";
  if (diff < 3600) return `${Math.floor(diff / 60)}m`;
  if (diff < 86400) return `${Math.floor(diff / 3600)}h`;
  if (diff < 86400 * 30) return `${Math.floor(diff / 86400)}d`;
  return `${Math.floor(diff / (86400 * 30))}mo`;
}

/** "in 5 minutes". relativeTime answers the past; an expiry needs the future. */
/** A count that reads as a sentence: "1 file", "2 files", "0 files" left out by the caller.
 *  The screens used to say "1 file(s)" and "0 folders", which is a form field talking. */
export function countOf(n: number, one: string, many?: string): string {
  return `${n} ${n === 1 ? one : many ?? `${one}s`}`;
}

export function timeUntil(unix: number): string {
  const diff = Math.round(unix - Date.now() / 1000);
  if (diff <= 0) return "expired";
  if (diff < 60) return `in ${diff} s`;
  if (diff < 3600) return `in ${Math.floor(diff / 60)} min`;
  if (diff < 86400) return `in ${Math.floor(diff / 3600)} h`;
  return `in ${Math.floor(diff / 86400)} d`;
}

/** mm:ss left, for a code that has minutes to live. */
export function countdown(unix: number): string {
  const left = Math.max(0, Math.round(unix - Date.now() / 1000));
  const m = Math.floor(left / 60);
  const s = left % 60;
  return `${m}:${String(s).padStart(2, "0")}`;
}

export function absoluteTime(unix: number): string {
  return new Date(unix * 1000).toLocaleString(undefined, {
    year: "numeric", month: "short", day: "2-digit", hour: "2-digit", minute: "2-digit",
  });
}

let toastEl: HTMLElement | null = null;
let toastTimer: number | undefined;
export function toast(message: string, opts: { tone?: "ok" | "bad" } = {}): void {
  if (!toastEl) {
    toastEl = h("div", { class: "kf-toast", role: "status", "aria-live": "polite" });
    document.body.append(toastEl);
  }
  toastEl.textContent = message;
  toastEl.style.color = opts.tone === "bad" ? "var(--kf-danger)" : "var(--kf-fg)";
  gsap.killTweensOf(toastEl);
  gsap.to(toastEl, { opacity: 1, y: 0, duration: 0.18, ease: "power2.out" });
  window.clearTimeout(toastTimer);
  toastTimer = window.setTimeout(() => {
    if (toastEl) gsap.to(toastEl, { opacity: 0, y: 8, duration: 0.16, ease: "power2.in" });
  }, 2600);
}

type Notice = {
  id: string;
  tone: "ok" | "bad";
  title: string;
  detail?: string;
  retry?: () => unknown;
};

const notices: Notice[] = [];
let noticesHost: HTMLElement | null = null;

/** The region notices are drawn in. The shell sets it once; a screen never does. */
export function mountNotices(host: HTMLElement): void {
  noticesHost = host;
  renderNotices();
}

/**
 * Something a person needs to know, drawn in the page rather than over it. A failure
 * stays until it is dismissed or retried; a confirmation goes after a few seconds. The
 * toast is for the second kind only: a failure that exists for 2.6 seconds and leaves no
 * record is a failure nobody saw.
 */
export function notify(n: Omit<Notice, "id">): string {
  // The same failure can reach here twice: once from the handler that saw it and once
  // from the unhandled-rejection listener. Two identical banners for one problem is a
  // second thing to dismiss, not a second piece of information.
  const newest = notices[0];
  if (newest && newest.title === n.title && newest.tone === n.tone) return newest.id;
  const id = Math.random().toString(36).slice(2, 10);
  notices.unshift({ ...n, id });
  if (notices.length > 6) notices.length = 6;
  renderNotices();
  if (n.tone === "ok") window.setTimeout(() => dismissNotice(id), 6000);
  return id;
}

export function dismissNotice(id: string): void {
  const i = notices.findIndex((n) => n.id === id);
  if (i < 0) return;
  notices.splice(i, 1);
  renderNotices();
}

/**
 * The sentence a person should see for a failure.
 *
 * An ApiError carries the server's own sentence, which is written for a person. A
 * timeout or an offline fetch has its own sentence already. Anything else is a bug in
 * the client: its text ("Cannot read properties of undefined", "x is not a function")
 * goes to the console, where it helps, and the screen gets the caller's sentence, where
 * a stack trace would only alarm someone who cannot act on it.
 */
export function personMessage(err: unknown, fallback: string): string {
  if (err instanceof ApiError) return err.message;
  if (err instanceof Error && (err.name === "TimeoutError" || err.name === "AbortError")) {
    return "The server did not answer in time. Check the connection and try again.";
  }
  // A plain Error is thrown on purpose by this client, with a sentence written for a
  // person. A TypeError, RangeError, ReferenceError or SyntaxError is the engine
  // reporting a bug in this code, and its text belongs in the console.
  if (err instanceof Error && err.name === "Error") return err.message;
  console.error("[kfiles] unexpected failure:", err);
  return fallback;
}

/** A failed action, said in full: what was being done, what the server answered, and
 *  the code, which is the part a person can quote when they ask for help. */
export function failureNotice(err: unknown, what: string, retry?: () => unknown): void {
  const message = personMessage(err, "something went wrong in the client");
  const code = (err as { code?: string } | null)?.code;
  // The API's own messages are written as sentences for a person, so when there is
  // nothing useful to add in front of them, they are the title on their own.
  notify({ tone: "bad", title: what ? `${what}: ${message}` : message, detail: code ? `error ${code}` : undefined, retry });
}

function renderNotices(): void {
  if (!noticesHost) return;
  noticesHost.replaceChildren();
  if (notices.length === 0) {
    noticesHost.hidden = true;
    return;
  }
  noticesHost.hidden = false;
  noticesHost.append(
    h("div", { class: "kf-card mb-4", role: "status", "aria-live": "polite" },
      ...notices.map((n) =>
        h("div", { class: "kf-row kf-notice", "data-tone": n.tone, style: "min-height:48px" },
          h("div", { class: "flex-1 min-w-0" },
            h("p", { class: "text-[13px] break-words" }, n.title),
            n.detail ? h("p", { class: "kf-mono text-[11px] mt-0.5 break-words", style: "color: var(--kf-muted)" }, n.detail) : null,
          ),
          n.retry
            ? h("button", {
                class: "kf-btn text-[12px]",
                onClick: async () => {
                  dismissNotice(n.id);
                  try {
                    await n.retry!();
                  } catch (err) {
                    failureNotice(err, n.title.split(":")[0] || "That did not work", n.retry);
                  }
                },
              }, "Try again")
            : null,
          h("button", { class: "kf-btn kf-icon-btn kf-btn-quiet", "aria-label": "Dismiss", onClick: () => dismissNotice(n.id) }, icon("close", 14)),
        ),
      ),
    ),
  );
}

type SheetOptions = { title: string; body: Node; actions?: { label: string; primary?: boolean; danger?: boolean; onClick: (e: Event) => void | Promise<void> }[]; onClose?: () => void };

// One sheet at a time. The rule was written down - a sheet must close before another
// opens - and nothing enforced it, so a second click on a row while its details sheet
// was open drew two stacked sheets, both claiming to be modal, and the one underneath
// had its Cancel and Save names clipped by the one on top.
let openSheet: (() => void) | null = null;

export function sheet(opts: SheetOptions): () => void {
  if (openSheet) openSheet();
  const scrim = h("div", { class: "kf-scrim" });
  const panel = h("div", { class: "kf-sheet", role: "dialog", "aria-modal": "true", "aria-label": opts.title });
  // Where focus was before the sheet opened, so closing puts it back. A dialog that
  // drops focus on the body makes a keyboard user start again from the top of the page.
  const returnTo = document.activeElement as HTMLElement | null;
  const close = () => {
    gsap.to([scrim, panel], { opacity: 0, duration: 0.14, ease: "power2.in", onComplete: () => { scrim.remove(); panel.remove(); } });
    document.removeEventListener("keydown", onKey);
    if (openSheet === close) openSheet = null;
    opts.onClose?.();
    if (returnTo && document.contains(returnTo)) returnTo.focus();
  };
  // aria-modal="true" tells a screen reader the page behind is inert. It is only true
  // if Tab cannot walk out of the sheet, and it could: seven stops took focus to the
  // body and then the nav behind. This keeps it inside.
  const focusable = (): HTMLElement[] =>
    [...panel.querySelectorAll<HTMLElement>('a[href], button:not([disabled]), input:not([disabled]), select:not([disabled]), textarea:not([disabled]), [tabindex]:not([tabindex="-1"])')]
      .filter((el) => el.getClientRects().length > 0);
  const onKey = (e: KeyboardEvent) => {
    if (e.key === "Escape") { close(); return; }
    if (e.key !== "Tab") return;
    const items = focusable();
    if (items.length === 0) return;
    const first = items[0];
    const last = items[items.length - 1];
    const active = document.activeElement as HTMLElement | null;
    if (!active || !panel.contains(active)) { e.preventDefault(); first.focus(); return; }
    if (e.shiftKey && active === first) { e.preventDefault(); last.focus(); }
    else if (!e.shiftKey && active === last) { e.preventDefault(); first.focus(); }
  };
  document.addEventListener("keydown", onKey);
  // A press on the row that opened this sheet is a press on the scrim once the sheet is
  // up, and a second click (a person clicking again because the first seemed slow) closed
  // the sheet the first one opened: the row read as dead. A press inside 220 ms of opening
  // is the same gesture, not a dismissal. 220 ms is long enough for a double click and far
  // too short to be a deliberate dismiss, so do not lengthen it.
  const openedAt = performance.now();
  scrim.addEventListener("click", () => {
    if (performance.now() - openedAt < 220) return;
    close();
  });

  const header = h("div", { class: "flex items-start justify-between gap-4 mb-4" },
    h("h2", { class: "kf-display text-[18px]" }, opts.title),
    h("button", { class: "kf-btn kf-icon-btn kf-btn-quiet", "aria-label": "Close", onClick: close }, icon("close")),
  );
  const body = h("div", { class: "space-y-3" }, opts.body);
  const footer = h("div", { class: "flex justify-end gap-2 mt-5" });
  for (const action of opts.actions ?? []) {
    footer.append(h("button", {
      class: `kf-btn${action.primary ? " kf-btn-primary" : ""}${action.danger ? " kf-btn-danger" : ""}`,
      onClick: async (e: Event) => {
        // A button that greys out while its work runs and says nothing is a promise the
        // code does not keep: on a slow server it reads as a dead click. It now says it
        // is working, and tells a screen reader the same thing.
        const btn = e.currentTarget as HTMLButtonElement;
        if (btn.dataset.busy === "true") return;
        const label = btn.textContent ?? "";
        btn.dataset.busy = "true";
        btn.disabled = true;
        btn.setAttribute("aria-busy", "true");
        btn.textContent = `${label}…`;
        try { await action.onClick(e); } finally {
          delete btn.dataset.busy;
          btn.removeAttribute("aria-busy");
          btn.textContent = label;
          // An action can lock itself once it has finished the sheet's work: the share
          // sheet's Create link does, so a second press cannot mint a second live link.
          btn.disabled = btn.dataset.locked === "true";
        }
      },
    }, action.label));
  }
  if ((opts.actions ?? []).length === 0) footer.remove();
  panel.append(header, body, footer);
  document.body.append(scrim, panel);
  gsap.fromTo([scrim], { opacity: 0 }, { opacity: 1, duration: 0.14 });
  gsap.fromTo(panel, { opacity: 0, y: 10, scale: 0.99 }, { opacity: 1, y: 0, scale: 1, duration: 0.18, ease: "power2.out" });
  (panel.querySelector("input, textarea, select, button") as HTMLElement | null)?.focus();
  openSheet = close;
  return close;
}

export function confirmDialog(title: string, message: string, confirmLabel = "Confirm"): Promise<boolean> {
  return new Promise((resolve) => {
    let answered = false;
    const close = sheet({
      title,
      body: h("p", { class: "text-[13px]", style: "color: var(--kf-muted)" }, message),
      actions: [
        { label: "Cancel", onClick: () => { answered = true; close(); resolve(false); } },
        { label: confirmLabel, danger: true, onClick: () => { answered = true; close(); resolve(true); } },
      ],
      onClose: () => { if (!answered) resolve(false); },
    });
  });
}

export function emptyState(title: string, detail: string, action?: Node): HTMLElement {
  return h("div", { class: "py-16 text-center" },
    h("p", { class: "kf-display text-[16px] mb-1" }, title),
    h("p", { class: "text-[13px]", style: "color: var(--kf-muted)" }, detail),
    action ? h("div", { class: "mt-4 flex justify-center" }, action) : null,
  );
}

/** Copy to the clipboard and say whether it worked: a toast that says "copied" when
 *  nothing was copied is worse than no toast. */
export async function copyText(text: string): Promise<boolean> {
  try {
    await navigator.clipboard.writeText(text);
    return true;
  } catch {
    // No async clipboard on an insecure origin or an older browser; a selection and
    // execCommand is the only route there, and it can fail too.
    const ta = h("textarea", { style: "position:fixed;opacity:0" });
    ta.value = text;
    document.body.append(ta);
    ta.select();
    let ok = false;
    try { ok = document.execCommand("copy"); } catch { ok = false; }
    ta.remove();
    return ok;
  }
}

export const prefersReducedMotion = (): boolean =>
  window.matchMedia("(prefers-reduced-motion: reduce)").matches || document.documentElement.dataset.reducedMotion === "reduce";

export function staggerIn(nodes: NodeListOf<Element> | Element[]): void {
  if (prefersReducedMotion()) return;
  const list = Array.from(nodes as ArrayLike<Element>).slice(0, 24);
  if (!list.length) return;
  gsap.fromTo(list, { opacity: 0, y: 6 }, { opacity: 1, y: 0, duration: 0.18, stagger: 0.03, ease: "power2.out", overwrite: true });
}
