// Share links: what exists, when it expires, how many downloads, and revoke.
import { api, type FileRow, type Share } from "../api.ts";
import { confirmDialog, copyText, emptyState, formatBytes, h, icon, relativeTime, sheet, timeUntil, toast } from "../ui.ts";
import { copyAndSay } from "../main.ts";

export async function sharesView(outlet: HTMLElement): Promise<void> {
  const { shares } = await api.shares();

  const render = () => {
    outlet.replaceChildren(
      h("header", { class: "mb-5 flex flex-wrap items-start justify-between gap-x-4 gap-y-2" },
        h("div", {},
          h("p", { class: "kf-eyebrow mb-1 trove-only" }, "Sharing"),
        h("h1", { class: "kf-display text-[24px]" }, "Shares"),
          h("p", { class: "kf-subtitle" }, "Links anyone can open, with optional expiry and password"),
        ),
        h("button", { class: "kf-btn kf-btn-primary", onClick: () => openNew() }, icon("plus", 14), "New link"),
      ),
      shares.length === 0
        ? emptyState("No share links", "Pick a file and create a link that expires when you say.", h("button", { class: "kf-btn", onClick: () => openNew() }, "Create a link"))
        : h("div", { class: "kf-card overflow-hidden" },
            h("div", { class: "kf-row kf-table-head hidden md:flex", style: "min-height:32px;background:var(--kf-surface-2)" },
              h("div", { class: "flex-1 kf-label" }, "File"),
              h("div", { class: "kf-label w-40" }, "Expires"),
              h("div", { class: "kf-label w-24 text-right" }, "Downloads"),
              h("div", { class: "w-[120px]" }),
            ),
            ...shares.map((share) => shareRow(share)),
          ),
    );
  };

  function shareRow(share: Share): HTMLElement {
    const url = `${location.origin}/s/${share.slug}`;
    return h("div", { class: "kf-row" },
      h("div", { class: "flex-1 min-w-0" },
        // The badge sits outside the truncating name, or the ellipsis eats it: a link
        // with a password is a different thing from one without.
        h("div", { class: "flex items-center gap-2 min-w-0" },
          h("p", {
            class: "truncate text-[13px]",
            // A dead link reads as dead where the name is, and the EXPIRES column keeps
            // saying when the link would have died. The column used to answer "revoked",
            // which is a state in a column headed by a date, so someone scanning for when
            // their links end got a word instead of a time.
            style: share.revoked ? "color: var(--kf-muted);text-decoration:line-through" : undefined,
          }, share.name),
          share.revoked ? h("span", { class: "kf-badge shrink-0" }, "revoked") : null,
          share.password ? h("span", { class: "kf-badge shrink-0" }, "password") : null),
        h("p", { class: "kf-mono text-[11px] truncate", style: "color: var(--kf-muted)" }, url),
        // The two columns below are hidden under md, so on a phone these facts ride on
        // one mono line instead of disappearing.
        h("p", { class: "kf-mono text-[11px] truncate md:hidden", style: "color: var(--kf-muted)" },
          `${share.expires_at ? timeUntil(share.expires_at) : "no expiry"} · ${share.downloads} download${share.downloads === 1 ? "" : "s"}`),
      ),
      h("div", { class: "kf-mono text-[12px] w-40 hidden md:block", style: "color: var(--kf-muted)" },
        // timeUntil looks forward; relativeTime answers the past.
        share.expires_at ? timeUntil(share.expires_at) : "no expiry"),
      h("div", { class: "kf-mono text-[12px] w-24 text-right hidden md:block" }, String(share.downloads)),
      // A revoked link has no action left worth offering. Copy link put a URL on the
      // clipboard that now 404s, Open link opened that 404, and Revoke asked to revoke
      // something that already was. The row itself stays, because the server keeps it:
      // it is the record that the link existed and when it stopped working.
      share.revoked ? null : h("div", { class: "flex items-center gap-1" },
        h("button", { class: "kf-btn kf-icon-btn kf-btn-quiet", "aria-label": "Copy link", onClick: async () => { await copyAndSay(url, "Link copied"); } }, icon("copy", 14)),
        h("a", { class: "kf-btn kf-icon-btn kf-btn-quiet", href: url, target: "_blank", rel: "noopener", "aria-label": "Open link" }, icon("chevron", 14)),
        h("button", { class: "kf-btn kf-icon-btn kf-btn-quiet", "aria-label": "Revoke link", onClick: async () => {
          // Nine of twelve links can point at the same file, so the dialog names which
          // one: the file, and the /s/ path that tells this link from its neighbours.
          if (!(await confirmDialog("Revoke this link", `The link /s/${share.slug} to ${share.name} stops working immediately for anyone holding it.`, "Revoke"))) return;
          await api.revokeShare(share.id);
          toast("Link revoked");
          const again = await api.shares();
          shares.splice(0, shares.length, ...again.shares);
          render();
        } }, icon("trash", 14)),
      ),
    );
  }

  async function openNew(): Promise<void> {
    const listing = await api.list("/");
    const all: FileRow[] = [...listing.files];
    for (const folder of listing.folders) {
      const inner = await api.list(folder.path);
      all.push(...inner.files);
    }
    if (all.length === 0) { toast("Upload a file first", { tone: "bad" }); return; }

    const pick = h("select", { class: "kf-select", "aria-label": "File" },
      ...all.map((f) => h("option", { value: f.id }, `${f.name} · ${formatBytes(f.size)}`)),
    ) as HTMLSelectElement;
    const hours = h("select", { class: "kf-select", "aria-label": "Expiry" },
      h("option", { value: "0" }, "No expiry"),
      h("option", { value: "24" }, "1 day"),
      h("option", { value: "168" }, "7 days"),
      h("option", { value: "720" }, "30 days"),
    ) as HTMLSelectElement;
    const password = h("input", { class: "kf-input", placeholder: "Optional password", "aria-label": "Password" }) as HTMLInputElement;
    let close = () => {};
    close = sheet({
      title: "New share link",
      body: h("div", { class: "space-y-3" },
        h("label", { class: "block" }, h("span", { class: "kf-label kf-field-label block mb-1" }, "File"), pick),
        h("label", { class: "block" }, h("span", { class: "kf-label kf-field-label block mb-1" }, "Expires"), hours),
        h("label", { class: "block" }, h("span", { class: "kf-label kf-field-label block mb-1" }, "Password"), password),
      ),
      actions: [
        { label: "Cancel", onClick: () => close() },
        { label: "Create", primary: true, onClick: async () => {
          const made = await api.createShare(pick.value, {
            expires_hours: Number(hours.value) || undefined,
            password: password.value || undefined,
          });
          const copied = await copyText(`${location.origin}/s/${made.share.slug}`);
          toast(copied ? "Link created and copied" : "Link created; copy it from the row", { tone: copied ? "ok" : "bad" });
          close();
          const again = await api.shares();
          shares.splice(0, shares.length, ...again.shares);
          render();
        } },
      ],
    });
  }

  render();
}
