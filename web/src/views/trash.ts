// Trash: restore, delete forever, and the retention the server enforces.
import { api } from "../api.ts";
import { confirmDialog, emptyState, formatBytes, h, icon, relativeTime, toast } from "../ui.ts";

export async function trashView(outlet: HTMLElement): Promise<void> {
  const data = await api.trash();

  const render = (state: { files: typeof data.files; folders: typeof data.folders; retention_days: number }) => {
    outlet.replaceChildren(
      h("header", { class: "mb-5 flex items-start justify-between gap-4" },
        h("div", {},
          h("p", { class: "kf-eyebrow mb-1 trove-only" }, "Recovery"),
        h("h1", { class: "kf-display text-[24px]" }, "Trash"),
          h("p", { class: "kf-label" }, `Deleted files stay ${state.retention_days} days, then the server clears them`),
        ),
        state.files.length + state.folders.length > 0
          ? h("button", { class: "kf-btn kf-btn-danger", onClick: async () => {
              if (!(await confirmDialog("Empty trash", "This deletes every item in the trash for good.", "Delete forever"))) return;
              await api.emptyTrash();
              toast("Trash emptied");
              await refresh();
            } }, icon("trash", 14), "Empty trash")
          : null,
      ),
      state.files.length === 0 && state.folders.length === 0
        ? emptyState("Trash is empty", "Deleted files land here first.")
        : h("div", { class: "kf-card overflow-hidden" },
            ...state.folders.map((folder) =>
              h("div", { class: "kf-row" },
                h("div", { class: "w-6 flex justify-center", style: "color: var(--kf-muted)" }, icon("folder", 16)),
                h("div", { class: "flex-1 min-w-0" },
                  h("p", { class: "text-[13px] truncate" }, folder.path),
                  h("p", { class: "kf-mono text-[11px]", style: "color: var(--kf-muted)" }, `deleted ${relativeTime(folder.deleted_at)}`),
                ),
                h("button", { class: "kf-btn text-[12px]", onClick: async () => { await api.restore(folder.id); toast("Folder restored"); await refresh(); } }, "Restore"),
              ),
            ),
            ...state.files.map((file) =>
              h("div", { class: "kf-row" },
                h("div", { class: "w-6 flex justify-center", style: "color: var(--kf-muted)" }, icon("file", 16)),
                h("div", { class: "flex-1 min-w-0" },
                  h("p", { class: "text-[13px] truncate" }, file.name),
                  h("p", { class: "kf-mono text-[11px]", style: "color: var(--kf-muted)" }, `${formatBytes(file.size)} · deleted ${relativeTime(file.deleted_at)}`),
                ),
                h("div", { class: "flex gap-1" },
                  h("button", { class: "kf-btn text-[12px]", onClick: async () => { await api.restore(file.id); toast("Restored"); await refresh(); } }, "Restore"),
                  h("button", { class: "kf-btn kf-btn-danger text-[12px]", onClick: async () => {
                    if (!(await confirmDialog("Delete forever", `“${file.name}” cannot be recovered.`, "Delete"))) return;
                    await api.purge(file.id);
                    toast("Deleted");
                    await refresh();
                  } }, "Delete"),
                ),
              ),
            ),
          ),
    );
  };

  async function refresh(): Promise<void> {
    await trashView(outlet);
  }

  render(data);
}
