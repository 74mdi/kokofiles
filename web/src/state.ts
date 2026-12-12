// App-wide state: the signed-in user, settings, and appearance application.
import { api, type Settings, type Storage } from "./api.ts";

export type Store = {
  user: { id: string; username: string } | null;
  settings: Settings;
  storage: Storage;
  /** Every design the server knows, keyed by id. Filled from /api/design.json. */
  designs: Record<string, DesignTokens> | null;
};

export const store: Store = {
  user: null,
  settings: { design: "ink", theme: "system", scale: "stone", accent: "", density: "comfortable", reduced_motion: "auto", auto_clean_days: 30 },
  storage: { files: 0, logical_bytes: 0, stored_bytes: 0, saved_bytes: 0, blobs: 0 },
  designs: null,
};

const media = window.matchMedia("(prefers-color-scheme: dark)");

export function resolvedTheme(): "light" | "dark" {
  return store.settings.theme === "system" ? (media.matches ? "dark" : "light") : store.settings.theme;
}

/** The design.json payload, as the server sends it. */
export type DesignTokens = {
  id: string;
  name: string;
  /** One sentence the picker shows. Part of the design, not of the picker. */
  blurb?: string;
  sheet?: string;
  colors: { light: Record<string, string>; dark: Record<string, string> };
  typography: { display: string; ui: string; mono: string; scale: Record<string, string> };
  radius: Record<string, string>;
  motion: { fast: string; base: string; slow: string; ease: string };
  density: { row: string; pad: string };
};

/**
 * The look comes from the server's tokens, not from a stylesheet that happens to
 * name a design. Whatever /api/design.json says is what the page wears: a design
 * is an entry in that json, and a new one needs no code at all. The values in
 * app.css stay as the fallback for the moment before the json arrives, so a cold
 * load never flashes an unstyled page.
 */
export function applyDesignTokens(): void {
  const root = document.documentElement;
  // A saved design the server no longer serves (removed, renamed, or a json that
  // failed to load) falls back to the first one instead of leaving the page with
  // no tokens at all.
  const design = store.designs?.[store.settings.design] ?? Object.values(store.designs ?? {})[0];
  if (!design) return;
  const theme = resolvedTheme() === "dark" ? design.colors.dark : design.colors.light;
  const vars: Record<string, string | undefined> = {
    "--kf-bg": theme.bg,
    "--kf-fg": theme.fg,
    "--kf-muted": theme.muted,
    "--kf-line": theme.line,
    "--kf-surface": theme.surface,
    "--kf-surface-2": theme.surface2,
    "--kf-surface-3": theme.surface3,
    "--kf-accent": theme.accent,
    "--kf-accent-fg": theme.accent_fg,
    "--kf-focus": theme.focus,
    "--kf-danger": theme.danger,
    "--kf-success": theme.success,
    "--kf-font-display": design.typography.display,
    "--kf-font-ui": design.typography.ui,
    "--kf-font-mono": design.typography.mono,
    "--kf-radius-sm": design.radius.sm,
    "--kf-radius": design.radius.base,
    "--kf-radius-lg": design.radius.lg,
    "--kf-dur-fast": design.motion.fast,
    "--kf-ease": design.motion.ease,
    "--kf-row-height": design.density.row,
    "--kf-row-pad": design.density.pad,
  };
  for (const [name, value] of Object.entries(vars)) {
    if (value) root.style.setProperty(name, value);
  }
  // Structure a token cannot express lives in a sheet the design names itself.
  if (design.sheet) root.dataset.sheet = design.sheet;
  else delete root.dataset.sheet;
}

export function applyAppearance(): void {
  const root = document.documentElement;
  root.dataset.design = store.settings.design;
  applyDesignTokens();
  root.dataset.theme = resolvedTheme();
  root.dataset.scale = store.settings.scale;
  root.dataset.reducedMotion = store.settings.reduced_motion === "reduce" ? "reduce" : "auto";
  root.dataset.density = store.settings.density;
  if (store.settings.accent) {
    root.style.setProperty("--kf-accent", store.settings.accent);
    root.style.setProperty("--kf-focus", store.settings.accent);
    root.dataset.accent = "custom";
  } else {
    // Nothing to undo: applyDesignTokens has already put the design's own accent on
    // the page. Removing the property here deleted that value too, which left the
    // primary button with no background at all: on a token-only design the Upload
    // button was white text on a white page, present in the DOM and invisible.
    delete root.dataset.accent;
  }
  document.body.dataset.design = store.settings.design;
}

media.addEventListener("change", () => { if (store.settings.theme === "system") applyAppearance(); });

export async function loadSession(): Promise<boolean> {
  // The designs come before the appearance is applied, so the first paint already
  // wears the server's tokens rather than the fallback values in the stylesheet.
  try {
    const payload = await api.designJson();
    store.designs = payload.designs as Record<string, DesignTokens>;
  } catch {
    store.designs = null;
  }
  try {
    // /api/auth/state always answers 200; /api/auth/me answers 401 when signed
    // out, which the browser logs as a console error. Ask the cheap one first.
    const state = await api.authState();
    if (!state.signed_in) {
      store.user = null;
      applyAppearance();
      return false;
    }
    const me = await api.me();
    store.user = me.user;
    store.settings = me.settings;
    store.storage = me.storage;
    applyAppearance();
    return true;
  } catch {
    store.user = null;
    applyAppearance();
    return false;
  }
}

export async function saveSettings(patch: Partial<Settings>): Promise<void> {
  const before = { ...store.settings };
  store.settings = { ...store.settings, ...patch };
  applyAppearance();
  try {
    const res = await api.saveSettings(patch);
    store.settings = res.settings;
    applyAppearance();
  } catch (err) {
    store.settings = before;
    applyAppearance();
    throw err;
  }
}

export function applyDesignPreview(design: "ink" | "trove"): void {
  document.documentElement.dataset.design = design;
}
