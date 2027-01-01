// Files: browse, search, sort, select, upload (chunked + resumable), preview, rename, move, delete.
import { api, ApiError, type FileRow, type FolderRow, type Listing } from "../api.ts";
import { copyAndSay, refreshChrome, nav } from "../main.ts";
import { store } from "../state.ts";
import { uploads, type UploadItem } from "../upload.ts";
import {
  absoluteTime, confirmDialog, copyText, countOf, emptyState, failureNotice, formatBytes, h, icon, personMessage, prefersReducedMotion, relativeTime, relativeTimeCompact, sheet, staggerIn, toast,
} from "../ui.ts";

type ViewMode = "list" | "grid";

const viewState: { mode: ViewMode; sort: string; dir: "asc" | "desc" } = { mode: "list", sort: "name", dir: "asc" };

// A finished upload is a new file in the list, so the list has to be re-read for it. The
// keys live out here because every refresh re-enters the view with a fresh subscription,
// and that subscription fires once immediately: without this, a refresh would ask for
// another refresh forever.
const listed = new Set<string>();

export async function filesView(outlet: HTMLElement, ctx: { query: URLSearchParams }, path: string): Promise<void> {
  let query = ctx.query.get("q") ?? "";
  let listing: Listing;
  try {
    listing = await api.list(path, { q: query, sort: viewState.sort, dir: viewState.dir });
  } catch (err) {
    // Only a 404 means the folder is gone. Every other failure - a dropped connection, a
    // server that answered 500 - used to print the same "That folder is not there", which
    // told a person their files had been deleted when the network had merely blinked.
    const missing = err instanceof ApiError && err.status === 404;
    // A failed re-render used to leave the previous folder's rows on screen with the
    // sentence appended under them, so a person reading the list saw nothing wrong at all.
    outlet.replaceChildren();
    outlet.append(emptyState(
      missing ? "That folder is not there" : "This folder could not be loaded",
      missing ? personMessage(err, "It may have been moved or deleted.") : personMessage(err, "Could not load this folder."),
      missing ? undefined : h("button", { class: "kf-btn", onClick: () => void filesView(outlet, ctx, path) }, "Try again"),
    ));
    return;
  }

  // Every refresh re-enters this function with the same outlet, so the previous
  // render's children and listeners go first: two renders in one outlet show the list
  // and the grid stacked, each with its own drag listeners.
  const reusable = outlet as HTMLElement & { kfCleanup?: () => void };
  reusable.kfCleanup?.();
  outlet.replaceChildren();

  const selection = new Set<string>();
  const content = h("div");
  // On a phone the bar floats above the navigation instead of taking a row out of the
  // list: selecting three files used to push every row down by 90 px.
  const selectionBar = h("div", { class: "kf-selbar mb-3" });

  const refresh = async (): Promise<void> => {
    await filesView(outlet, ctx, path);
    refreshChrome();
  };

  // header
  const crumbs = h("nav", { class: `flex items-center gap-1 flex-wrap text-[13px]${listing.breadcrumbs.length < 2 ? " hidden" : ""}`, "aria-label": "Breadcrumb" },
    ...listing.breadcrumbs.map((crumb, i) =>
      h("span", { class: "flex items-center gap-1" },
        i > 0 ? icon("chevron", 12) : null,
        h("a", {
          href: `/files${crumb.path === "/" ? "" : crumb.path}`,
          class: "px-1 py-0.5 rounded hover:underline",
          style: i === listing.breadcrumbs.length - 1 ? "color: var(--kf-fg)" : "color: var(--kf-muted)",
        }, crumb.name),
      ),
    ),
  );

  const header = h("header", { class: "mb-5" },
    h("p", { class: "kf-eyebrow mb-1 trove-only" }, "Workspace"),
    h("div", { class: "flex flex-wrap items-start justify-between gap-x-4 gap-y-2 mb-3" },
      h("div", {},
        h("h1", { class: "kf-display text-[24px] leading-tight" }, path === "/" ? "Files" : path.split("/").filter(Boolean).pop()!),
        crumbs,
      ),
      h("div", { class: "flex flex-wrap items-center gap-2" },
        h("button", { class: "kf-btn", onClick: () => openNewFolder() }, icon("plus", 14), "Folder"),
        h("button", { class: "kf-btn kf-btn-primary", onClick: () => pickFiles() }, icon("upload", 14), "Upload"),
      ),
    ),
  );

  // toolbar
  const searchInput = h("input", {
    class: "kf-input w-full", type: "search", placeholder: "Search this folder", value: query, "aria-label": "Search files",
    onKeydown: (e: KeyboardEvent) => { if (e.key === "Enter") void nav(`/files${path === "/" ? "" : path}?q=${encodeURIComponent(searchInput.value)}`); },
  }) as HTMLInputElement;

  // Typing filters the folder. It used to wait for Enter, so a person typed a word and
  // nothing happened until they knew to press a key. The desktop client does the same and
  // both are changed together. One request per pause rather than one per key, and Enter
  // still searches at once, so the habit the box has taught keeps working.
  let searchTimer = 0;
  searchInput.addEventListener("input", () => {
    window.clearTimeout(searchTimer);
    searchTimer = window.setTimeout(async () => {
      const asked = searchInput.value;
      try {
        listing = await api.list(path, { q: asked, sort: viewState.sort, dir: viewState.dir });
      } catch {
        // The rows keep what they have and the box keeps what was typed: a search that
        // failed is not a reason to empty the screen. Enter asks again and shows the
        // error page if it is still failing.
        return;
      }
      query = asked;
      // The address keeps saying what is on screen, as it does after Enter, without
      // re-entering the view: a reload comes back to the same filtered folder, and the
      // back button is not filled with one entry per letter.
      const here = `/files${path === "/" ? "" : path}${asked ? `?q=${encodeURIComponent(asked)}` : ""}`;
      if (location.pathname + location.search !== here) history.replaceState(null, "", here);
      selection.clear();
      renderSelection();
      renderList();
    }, 250);
  });

  const sortSelect = h("select", {
    class: "kf-select md:order-2", "aria-label": "Sort by", style: "width:132px;flex:0 0 132px",
    onChange: (e: Event) => { viewState.sort = (e.target as HTMLSelectElement).value; void refresh(); },
  },
    ...["name", "size", "date", "type"].map((v) => h("option", { value: v, selected: viewState.sort === v }, v === "date" ? "Modified" : v[0].toUpperCase() + v.slice(1))),
  ) as HTMLSelectElement;

  const modeButton = h("button", {
    class: "kf-btn kf-icon-btn md:order-3", "aria-label": viewState.mode === "list" ? "Switch to grid" : "Switch to list",
    onClick: () => { viewState.mode = viewState.mode === "list" ? "grid" : "list"; void refresh(); },
  }, icon(viewState.mode === "list" ? "grid" : "list"));

  // The phone layout is the app's, not the order the controls happened to be added in.
  // Below md it reads: search with the view toggle attached at its right end - the toggle
  // changes how the list is drawn rather than what order it is in, so it belongs with the
  // field that scopes the list - then the batch action at the left gutter and the sort box
  // at the right. At md and up the two wrappers dissolve (`md:contents`) and the order
  // utilities put the row back the way it has always been: search, sort, toggle, Zip.
  // Zip archives the folder on screen, not the ticked rows (the folder row's own
  // "Download as zip" is what names a folder). With rows ticked it greys out and says
  // why, rather than quietly archiving something other than what the screen says.
  const zipLink = h("a", {
    class: "kf-btn md:order-4",
    href: api.folderZipUrl(listing.folder.id),
    download: "",
    "aria-describedby": "kf-selection-hint",
  }, icon("download", 14), "Zip");
  zipLink.addEventListener("click", (ev) => {
    if (selection.size === 0) return;
    ev.preventDefault();
  });
  function syncZip(): void {
    const off = selection.size > 0;
    zipLink.setAttribute("aria-disabled", off ? "true" : "false");
    zipLink.title = off ? "Zip archives the folder you are in. Clear the selection to use it." : "";
  }

  const toolbar = h("div", { class: "flex flex-wrap items-center gap-2 mb-3" },
    // At 360 the search box was squeezed to 120px and its placeholder cut to "Search this
    // fol", while the sort select kept a fixed 132px. On a phone, finding the file is the
    // first thing the row is for, so search takes its own full-width row below md.
    h("div", { class: "flex w-full items-center gap-2 md:contents" },
      h("div", { class: "w-full flex-1 md:flex-1 md:min-w-[120px] md:order-1" }, searchInput),
      modeButton,
    ),
    h("div", { class: "flex w-full items-center justify-between gap-2 md:contents" },
      zipLink,
      sortSelect,
    ),
  );

  // uploads panel
  const transfers = h("div", { class: "mb-3 space-y-2" });
  const unsubscribe = uploads.subscribe((items) => renderTransfers(items.filter((i) => i.path === path)));

  /** "1 of 2 uploaded, 1 failed" rather than "1/2 uploaded", which counted a failure as
   *  something still on its way. */
  function uploadSummary(items: UploadItem[]): string {
    const done = items.filter((i) => i.state === "done").length;
    const failed = items.filter((i) => i.state === "error").length;
    if (failed > 0) return `${done} of ${items.length} uploaded, ${failed} failed`;
    if (done === items.length) return `${done} uploaded`;
    return `${done} of ${items.length} uploaded`;
  }

  function renderTransfers(items: UploadItem[]): void {
    transfers.replaceChildren();
    if (items.length === 0) return;
    const panel = h("div", { class: "kf-card p-3" },
      h("div", { class: "flex items-center justify-between mb-2" },
        h("p", { class: "kf-label" }, uploadSummary(items)),
        h("button", { class: "kf-btn kf-btn-quiet text-[12px]", onClick: () => { uploads.clearFinished(); void refresh(); } }, "Clear done"),
      ),
      ...items.map((item) => {
        const pct = item.state === "hashing"
          ? (item.size ? Math.round((item.hashed / item.size) * 100) : 0)
          : item.state === "done" ? 100 : item.size ? Math.round((item.sent / item.size) * 100) : 0;
        return h("div", { class: "py-1.5" },
          h("div", { class: "flex items-baseline justify-between gap-3 text-[12px]" },
            h("span", { class: "truncate" }, item.name),
            h("span", { class: "kf-mono shrink-0", style: "color: var(--kf-muted)" },
              item.state === "hashing" ? `hashing ${pct}%`
                : item.state === "error" ? item.error ?? "failed"
                : item.state === "done" ? (item.deduped ? "done · deduped" : "done")
                : `${formatBytes(item.sent)} / ${formatBytes(item.size)}${item.resumed ? " · resumed" : ""}`),
          ),
          h("div", { class: "kf-progress mt-1" }, h("span", { style: `width:${pct}%` })),
          // The sentence goes under the row, not inside it: sharing the line with the name
          // and the size squeezed both of them (a filename to "big-probe...", a size onto two
          // lines) and made a transfer that was working look broken.
          item.notice ? h("p", { class: "text-[11px] mt-1 leading-4", style: "color: var(--kf-danger)" }, item.notice) : null,
        );
      }),
    );
    transfers.append(panel);
  }

  // rows
  const selectAll = h("input", { type: "checkbox", "aria-label": "Select all", onChange: (e: Event) => {
    const on = (e.target as HTMLInputElement).checked;
    selection.clear();
    if (on) { for (const f of listing.files) selection.add(f.id); for (const d of listing.folders) selection.add(`folder:${d.id}`); }
    renderSelection();
    for (const cb of content.querySelectorAll<HTMLInputElement>("input[data-select]")) cb.checked = on;
  } }) as HTMLInputElement;

  function renderSelection(): void {
    selectionBar.replaceChildren();
    outlet.classList.toggle("kf-selecting", selection.size > 0);
    syncZip();
    if (selection.size === 0) return;
    const fileIds = [...selection].filter((s) => !s.startsWith("folder:"));
    const folderIds = [...selection].filter((s) => s.startsWith("folder:")).map((s) => s.slice("folder:".length));
    // A share link points at one file and the batch endpoint takes file ids, so with
    // folders in the selection Share and Move have nothing to act on. They say so
    // instead of doing nothing at all, and Trash handles both kinds.
    const files = fileIds.length > 0;
    // Zip archives the folder on screen, so it is off while rows are ticked. A keyboard
    // user tabs to a link that swallows clicks, so the reason has to reach them too: it
    // rides in the bar's hint, which the Zip link points at with aria-describedby.
    const hint = files
      ? "Zip archives the folder you are in, so it is off while rows are ticked."
      : "A folder has no share link and cannot be moved from here. Zip archives the folder you are in, so it is off while rows are ticked. Trash still works on it.";
    selectionBar.append(
      h("div", { class: "kf-card px-3 py-2 flex flex-wrap items-center gap-2" },
        h("span", { class: "kf-label" }, `${selection.size} selected`),
        h("div", { class: "flex-1" }),
        h("button", {
          class: "kf-btn",
          disabled: !files,
          "aria-describedby": files ? null : "kf-selection-hint",
          onClick: () => openShare(),
        }, icon("share", 14), "Share"),
        h("button", {
          class: "kf-btn",
          disabled: !files,
          "aria-describedby": files ? null : "kf-selection-hint",
          onClick: () => openMove(),
        }, "Move to…"),
        h("button", { class: "kf-btn kf-btn-danger", onClick: async () => {
          const what = [
            fileIds.length ? countOf(fileIds.length, "file") : "",
            folderIds.length ? `${countOf(folderIds.length, "folder")} and everything in them` : "",
          ].filter(Boolean).join(" and ");
          if (!(await confirmDialog("Move to trash", `Move ${what} to the trash?`, "Move to trash"))) return;
          for (const id of folderIds) await api.trashFolder(id);
          if (fileIds.length) await api.batch(fileIds, "delete");
          toast(folderIds.length ? "Moved to trash" : "Moved to trash");
          await refresh();
        } }, icon("trash", 14), "Trash"),
      ),
      h("p", { id: "kf-selection-hint", class: "kf-mono text-[11px] mt-1", style: "color: var(--kf-muted)" }, hint),
    );
  }

  function fileRow(file: FileRow): HTMLElement {
    const checkbox = h("input", { type: "checkbox", "data-select": file.id, "aria-label": `Select ${file.name}`,
      onChange: (e: Event) => {
        if ((e.target as HTMLInputElement).checked) selection.add(file.id); else selection.delete(file.id);
        renderSelection();
      } }) as HTMLInputElement;
    const row = h("div", { class: "kf-row", role: "row", tabindex: "0", "data-file": file.id },
      // The box is 13 px and the finger is not. The label around it is the hit area,
      // so tapping near the box toggles it the way every phone list does.
      h("label", { class: "kf-check" }, checkbox),
      h("div", { class: "kf-row-glyph w-6 flex justify-center", style: "color: var(--kf-muted)" }, thumbOrGlyph(file, 16, "w-6 h-6 object-cover rounded-sm")),
      h("div", { class: "col-name flex-1 min-w-0" },
        h("p", { class: "truncate text-[13px]" }, file.name),
        h("p", { class: "kf-mono text-[11px] md:hidden whitespace-nowrap overflow-hidden", style: "color: var(--kf-muted)", title: absoluteTime(file.created_at) },
          `${formatBytes(file.size)} · ${relativeTimeCompact(file.created_at)}`),
      ),
      h("div", { class: "col-size kf-mono text-[12px] w-24 text-right hidden md:block", style: "color: var(--kf-muted)" }, formatBytes(file.size)),
      h("div", { class: "col-mod kf-mono text-[12px] w-28 text-right hidden md:block", style: "color: var(--kf-muted)", title: absoluteTime(file.created_at) }, relativeTime(file.created_at)),
      h("div", { class: "col-actions flex items-center gap-1" },
        // On a phone these two fold into the menu: three 44 px buttons leave the name
        // column 96 px wide, and a row whose name is clipped tells you nothing. The
        // actions are the same actions, one tap further in.
        h("button", { class: "kf-row-act kf-btn kf-icon-btn kf-btn-quiet", "aria-label": `Preview ${file.name}`, onClick: (e: Event) => { e.stopPropagation(); openPreview(file); } }, icon("play", 14)),
        h("a", { class: "kf-row-act kf-btn kf-icon-btn kf-btn-quiet", href: api.downloadUrl(file.id), download: file.name, "aria-label": `Download ${file.name}` }, icon("download", 14)),
        h("button", { class: "kf-btn kf-icon-btn kf-btn-quiet", "aria-label": `More actions for ${file.name}`, onClick: (e: Event) => { e.stopPropagation(); openActions(file); } }, icon("more", 14)),
      ),
    );
    row.addEventListener("click", (e) => {
      if ((e.target as HTMLElement).closest("button, a, input")) return;
      openDetails(file);
    });
    // The row is in the tab order, so Enter and Space open it the way a click does.
    row.addEventListener("keydown", (e: KeyboardEvent) => {
      if (e.key !== "Enter" && e.key !== " ") return;
      e.preventDefault();
      openDetails(file);
    });
    return row;
  }

  function folderRow(folder: FolderRow): HTMLElement {
    const checkbox = h("input", { type: "checkbox", "data-select": `folder:${folder.id}`, "aria-label": `Select ${folder.name}`,
      onChange: (e: Event) => {
        if ((e.target as HTMLInputElement).checked) selection.add(`folder:${folder.id}`); else selection.delete(`folder:${folder.id}`);
        renderSelection();
      } }) as HTMLInputElement;
    return h("div", { class: "kf-row", role: "row" },
      h("label", { class: "kf-check" }, checkbox),
      h("div", { class: "kf-row-glyph w-6 flex justify-center", style: "color: var(--kf-muted)" }, icon("folder", 16)),
      h("a", { href: `/files${folder.path}`, class: "col-name flex-1 min-w-0 truncate text-[13px]" }, folder.name),
      // A folder has no size, and "folder" in a size column only repeats what the glyph
      // beside it already says. The slot stays empty; the modified time has its own column.
      h("div", { class: "col-size hidden md:block w-24" }),
      // The absolute time on hover, the same as a file row. A folder row had the
      // relative time and nothing behind it.
      h("div", { class: "col-mod kf-mono text-[12px] w-28 text-right hidden md:block", style: "color: var(--kf-muted)", title: absoluteTime(folder.updated_at) }, relativeTime(folder.updated_at)),
      h("div", { class: "col-actions flex items-center gap-1" },
        // The same shape as a file row: the thing you do most, then the menu. A folder
        // row used to end in a bare trash button while a file row ended in a menu, so the
        // same list offered two different rules for the same question.
        h("a", { class: "kf-row-act kf-btn kf-icon-btn kf-btn-quiet", href: api.folderZipUrl(folder.id), download: "", "aria-label": `Download ${folder.name} as zip` }, icon("download", 14)),
        h("button", { class: "kf-btn kf-icon-btn kf-btn-quiet", "aria-label": `More actions for ${folder.name}`, onClick: (e: Event) => { e.stopPropagation(); openFolderActions(folder); } }, icon("more", 14)),
      ),
    );
  }

  // A thumb that fails to load becomes the file glyph, so a row and a card show the
  // same thing instead of the browser's broken-image mark.
  function thumbOrGlyph(file: FileRow, size: number, className: string): Element {
    if (!file.thumb) return icon("file", size);
    return h("img", {
      src: api.thumbUrl(file.id), alt: "", class: className, loading: "lazy",
      onError: (e: Event) => { (e.target as HTMLImageElement).replaceWith(icon("file", size)); },
    });
  }

  function gridCard(file: FileRow): HTMLElement {
    const card = h("div", { class: "kf-grid-card", tabindex: "0", "data-file": file.id },
      h("div", { class: "kf-thumb" }, thumbOrGlyph(file, 40, "w-full h-full object-cover")),
      h("div", { class: "p-2" },
        h("p", { class: "truncate text-[12px]" }, file.name),
        h("p", { class: "kf-mono text-[11px]", style: "color: var(--kf-muted)" }, formatBytes(file.size)),
      ),
    );
    card.addEventListener("click", () => openPreview(file));
    return card;
  }

  // The list, drawn from `listing`. It is a function so a search can redraw it in place:
  // re-entering the whole view would rebuild the search input and take the caret with it,
  // which is how a second letter would land nowhere.
  function renderList(): void {
  const table = h("div", { class: "kf-card overflow-hidden" },
    h("div", { class: "kf-row kf-table-head hidden md:flex", style: "min-height:32px; background: var(--kf-surface-2)" },
      selectAll,
      h("div", { class: "w-6" }),
      h("div", { class: "col-name flex-1 kf-label" }, "Name"),
      h("div", { class: "col-size kf-label w-24 text-right hidden md:block" }, "Size"),
      h("div", { class: "col-mod kf-label w-28 text-right hidden md:block" }, "Modified"),
      h("div", { class: "w-[104px]" }),
    ),
    ...listing.folders.map(folderRow),
    ...listing.files.map(fileRow),
  );

  // The grid carries folders as well, so switching to it never hides the only other
  // way into a folder.
  function folderCard(folder: FolderRow): HTMLElement {
    return h("a", { href: `/files${folder.path}`, class: "kf-grid-card block", "data-folder": folder.id },
      h("div", { class: "kf-thumb" }, icon("folder", 40)),
      h("div", { class: "p-2" },
        h("p", { class: "truncate text-[12px]" }, folder.name),
        // The same slot a file card gives to its size. A folder has no size and no count
        // in the listing, so it says when it last changed, which is the other fact a
        // person wants from a folder and is true rather than a type the glyph shows.
        h("p", { class: "kf-mono text-[11px]", style: "color: var(--kf-muted)", title: absoluteTime(folder.updated_at) },
          `changed ${relativeTime(folder.updated_at)}`),
      ),
    );
  }

  const grid = h("div", { class: "grid grid-cols-2 sm:grid-cols-3 lg:grid-cols-4 gap-3" },
    ...listing.folders.map(folderCard),
    ...listing.files.map(gridCard),
  );

  const pinned = listing.folders.length > 0
    ? h("div", { class: "kf-pinned trove-only" },
        ...listing.folders.slice(0, 4).map((folder) =>
          h("a", { href: `/files${folder.path}`, class: "kf-pin" },
            h("div", { class: "flex items-center gap-2 mb-2", style: "color: var(--kf-muted)" }, icon("folder", 14),
              h("span", { class: "kf-eyebrow" }, "Pinned")),
            h("p", { class: "text-[13px] truncate" }, folder.name),
            h("p", { class: "kf-mono text-[11px] mt-1", style: "color: var(--kf-muted)" }, folder.path),
          ),
        ),
      )
    : null;

  // A folder bigger than one page of the listing says so: five hundred rows that look
  // complete is how a file gets lost.
  const shownItems = listing.files.length + listing.folders.length;
  const allItems = (listing.total_files ?? shownItems) + (listing.total_folders ?? 0);
  const capNotice = allItems > shownItems
    ? h("p", { class: "kf-mono text-[11px] mb-2", style: "color: var(--kf-muted)" },
        // The same words the app shows, so the two clients read the same sentence.
        `Showing the first ${shownItems} of ${allItems} items. Move some into folders to see the rest.`)
    : null;

  // A search is a question, and the answer needs a subject: the rows below are the
  // matches for the words in the box, and the box can be emptied without deleting the
  // characters one at a time. The count is of the rows this render drew, and the query is
  // the one they were fetched for, so the sentence cannot describe a search the list is
  // not answering. Same words as the desktop client.
  const matchesNotice = query
    ? h("div", { class: "flex items-center gap-2 mb-2" },
        h("p", { class: "kf-mono text-[11px]", style: "color: var(--kf-muted)" },
          `Showing ${shownItems} ${shownItems === 1 ? "match" : "matches"} for “${query}”`),
        h("button", {
          class: "kf-btn",
          onClick: () => { searchInput.value = ""; void nav(`/files${path === "/" ? "" : path}`); },
        }, "Clear search"),
      )
    : null;

  // The notice sits above the list: below two thousand rows, nobody reads it. Replaced,
  // not appended: a search redraws this list in place, and appending drew the new rows
  // under the old ones - two tables, the first of them answering a question nobody asked.
  content.replaceChildren(...[matchesNotice, capNotice, pinned, viewState.mode === "list" ? table : grid].filter(Boolean) as Node[]);
  if (listing.files.length === 0 && listing.folders.length === 0) {
    content.replaceChildren(emptyState(
      query ? "No matches here" : "This folder is empty",
      query ? `Nothing in this folder matches “${query}”.` : "Upload a file to fill it. Bots can fill it too, from Webhooks.",
      h("button", { class: "kf-btn kf-btn-primary", onClick: () => pickFiles() }, icon("upload", 14), "Upload files"),
    ));
  }
  }
  renderList();
  // The drop area is an instruction, not a control: the whole content area accepts a drop.
  // Its second line used to describe chunk size and hashing, which is the server's
  // business; what a person needs to know is that a broken upload picks up again.
  const drop = h("div", { class: "kf-drop mt-3" },
    // At the top level there is no path to name, and "upload to /" reads like a directory
    // listing of one slash.
    h("p", { class: "text-[13px]" },
      path === "/" ? "Drop files to upload here" : "Drop files to upload to ",
      path === "/" ? null : h("span", { class: "kf-mono" }, path)),
    h("p", { class: "text-[12px] mt-1" }, "If the connection drops, drop the same file here again. It continues from the last chunk the server kept."),
  );


  // drag and drop over the whole content area
  const onDragOver = (e: DragEvent) => { e.preventDefault(); drop.dataset.active = "true"; };
  const onDragLeave = () => { delete drop.dataset.active; };
  const onDrop = (e: DragEvent) => {
    e.preventDefault();
    delete drop.dataset.active;
    const files = Array.from(e.dataTransfer?.files ?? []);
    if (files.length) { uploads.enqueue(files, path); toast(`Uploading ${countOf(files.length, "file")}`); }
  };
  outlet.addEventListener("dragover", onDragOver);
  outlet.addEventListener("dragleave", onDragLeave);
  outlet.addEventListener("drop", onDrop);
  // A bot can add a file while the page sits in another tab, and there is no live channel
  // yet: coming back to the tab re-reads the folder once, so the list is never older than
  // the person looking at it. Not a timer: a page that re-reads itself on a clock is a
  // battery and a log problem that looks like progress.
  //
  // Only the tab coming back counts, not the window gaining focus. A window focus listener
  // here re-entered the whole view on the first click into the page, because a click gives
  // the window focus: the search field was focused by that press and then replaced a
  // moment later by the re-read, so a person who landed and started typing lost the field
  // and the characters with it. The same re-read replaced the sort box, the view toggle
  // and any ticked row. A tab that was never hidden has nothing to re-read.
  const rereadIfVisible = () => {
    if (document.visibilityState === "visible" && document.body.contains(outlet)) void refresh().catch(() => {});
  };
  document.addEventListener("visibilitychange", rereadIfVisible);
  // the next render into this outlet drops these listeners before adding its own
  reusable.kfCleanup = () => {
    outlet.removeEventListener("dragover", onDragOver);
    outlet.removeEventListener("dragleave", onDragLeave);
    outlet.removeEventListener("drop", onDrop);
    document.removeEventListener("visibilitychange", rereadIfVisible);
  };

  outlet.append(header, toolbar, transfers, selectionBar, content, drop);

  if (!prefersReducedMotion()) {
    const rows = content.querySelectorAll(".kf-row, .kf-grid-card");
    staggerIn(rows);
  }

  // ---- actions ----
  function pickFiles(): void {
    const input = h("input", { type: "file", multiple: true, style: "display:none" }) as HTMLInputElement;
    input.addEventListener("change", () => {
      const files = Array.from(input.files ?? []);
      if (files.length) uploads.enqueue(files, path);
      input.remove();
    });
    document.body.append(input);
    input.click();
  }

  function openNewFolder(): void {
    const name = h("input", { class: "kf-input", placeholder: "Folder name", "aria-label": "Folder name" }) as HTMLInputElement;
    let close = () => {};
    close = sheet({
      title: "New folder",
      body: name,
      actions: [
        { label: "Cancel", onClick: () => close() },
        { label: "Create", primary: true, onClick: async () => {
          if (!name.value.trim()) return;
          try {
            await api.newFolder(path, name.value.trim());
            close();
            toast("Folder created");
            await refresh();
          } catch (err) {
            failureNotice(err, `Could not create the folder ${name.value.trim()}`, () => api.newFolder(path, name.value.trim()));
          }
        } },
      ],
    });
  }

  function openPreview(file: FileRow): void {
    const body = h("div", { class: "kf-preview" });
    if (file.mime.startsWith("image/")) body.append(h("img", { src: api.downloadUrl(file.id, true), alt: file.name }));
    else if (file.mime.startsWith("video/")) body.append(h("video", { src: api.downloadUrl(file.id, true), controls: true, playsinline: true }));
    else if (file.mime.startsWith("audio/")) body.append(h("audio", { src: api.downloadUrl(file.id, true), controls: true }));
    else if (file.mime === "application/pdf") body.append(h("iframe", { src: api.downloadUrl(file.id, true), style: "width:100%;height:60vh;border:0;border-radius:var(--kf-radius)" }));
    else if (file.mime.startsWith("text/") || file.mime === "application/json") {
      const pre = h("pre", { class: "kf-mono text-[12px] p-3 overflow-auto", style: "background: var(--kf-surface-2); border-radius: var(--kf-radius); max-height: 60vh" }, "Loading…");
      body.append(pre);
      void fetch(api.downloadUrl(file.id, true))
        .then((r) => {
          if (!r.ok) throw new Error(`the server answered ${r.status}`);
          return r.text();
        })
        .then((text) => { pre.textContent = text.slice(0, 200_000); })
        .catch((err) => { pre.textContent = `This file could not be read. ${personMessage(err, "The preview failed.")}`; });
    } else {
      body.append(h("p", { class: "text-[13px]", style: "color: var(--kf-muted)" }, "No preview for this type. Download it instead."));
    }
    sheet({
      title: file.name,
      body,
      actions: [
        { label: "Copy address", onClick: async () => { await copyAndSay(location.origin + api.downloadUrl(file.id), "Address copied"); } },
        { label: "Download", primary: true, onClick: () => { location.href = api.downloadUrl(file.id); } },
      ],
    });
  }

  function openDetails(file: FileRow): void {
    const rows: [string, string][] = [
      ["Size", formatBytes(file.size)],
      ["Type", file.mime],
      ["Path", file.path],
      ["Created", absoluteTime(file.created_at)],
      ["Modified", absoluteTime(file.updated_at)],
      ["sha256", file.sha256],
    ];
    sheet({
      title: "Details",
      body: h("div", { class: "space-y-2" }, ...rows.map(([k, v]) =>
        h("div", { class: "flex gap-3 text-[12px]" },
          h("span", { class: "kf-label w-20 shrink-0" }, k),
          h("span", { class: "kf-mono break-all" }, v),
        ),
      )),
      // The sheet draws the hash across two lines so it fits; the button copies it as
      // the server gave it, because a value you have to select by hand out of a wrapped
      // block is a value you cannot use.
      actions: [
        { label: "Copy sha256", onClick: async () => { await copyAndSay(file.sha256, "sha256 copied"); } },
        { label: "Done", primary: true, onClick: () => {} },
      ],
    });
  }

  function openActions(file: FileRow): void {
    const name = h("input", { class: "kf-input", value: file.name, "aria-label": "File name" }) as HTMLInputElement;
    let close = () => {};
    close = sheet({
      title: file.name,
      body: h("div", { class: "space-y-3" },
        h("label", { class: "block" }, h("span", { class: "kf-label block mb-1" }, "Rename"), name),
        h("div", { class: "flex flex-wrap gap-2" },
          h("button", { class: "kf-btn", onClick: () => { close(); openPreview(file); } }, icon("play", 14), "Preview"),
          h("a", { class: "kf-btn", href: api.downloadUrl(file.id), download: file.name }, icon("download", 14), "Download"),
          h("button", { class: "kf-btn", onClick: async () => { await copyAndSay(location.origin + api.downloadUrl(file.id), "Address copied"); } }, icon("copy", 14), "Copy address"),
          // The other three buttons in this sheet close it first; this one opened a second
          // sheet on top, so a phone showed the share form with the actions sheet's own
          // Cancel and Save name clipped underneath it, and two dialogs claimed to be modal.
          h("button", { class: "kf-btn", onClick: () => { close(); openShare(file); } }, icon("share", 14), "Share link"),
          // The folder menu has had this since M1; a file could only be trashed by
          // selecting it first, which made the two menus look alike and act differently.
          h("button", { class: "kf-btn kf-btn-danger", onClick: async () => {
            close();
            if (!(await confirmDialog("Move file to trash", `Move “${file.name}” to the trash?`, "Move to trash"))) return;
            await api.batch([file.id], "delete");
            toast("Moved to trash");
            await refresh();
          } }, icon("trash", 14), "Move to trash"),
        ),
      ),
      actions: [
        { label: "Cancel", onClick: () => close() },
        { label: "Save name", primary: true, onClick: async () => {
          try {
            await api.rename(file.id, { name: name.value.trim() || file.name });
            close();
            await refresh();
          } catch (err) { failureNotice(err, `Could not rename ${file.name}`, () => api.rename(file.id, { name: name.value.trim() || file.name })); }
        } },
      ],
    });
  }

  function openFolderActions(folder: FolderRow): void {
    const trash = async (): Promise<void> => {
      if (!(await confirmDialog("Move folder to trash", `Move “${folder.name}” and everything in it to the trash?`, "Move to trash"))) return;
      await api.trashFolder(folder.id);
      toast("Folder moved to trash");
      await refresh();
    };
    let close = () => {};
    close = sheet({
      title: folder.name,
      body: h("div", { class: "flex flex-wrap gap-2" },
        h("a", { class: "kf-btn", href: `/files${folder.path}` }, icon("folder", 14), "Open"),
        h("a", { class: "kf-btn", href: api.folderZipUrl(folder.id), download: "" }, icon("download", 14), "Download as zip"),
        h("button", { class: "kf-btn kf-btn-danger", onClick: async () => { close(); await trash(); } }, icon("trash", 14), "Move to trash"),
      ),
      actions: [{ label: "Close", onClick: () => close() }],
    });
  }

  function openShare(file?: FileRow): void {
    const ids = file ? [file.id] : [...selection].filter((s) => !s.startsWith("folder:"));
    if (ids.length === 0) {
      failureNotice(new Error("A share link points at one file."), "Nothing to share");
      return;
    }
    const hours = h("select", { class: "kf-select", "aria-label": "Link expiry" },
      h("option", { value: "0" }, "No expiry"),
      h("option", { value: "1" }, "1 hour"),
      h("option", { value: "24" }, "1 day"),
      h("option", { value: "168" }, "7 days"),
      h("option", { value: "720" }, "30 days"),
    ) as HTMLSelectElement;
    const password = h("input", { class: "kf-input", placeholder: "Optional password", "aria-label": "Password" }) as HTMLInputElement;
    const result = h("div", { class: "space-y-2" });
    // One link per file, made once. The primary button used to stay armed and clear the
    // rows it had already drawn, so a second press made a second live link to the same
    // file and the first URL disappeared from the sheet while its link kept working.
    // Two links to one file are legitimate: New link on the Shares page makes another
    // with its own expiry or password, and that stays. This set only stops one sheet
    // from making a duplicate when the primary is pressed again, which used to hide the
    // first link from the sheet while it went on serving the file.
    const made = new Set<string>();
    let close = () => {};
    close = sheet({
      title: ids.length > 1 ? `Share ${ids.length} files` : "Share link",
      body: h("div", { class: "space-y-3" },
        h("label", { class: "block" }, h("span", { class: "kf-label block mb-1" }, "Expires"), hours),
        h("label", { class: "block" }, h("span", { class: "kf-label block mb-1" }, "Password"), password),
        result,
      ),
      actions: [
        { label: "Close", onClick: () => close() },
        { label: "Create link", primary: true, onClick: async (e: Event) => {
          const btn = e.currentTarget as HTMLButtonElement;
          for (const id of ids) {
            if (made.has(id)) continue;
            try {
              const share = await api.createShare(id, {
                expires_hours: Number(hours.value) || undefined,
                password: password.value || undefined,
              });
              made.add(id);
              const url = `${location.origin}/s/${share.share.slug}`;
              result.append(h("div", { class: "flex items-center gap-2" },
                h("input", { class: "kf-input", value: url, readOnly: true, "aria-label": "Share URL" }),
                h("button", { class: "kf-btn", onClick: async () => { await copyAndSay(url, "Link copied"); } }, icon("copy", 14)),
              ));
            } catch (err) {
              result.append(h("p", { class: "text-[12px]", style: "color: var(--kf-danger)" }, personMessage(err, "Could not create the link.")));
            }
          }
          // Every file in this sheet has its link: another press could only make a second
          // one, so the control stops being pressable and Close is the way out.
          if (made.size === ids.length) btn.dataset.locked = "true";
        } },
      ],
    });
  }

  function openMove(): void {
    const target = h("input", { class: "kf-input", placeholder: "/photos/2026", "aria-label": "Destination path" }) as HTMLInputElement;
    let close = () => {};
    close = sheet({
      title: "Move files",
      body: h("label", { class: "block" }, h("span", { class: "kf-label block mb-1" }, "Destination folder"), target),
      actions: [
        { label: "Cancel", onClick: () => close() },
        { label: "Move", primary: true, onClick: async () => {
          const ids = [...selection].filter((s) => !s.startsWith("folder:"));
          try {
            await api.batch(ids, "move", target.value.trim() || "/");
            close();
            toast(`Moved ${countOf(ids.length, "file")}`);
            await refresh();
          } catch (err) { failureNotice(err, `Could not move ${countOf(ids.length, "file")}`, () => api.batch(ids, "move", target.value.trim() || "/")); }
        } },
      ],
    });
  }

  // keep the panel in step while uploads run
  const onFinished = uploads.subscribe((items) => {
    const fresh = items.filter((i) => i.state === "done" && i.path === path && !listed.has(i.key));
    if (fresh.length) {
      for (const item of fresh) listed.add(item.key);
      if (document.body.contains(outlet)) {
        // Same rule as below: a refresh that fails is not news, the transfer row says why.
        void refresh().catch(() => {});
      }
    }
    if (items.length && items.every((i) => i.state === "done" || i.state === "error")) {
      // A refresh that fails here is not news: the transfer row already says what went
      // wrong, and an unhandled rejection would surface the same sentence twice.
      void api.me().then((me) => { store.storage = me.storage; refreshChrome(); }).catch(() => {});
    }
  });

  return new Promise<void>((resolve) => {
    queueMicrotask(() => { resolve(); });
    // unsubscribe when the view is replaced
    const observer = new MutationObserver(() => {
      if (!document.body.contains(outlet)) {
        unsubscribe();
        onFinished();
        observer.disconnect();
        reusable.kfCleanup?.();
      }
    });
    observer.observe(document.body, { childList: true, subtree: true });
  });
}
