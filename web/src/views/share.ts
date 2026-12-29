// Public share page: /s/:slug. No session needed; the password (if any) is asked for here.
import { formatBytes, h, icon } from "../ui.ts";

/** A file type as a word, for a page a stranger reads. "application/pdf" is a header. */
function typeName(mime: string): string {
  const type = (mime || "").toLowerCase();
  if (type === "application/pdf") return "PDF";
  if (type.startsWith("image/")) return "Image";
  if (type.startsWith("video/")) return "Video";
  if (type.startsWith("audio/")) return "Audio";
  if (type.startsWith("text/")) return "Text";
  if (type === "application/zip") return "Zip";
  return "File";
}

export async function shareView(outlet: HTMLElement, slug: string): Promise<void> {
  let password = "";

  const card = h("div", { class: "kf-card p-6 w-full max-w-[420px]" });

  const load = async (): Promise<void> => {
    const url = `/api/share/${slug}${password ? `?password=${encodeURIComponent(password)}` : ""}`;
    const res = await fetch(url);
    const body = await res.json().catch(() => ({}));
    card.replaceChildren();
    // 403 is a password that did not work, not a dead link: it keeps the form and says so,
    // because a mistyped password used to land on "This link is not available" with no way
    // back to the field.
    if (res.status === 401 || res.status === 403) {
      const input = h("input", { class: "kf-input", type: "password", placeholder: "Password", "aria-label": "Share password" }) as HTMLInputElement;
      card.append(
        h("h1", { class: "kf-display text-[20px] mb-1" }, "This link is protected"),
        h("p", { class: "text-[12px] mb-4", style: "color: var(--kf-muted)" }, res.status === 403 ? "That password did not work. Try again." : "Enter the password the sender gave you."),
        h("form", { class: "flex gap-2", onSubmit: (e: Event) => { e.preventDefault(); password = input.value; void load(); } },
          input,
          h("button", { class: "kf-btn kf-btn-primary", type: "submit" }, "Open"),
        ),
      );
      input.focus();
      return;
    }
    if (!res.ok) {
      // Three different things end a link, and the server names which one it was: a link the
      // sender turned off, one that ran out of time, and one whose file was deleted. The
      // page used to fold all of them into "may have revoked it, or the file is gone",
      // because a revoked slug answered 404 like a slug that never existed - the client
      // could not tell them apart even though it had a sentence for each. The title says
      // what happened; the line under it says what to do about it.
      const code = String((body as { error?: string }).error ?? "");
      const [title, line] =
        code === "revoked"
          ? ["This link was revoked", "The sender turned this link off. Ask them for a new one."]
          : code === "expired"
            ? ["This link has expired", "Ask the sender for a new link."]
            : code === "gone"
              ? ["The file is gone", "The file behind this link was deleted. Ask the sender for a new link."]
              : ["This link is not available", "Check the address, or ask the sender for a new link."];
      card.append(
        h("h1", { class: "kf-display text-[20px] mb-1" }, title),
        h("p", { class: "text-[12px]", style: "color: var(--kf-muted)" }, line),
      );
      return;
    }
    const download = `/api/share/${slug}/download${password ? `?password=${encodeURIComponent(password)}` : ""}`;
    card.append(
      h("p", { class: "kf-label mb-2" }, "Shared file"),
      h("h1", { class: "kf-display text-[20px] break-all mb-1" }, body.file.name),
      h("p", { class: "kf-mono text-[12px] mb-5", style: "color: var(--kf-muted)" },
        `${formatBytes(body.file.size)} · ${typeName(body.file.mime)}${body.share.expires_at ? ` · expires ${new Date(body.share.expires_at * 1000).toLocaleDateString()}` : ""}`),
      h("a", { class: "kf-btn kf-btn-primary w-full justify-center", href: download, download: "" }, icon("download", 14), "Download"),
      h("p", { class: "kf-mono text-[11px] mt-4", style: "color: var(--kf-muted)" }, `served by KFiles · ${body.share.downloads} download${body.share.downloads === 1 ? "" : "s"}`),
    );
  };

  outlet.replaceChildren(h("div", { class: "min-h-dvh grid place-items-center px-5" }, card));
  await load();
}
