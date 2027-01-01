// Trash: restore, delete forever, and the retention the server enforces.
import { api } from "../api.ts";
import { absoluteTime, confirmDialog, countOf, emptyState, formatBytes, h, icon, relativeTime, toast } from "../ui.ts";

/** The folders past the clearing day that are still here, and why. Said only when there
 *  are any, and as a sentence of its own: the clearing promise is not attached to a folder
 *  that is not going to clear, because a person skimming reads the promise and misses the
 *  exception. The server sends these from the same rule the sweep uses, so the page cannot
 *  name a folder the sweep would have taken. */
function heldSentence(held: { name: string; path: string; files: number; folders: number }[]): string {
  if (held.length === 0) return "";
  if (held.length > 1) return `${countOf(held.length, "folder")} stay until they are empty.`;
  const one = held[0];
  const why = one.files > 0 ? "a file in it was restored" : "a folder in it is still there";
  // The path, because that is the string the row above prints: "restored" and "/restored"
  // in one view read as two folders.
  return `The folder "${one.path}" stays until it is empty, because ${why}.`;
}

export async function trashView(outlet: HTMLElement): Promise<void> {
  const data = await api.trash();

  const render = (state: { files: typeof data.files; folders: typeof data.folders; retention_days: number; held_folders?: typeof data.held_folders }) => {
    // An empty trash says where deleted files go in its own empty state, and stops there:
    // the retention is only worth a line where it changes what someone would do, which is
    // beside the count of what Empty trash will remove, not on a page with nothing to
    // remove. Three lines of explanation for an empty page is filler.
    const note = state.files.length + state.folders.length > 0
      ? h("p", { class: "kf-mono text-[11px] mt-4", style: "color: var(--kf-muted)" },
          (() => {
            const counts = [
              state.files.length ? countOf(state.files.length, "file") : "",
              state.folders.length ? countOf(state.folders.length, "folder") : "",
            ].filter(Boolean).join(" and ");
            const held = heldSentence(state.held_folders ?? []);
            // With something held, the clearing promise is not attached to it: the line
            // says what is in the trash, then which folder stays and why.
            return held
              ? `${counts} in the trash. ${held}`
              : `${counts} in the trash · cleared ${state.retention_days} days after deletion`;
          })())
      : null;
    outlet.replaceChildren(
      h("header", { class: "mb-5 flex flex-wrap items-start justify-between gap-x-4 gap-y-2" },
        h("div", {},
          h("p", { class: "kf-eyebrow mb-1 trove-only" }, "Recovery"),
        h("h1", { class: "kf-display text-[24px]" }, "Trash"),
        ),
        state.files.length + state.folders.length > 0
          ? h("button", { class: "kf-btn kf-btn-danger-quiet", onClick: async () => {
              if (!(await confirmDialog("Empty trash", "This deletes every item in the trash for good.", "Delete forever"))) return;
              await api.emptyTrash();
              toast("Trash emptied");
              await refresh();
            } }, icon("trash", 14), "Empty trash")
          : null,
      ),
      state.files.length === 0 && state.folders.length === 0
        ? emptyState("Trash is empty", "Deleted files land here first.", h("a", { class: "kf-btn", href: "/files" }, "Open files"))
        : h("div", { class: "kf-card overflow-hidden" },
            h("div", { class: "kf-row kf-table-head hidden md:flex", style: "min-height:30px" },
              h("div", { class: "w-6" }),
              h("div", { class: "flex-1" }, "Name"),
              h("div", { class: "w-[150px] text-right" }, "Deleted"),
              h("div", { class: "w-[150px] text-right" }, "Actions"),
            ),
            ...state.folders.map((folder) =>
              h("div", { class: "kf-row" },
                h("div", { class: "w-6 flex justify-center", style: "color: var(--kf-muted)" }, icon("folder", 16)),
                h("div", { class: "flex-1 min-w-0" },
                  h("p", { class: "text-[13px] truncate" }, folder.path),
                  h("p", { class: "kf-mono text-[11px]", style: "color: var(--kf-muted)" },
                    `folder · deleted ${relativeTime(folder.deleted_at)}`),
                ),
                h("div", { class: "kf-mono text-[12px] w-[150px] text-right hidden md:block", style: "color: var(--kf-muted)", title: absoluteTime(folder.deleted_at) }, relativeTime(folder.deleted_at)),
                h("div", { class: "w-[150px] flex justify-end gap-1" },
                  h("button", { class: "kf-btn text-[12px]", onClick: async () => { await api.restore(folder.id); toast("Folder restored"); await refresh(); } }, "Restore"),
                  // The desktop offered delete-forever on a folder and this client did not,
                  // so the only way to get rid of one folder here was to empty the whole
                  // trash. DELETE /api/trash/:id takes any id, and a folder's id takes the
                  // folder's trashed children with it - checked against the server by
                  // trashing a folder with a file inside, purging it, and finding the trash
                  // empty of both - so the button says what it does and says what it costs.
                  h("button", { class: "kf-btn kf-btn-danger-quiet text-[12px]", onClick: async () => {
                    if (!(await confirmDialog("Delete forever", `“${folder.path}” and everything in it cannot be recovered.`, "Delete"))) return;
                    await api.purge(folder.id);
                    toast("Deleted");
                    await refresh();
                  } }, "Delete"),
                ),
              ),
            ),
            ...state.files.map((file) =>
              h("div", { class: "kf-row" },
                h("div", { class: "w-6 flex justify-center", style: "color: var(--kf-muted)" }, icon("file", 16)),
                h("div", { class: "flex-1 min-w-0" },
                  h("p", { class: "text-[13px] truncate" }, file.name),
                  h("p", { class: "kf-mono text-[11px]", style: "color: var(--kf-muted)" },
                    `${formatBytes(file.size)} · deleted ${relativeTime(file.deleted_at)}`),
                ),
                h("div", { class: "kf-mono text-[12px] w-[150px] text-right hidden md:block", style: "color: var(--kf-muted)", title: absoluteTime(file.deleted_at) }, relativeTime(file.deleted_at)),
                h("div", { class: "w-auto md:w-[150px] flex flex-wrap justify-end gap-1" },
                  h("button", { class: "kf-btn text-[12px]", onClick: async () => { await api.restore(file.id); toast("Restored"); await refresh(); } }, "Restore"),
                  h("button", { class: "kf-btn kf-btn-danger-quiet text-[12px]", onClick: async () => {
                    if (!(await confirmDialog("Delete forever", `“${file.name}” cannot be recovered.`, "Delete"))) return;
                    await api.purge(file.id);
                    toast("Deleted");
                    await refresh();
                  } }, "Delete"),
                ),
              ),
            ),
          ),
      ...(note ? [note] : []),
    );
  };

  async function refresh(): Promise<void> {
    await trashView(outlet);
  }

  render(data);
}
