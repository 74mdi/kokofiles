// Settings: design switch, theme, palette, storage, export and backup, danger zone.
import { api } from "../api.ts";
import { refreshChrome, signOut } from "../main.ts";
import { applyAppearance, saveSettings, store } from "../state.ts";
import { confirmDialog, countOf, emptyState, failureNotice, formatBytes, h, icon, personMessage, toast } from "../ui.ts";

export async function settingsView(outlet: HTMLElement): Promise<void> {
  // The design card's ring and the applied design come from the same read, so a page
  // loaded after a change made elsewhere cannot show the new design with the ring on
  // the old card, which reads as "my setting did not change".
  // Both reads are allowed to fail so the page still renders the controls, but a failure
  // that only dropped the "By type" card made a section disappear with no word: the page
  // then looked like a server with no file types in it.
  let statsFailure: unknown = null;
  let settingsFailure: unknown = null;
  const [stats, fresh] = await Promise.all([
    api.stats().catch((err) => { statsFailure = err; return null; }),
    api.settings().catch((err) => { settingsFailure = err; return null; }),
  ]);
  const readFailure = settingsFailure ?? statsFailure;
  const readFailureLine = readFailure
    ? h("div", { class: "mt-3 text-[12px] leading-5", style: "color: var(--kf-danger)", role: "alert" },
        h("p", {}, settingsFailure
          ? "The server's settings could not be read, so this page shows what this browser last had."
          : "The storage figures could not be read, so they are missing or out of date."),
        h("p", { class: "mt-0.5", style: "color: var(--kf-muted)" }, personMessage(readFailure, "No reason was given.")),
        h("button", { class: "kf-btn text-[12px] mt-2", onClick: () => void settingsView(outlet) }, "Try again"),
      )
    : null;
  if (fresh) {
    store.settings = fresh.settings;
    store.storage = fresh.storage;
    applyAppearance();
  }

  // saveSettings reverts the control and rejects when the server refuses, so every
  // caller needs somewhere for that reason to land.
  const save = (patch: Parameters<typeof saveSettings>[0], what: string): void => {
    void saveSettings(patch).catch((err) => failureNotice(err, `That ${what} was not saved`));
  };

  const row = (label: string, hint: string, control: Node) =>
    h("div", { class: "flex items-start justify-between gap-6 py-3 kf-rule kf-setting-row" },
      h("div", { class: "min-w-0" },
        h("p", { class: "text-[13px]" }, label),
        h("p", { class: "text-[12px] mt-0.5", style: "color: var(--kf-muted)" }, hint),
      ),
      h("div", { class: "shrink-0" }, control),
    );

  const segmented = <T extends string>(name: string, options: { value: T; label: string }[], current: T, onPick: (value: T) => void) => {
    const wrap = h("div", { class: "flex gap-1", role: "group", "aria-label": name });
    for (const option of options) {
      const btn = h("button", {
        class: "kf-btn text-[12px]",
        "aria-pressed": String(option.value === current),
        onClick: () => {
          for (const child of wrap.querySelectorAll("button")) child.setAttribute("aria-pressed", "false");
          btn.setAttribute("aria-pressed", "true");
          onPick(option.value);
        },
      }, option.label) as HTMLButtonElement;
      wrap.append(btn);
    }
    return wrap;
  };

  // The colour control carries its own label, prints the colour in use, and offers
  // Reset whenever a custom colour is set, so "design default" is a state you can see
  // and return to. A bare colour input is a black square with nothing to read.
  const accentHex = h("span", {}, store.settings.accent ? store.settings.accent.toUpperCase() : "design default") as HTMLElement;
  const accentSwatch = h("input", {
    id: "kf-accent", type: "color", value: store.settings.accent || "#18181b", "aria-label": "Accent colour",
    style: "position:absolute;inset:0;width:100%;height:100%;opacity:0;cursor:pointer;border:0",
    onChange: (e: Event) => {
      const value = (e.target as HTMLInputElement).value;
      accentHex.textContent = value.toUpperCase();
      save({ accent: value }, "accent colour");
    },
  }) as HTMLInputElement;
  // The colour input sits invisibly over the whole control, so a click anywhere on it
  // opens the picker and the chip inside shows the colour it will set.
  // The control used to read "Custom <swatch> design default", which is a word, a colour
  // and a state with no verb: nothing said that clicking opens a picker or that "design
  // default" is where Reset puts it back. Now the button carries the verb and the state
  // sits beside it as text.
  const accentInput = h("div", { class: "flex items-center gap-2" },
    h("span", { class: "kf-mono text-[11px]", style: "color: var(--kf-muted)" }, accentHex),
    h("div", { class: "kf-btn relative overflow-hidden gap-2", role: "presentation" },
      h("span", {
        class: "inline-block w-4 h-4",
        style: "border:1px solid var(--kf-line);border-radius:var(--kf-radius-sm);background:" + (store.settings.accent || "#18181b"),
      }),
      h("span", {}, "Choose colour"),
      accentSwatch,
    ),
    store.settings.accent ? h("button", {
      class: "kf-btn kf-btn-quiet text-[11px]",
      onClick: () => { void saveSettings({ accent: "" }).then(() => { accentHex.textContent = "design default"; accentSwatch.value = "#18181b"; }).catch((err) => failureNotice(err, "That accent reset was not saved")); },
    }, "Reset to design default") : null,
  ) as HTMLElement;

  const backupButton = h("button", { class: "kf-btn", onClick: async () => {
    const est = await api.backupEstimate();
    if (!(await confirmDialog("Backup all files", `This downloads every stored file as one zip: ${formatBytes(est.bytes)} across ${countOf(est.files, "file")}.`, "Download backup"))) return;
    const a = h("a", { href: api.backupUrl(), download: "" });
    document.body.append(a);
    a.click();
    a.remove();
    toast("Backup download started");
  } }, icon("download", 14), "Backup all files") as HTMLButtonElement;

  const designCards = h("div", { class: "grid sm:grid-cols-2 gap-3" },
    // Whatever the server sent, in the order it sent it: a design that arrives as
    // tokens alone appears here without anyone editing this file.
    ...Object.values(store.designs ?? {}).map((design) =>
      h("button", {
        class: "kf-card p-4 text-left",
        "aria-pressed": String(store.settings.design === design.id),
        style: store.settings.design === design.id ? "border-color: var(--kf-fg)" : "",
        onClick: async () => {
          try { await saveSettings({ design: design.id }); } catch (err) { failureNotice(err, "That design was not saved"); return; }
          await settingsView(outlet);
          refreshChrome();
          toast(design.name);
        },
      },
        h("p", { class: "kf-display text-[15px] mb-1" }, design.name),
        h("p", { class: "text-[12px]", style: "color: var(--kf-muted)" }, design.blurb ?? ""),
      ),
    ),
  );

  // Settings is a form, not a table: at 1440 the label and its control used to sit 850px
  // apart with nothing between them, so the eye had to cross an empty band to pair them.
  outlet.replaceChildren(
   h("div", { class: "kf-page-measure" },
    h("header", { class: "mb-6" },
      h("p", { class: "kf-eyebrow mb-1 trove-only" }, "System"),
        h("h1", { class: "kf-display text-[24px]" }, "Settings"),
      h("p", { class: "kf-subtitle" }, "Appearance, storage, backups, and the danger zone"),
      readFailureLine,
    ),

    h("section", { class: "mb-8" },
      h("h2", { class: "kf-display text-[17px] mb-3" }, "Design"),
      designCards,
      h("div", { class: "mt-2" },
        row("Theme", "Follows the system unless you pick one.", segmented("Theme", [
          { value: "light", label: "Light" }, { value: "dark", label: "Dark" }, { value: "system", label: "System" },
        ], store.settings.theme, (v) => save({ theme: v }, "theme"))),
        row("Neutral scale", "One scale for the whole palette.", segmented("Scale", [
          { value: "zinc", label: "Zinc" }, { value: "stone", label: "Stone" }, { value: "neutral", label: "Neutral" }, { value: "slate", label: "Slate" },
        ], store.settings.scale, (v) => save({ scale: v }, "neutral scale"))),
        row("Accent", "Used only for selection, focus and active indicators.", accentInput),
        row("Density", "Comfortable on web, compact for long lists.", segmented("Density", [
          { value: "comfortable", label: "Comfortable" }, { value: "compact", label: "Compact" },
        ], store.settings.density, (v) => save({ density: v }, "density"))),
        row("Motion", "Reduce turns off stagger and route transitions.", segmented("Motion", [
          { value: "auto", label: "Follow system" }, { value: "reduce", label: "Reduce" },
        ], store.settings.reduced_motion, (v) => save({ reduced_motion: v }, "motion setting"))),
      ),
    ),

    h("section", { class: "mb-8" },
      h("h2", { class: "kf-display text-[17px] mb-3" }, "Storage"),
      h("div", { class: "kf-card p-4 grid grid-cols-2 sm:grid-cols-4 gap-4 kf-stat-grid" },
        ...[
          ["Files", String(store.storage.files)],
          ["Stored", formatBytes(store.storage.logical_bytes)],
          ["On disk", formatBytes(store.storage.stored_bytes + (store.storage.trash_bytes ?? 0))],
          ["Saved by dedup", formatBytes(store.storage.saved_bytes)],
        ].map(([label, value]) =>
          h("div", {}, h("p", { class: "kf-label mb-1" }, label), h("p", { class: "kf-mono text-[15px]" }, value)),
        ),
      ),
      // The trash holds bytes the disk cannot free yet. Saying so here keeps the
      // On disk figure reconcilable with what the filesystem actually carries.
      (store.storage.trash_bytes ?? 0) > 0
        ? h("p", { class: "kf-subtitle mt-2" },
            `On disk includes ${formatBytes(store.storage.trash_bytes ?? 0)} held by ${countOf(store.storage.trash_files ?? 0, "item")} in the trash, freed when the retention runs out or you empty it.`)
        : null,
      // The retention itself, where the sentence above already talks about it. The hint
      // writes the number out rather than leaving it to which button looks pressed, so a
      // value set through the API (45 days, say) is still on the screen.
      row("Empty trash after", `A trashed item is removed for good ${store.settings.auto_clean_days} days after it is deleted.`, segmented("Trash retention",
        [7, 14, 30, 90].map((days) => ({ value: String(days), label: `${days} days` })),
        String(store.settings.auto_clean_days),
        (value) => save({ auto_clean_days: Number(value) }, "trash retention"),
      )),
      statsFailure
        ? h("p", { class: "kf-subtitle mt-2" }, "The breakdown by file type is missing because that read failed.")
        : null,
      stats
        ? h("div", { class: "kf-card mt-3 p-4" },
            h("p", { class: "kf-label mb-2" }, "By type"),
            ...stats.by_type.map((t) =>
              h("div", { class: "flex items-baseline justify-between py-1 text-[12px]" },
                h("span", { class: "kf-mono" }, t.mime),
                h("span", { class: "kf-mono", style: "color: var(--kf-muted)" }, `${t.files} · ${formatBytes(t.bytes)}`),
              ),
            ),
          )
        : null,
    ),

    h("section", { class: "mb-8" },
      h("h2", { class: "kf-display text-[17px] mb-3" }, "Export and backup"),
      row("Export all", "A zip of the metadata index: every file record as JSON and CSV, shares, webhook tokens, devices.",
        h("a", { class: "kf-btn", href: api.exportUrl(), download: "" }, icon("download", 14), "Export all")),
      row("Backup all files", "Every stored file in one streaming zip. The server never holds the archive in memory.", backupButton),
    ),

    h("section", { class: "mb-8" },
      h("h2", { class: "kf-display text-[17px] mb-3" }, "Danger zone"),
      row("Empty trash", "Deletes everything in the trash for good.", h("button", { class: "kf-btn kf-btn-danger", onClick: async () => {
        if (!(await confirmDialog("Empty trash", "Every item in the trash is deleted for good.", "Delete forever"))) return;
        await api.emptyTrash();
        toast("Trash emptied");
      } }, "Empty trash")),
      row("Sign out", "Ends this browser session. Paired devices keep their own tokens.", h("button", { class: "kf-btn", onClick: () => signOut() }, "Sign out")),
    ),
   ),
  );
}
