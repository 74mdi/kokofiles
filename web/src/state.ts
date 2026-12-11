// App-wide state: the signed-in user, settings, and appearance application.
import { api, type Settings, type Storage } from "./api.ts";

export type Store = {
  user: { id: string; username: string } | null;
  settings: Settings;
  storage: Storage;
};

export const store: Store = {
  user: null,
  settings: { design: "ink", theme: "system", scale: "stone", accent: "", density: "comfortable", reduced_motion: "auto", auto_clean_days: 30 },
  storage: { files: 0, logical_bytes: 0, stored_bytes: 0, saved_bytes: 0, blobs: 0 },
};

const media = window.matchMedia("(prefers-color-scheme: dark)");

export function resolvedTheme(): "light" | "dark" {
  return store.settings.theme === "system" ? (media.matches ? "dark" : "light") : store.settings.theme;
}

export function applyAppearance(): void {
  const root = document.documentElement;
  root.dataset.design = store.settings.design;
  root.dataset.theme = resolvedTheme();
  root.dataset.scale = store.settings.scale;
  root.dataset.reducedMotion = store.settings.reduced_motion === "reduce" ? "reduce" : "auto";
  root.dataset.density = store.settings.density;
  if (store.settings.accent) {
    root.style.setProperty("--kf-accent", store.settings.accent);
    root.style.setProperty("--kf-focus", store.settings.accent);
    root.dataset.accent = "custom";
  } else {
    root.style.removeProperty("--kf-accent");
    root.style.removeProperty("--kf-focus");
    delete root.dataset.accent;
  }
  document.body.dataset.design = store.settings.design;
}

media.addEventListener("change", () => { if (store.settings.theme === "system") applyAppearance(); });

export async function loadSession(): Promise<boolean> {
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
