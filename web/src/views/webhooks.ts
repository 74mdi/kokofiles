// Webhooks: tokens that let a bot upload with one curl, and endpoints that receive signed events.
import { api, type Delivery, type Endpoint, type WebhookHit, type WebhookToken } from "../api.ts";
import { absoluteTime, confirmDialog, emptyState, formatBytes, h, icon, personMessage, relativeTime, sheet, timeUntil, toast } from "../ui.ts";
import { copyAndSay } from "../main.ts";

export async function webhooksView(outlet: HTMLElement): Promise<void> {
  const [tokenRes, endpointRes, eventRes] = await Promise.all([api.webhookTokens(), api.endpoints(), api.webhookEvents()]);
  const tokens = tokenRes.tokens;
  const endpoints = endpointRes.endpoints;
  // Named from the server's own list rather than typed here: the form and the sentence used
  // to carry their own copies, and they drifted from what the server emits.
  const webhookEvents = eventRes.events;
  const eventList = webhookEvents.length > 1 ? `${webhookEvents.slice(0, -1).join(", ")} and ${webhookEvents[webhookEvents.length - 1]}` : webhookEvents.join("");

  const render = () => {
    outlet.replaceChildren(
      h("header", { class: "mb-6" },
        h("p", { class: "kf-eyebrow mb-1 trove-only" }, "Automation"),
        h("h1", { class: "kf-display text-[24px]" }, "Webhooks"),
        h("p", { class: "kf-subtitle" }, "Bots upload with a token. Every event can notify a bot."),
      ),
      section("Inbound tokens", "Each token writes inside one folder and can carry a size cap and an expiry.",
        h("button", { class: "kf-btn kf-btn-primary", onClick: () => openNewToken() }, icon("plus", 14), "New token"),
        tokens.length === 0
          ? emptyState("No tokens yet", "Create one and hand the curl to your bot.", h("button", { class: "kf-btn", onClick: () => openNewToken() }, "Create a token"))
          : h("div", { class: "kf-card overflow-hidden" }, ...tokens.map(tokenRow)),
      ),
      section("Outbound endpoints", "Signed with Standard Webhooks: webhook-id, webhook-timestamp, webhook-signature.",
        h("button", { class: "kf-btn", onClick: () => openNewEndpoint() }, icon("plus", 14), "New endpoint"),
        endpoints.length === 0
          ? emptyState("No endpoints", `Point one at your bot and it will get ${eventList}.`, h("button", { class: "kf-btn", onClick: () => openNewEndpoint() }, "Add an endpoint"))
          : h("div", { class: "kf-card overflow-hidden" }, ...endpoints.map(endpointRow)),
      ),
    );
  };

  function section(title: string, detail: string, action: Node, body: Node): HTMLElement {
    return h("section", { class: "mb-8" },
      h("div", { class: "flex flex-wrap items-start justify-between gap-x-4 gap-y-2 mb-3" },
        h("div", {},
          h("h2", { class: "kf-display text-[17px]" }, title),
          h("p", { class: "text-[12px] mt-0.5", style: "color: var(--kf-muted)" }, detail),
        ),
        action,
      ),
      body,
    );
  }

  function tokenRow(token: WebhookToken): HTMLElement {
    const expired = token.expires_at !== null && token.expires_at <= Date.now() / 1000;
    // At 360 the name and the scope line both truncated to "Tele…" and "whk_…", so the
    // folder a token writes into and its expiry were not on the screen at all. The row
    // wraps instead, and the scope line breaks rather than being cut.
    return h("div", { class: "kf-row flex-wrap gap-y-2" },
      h("div", { class: "flex-1 min-w-[160px]" },
        h("p", { class: "text-[13px] truncate" }, token.name),
        h("p", { class: "kf-mono text-[11px] break-words", style: "color: var(--kf-muted)" },
          `${token.prefix}… → ${token.path}${token.max_bytes ? ` · max ${formatBytes(token.max_bytes)}` : ""}${token.expires_at ? (expired ? ` · expired ${relativeTime(token.expires_at)}` : ` · expires ${timeUntil(token.expires_at)}`) : ""}`),
      ),
      // The server refuses an expired token with 403, so a row that says "on" and
      // "expires just now" is the panel disagreeing with the door.
      h("span", { class: "kf-badge" }, h("span", { class: "kf-dot", style: `background: ${expired ? "var(--kf-muted)" : token.enabled ? "var(--kf-success)" : "var(--kf-muted)"}` }), expired ? "expired" : token.enabled ? "on" : "off"),
      h("div", { class: "flex flex-wrap items-center gap-1" },
        h("button", { class: "kf-btn kf-icon-btn kf-btn-quiet", "aria-label": "Show curl", onClick: () => showCurl(token) }, icon("code", 14)),
        h("button", { class: "kf-btn kf-icon-btn kf-btn-quiet", "aria-label": "Show log", onClick: () => showTokenLog(token) }, icon("list", 14)),
        h("button", { class: "kf-btn kf-icon-btn kf-btn-quiet", "aria-label": token.enabled ? "Disable token" : "Enable token", onClick: async () => {
          await api.updateWebhookToken(token.id, { enabled: !token.enabled });
          token.enabled = !token.enabled;
          render();
        } }, icon("power", 14)),
        h("button", { class: "kf-btn kf-icon-btn kf-btn-quiet", "aria-label": "Delete", onClick: async () => {
          if (!(await confirmDialog("Delete token", `Any bot still using ${token.prefix}… will get 404.`, "Delete"))) return;
          await api.deleteWebhookToken(token.id);
          tokens.splice(tokens.indexOf(token), 1);
          render();
        } }, icon("trash", 14)),
      ),
    );
  }

  function endpointRow(endpoint: Endpoint): HTMLElement {
    return h("div", { class: "kf-row" },
      h("div", { class: "flex-1 min-w-0" },
        h("p", { class: "text-[13px] truncate" }, endpoint.name),
        h("p", { class: "kf-mono text-[11px] truncate", style: "color: var(--kf-muted)" }, `${endpoint.url} · ${endpoint.events.join(", ")}`),
      ),
      h("div", { class: "flex flex-wrap items-center gap-1" },
        h("button", { class: "kf-btn text-[12px]", onClick: async () => {
          // What the endpoint said when it refused is the bot owner's diagnostic, and it
          // is in the delivery log. The toast is for the person who clicked, so it says
          // what happened and the status, never the endpoint's raw error text.
          try {
            const res = await api.testEndpoint(endpoint.id);
            if (res.ok) toast(`Ping delivered (${res.status})`);
            else toast(`Ping failed (${res.status}). The endpoint did not accept it.`, { tone: "bad" });
          } catch (err) {
            toast(personMessage(err, "Could not send the ping."), { tone: "bad" });
          }
        } }, "Test"),
        h("button", { class: "kf-btn kf-icon-btn kf-btn-quiet", "aria-label": "Show deliveries", onClick: () => showEndpointLog(endpoint) }, icon("list", 14)),
        h("button", { class: "kf-btn kf-icon-btn kf-btn-quiet", "aria-label": "Delete", onClick: async () => {
          if (!(await confirmDialog("Delete endpoint", "Deliveries to this URL stop now.", "Delete"))) return;
          await api.deleteEndpoint(endpoint.id);
          endpoints.splice(endpoints.indexOf(endpoint), 1);
          render();
        } }, icon("trash", 14)),
      ),
    );
  }

  function codeBlock(text: string): HTMLElement {
    const pre = h("pre", { class: "kf-mono text-[11px] p-3 overflow-auto", style: "background: var(--kf-surface-2); border-radius: var(--kf-radius); max-height: 240px; white-space: pre-wrap; word-break: break-all" }, text);
    return h("div", { class: "space-y-2" }, pre,
      h("button", { class: "kf-btn", onClick: async () => { await copyAndSay(text, "Copied"); } }, icon("copy", 14), "Copy"));
  }

  function showCurl(token: WebhookToken): void {
    const base = location.origin;
    // Shell-shaped, because this block is meant to be copied and run: a placeholder like
    // "…the token you saved…" is a literal string in a shell, so a person who pastes it
    // without reading gets a 401 that explains nothing. The desktop does the same.
    const example = token.curl.replace("$KFILES_URL", base).replace("<token>", "$KFILES_TOKEN");
    sheet({
      title: `${token.name} · curl`,
      body: h("div", { class: "space-y-3" },
        h("p", { class: "text-[12px]", style: "color: var(--kf-muted)" }, "The token is shown once, when you create it. If you did not save it, make a new one."),
        codeBlock(example),
        h("p", { class: "text-[12px]", style: "color: var(--kf-muted)" }, "Multipart works too, and ?name= overrides the stored name."),
      ),
      actions: [{ label: "Close", primary: true, onClick: () => {} }],
    });
  }

  async function showTokenLog(token: WebhookToken): Promise<void> {
    const { hits } = await api.webhookTokenLog(token.id);
    sheet({
      title: `${token.name} · hits`,
      body: hits.length === 0
        ? h("p", { class: "text-[13px]", style: "color: var(--kf-muted)" }, "No hits yet.")
        : h("div", { class: "kf-card overflow-hidden", style: "max-height:60vh;overflow:auto" },
            ...hits.map((hit: WebhookHit) =>
              h("div", { class: "kf-row", style: "min-height:36px" },
                h("span", { class: "kf-mono text-[11px] w-24", style: "color: var(--kf-muted)", title: absoluteTime(hit.ts) }, relativeTime(hit.ts)),
                h("span", { class: "kf-mono text-[11px] flex-1 truncate" }, hit.filename ?? "—"),
                h("span", { class: "kf-mono text-[11px] w-20 text-right" }, formatBytes(hit.bytes)),
                h("span", { class: "kf-badge", style: hit.status >= 400 ? "color: var(--kf-danger)" : "" }, `${hit.status} ${hit.result}`),
              ),
            ),
          ),
      actions: [{ label: "Close", primary: true, onClick: () => {} }],
    });
  }

  async function showEndpointLog(endpoint: Endpoint): Promise<void> {
    const { deliveries } = await api.endpointLog(endpoint.id);
    sheet({
      title: `${endpoint.name} · deliveries`,
      body: deliveries.length === 0
        ? h("p", { class: "text-[13px]", style: "color: var(--kf-muted)" }, "Nothing delivered yet.")
        : h("div", { class: "kf-card overflow-hidden", style: "max-height:60vh;overflow:auto" },
            ...deliveries.map((d: Delivery) =>
              h("div", { class: "kf-row", style: "min-height:36px" },
                h("div", { class: "flex-1 min-w-0" },
                  h("div", { class: "flex items-center gap-2" },
                    h("span", { class: "kf-mono text-[11px] w-24 shrink-0", style: "color: var(--kf-muted)", title: absoluteTime(d.created_at) }, relativeTime(d.created_at)),
                    h("span", { class: "kf-mono text-[11px] flex-1 truncate" }, d.type),
                    h("span", { class: "kf-mono text-[11px] w-10 text-right shrink-0" }, `×${d.attempts}`),
                    h("span", { class: "kf-badge shrink-0", style: d.state === "delivered" ? "" : "color: var(--kf-danger)" }, `${d.state}${d.last_status ? ` ${d.last_status}` : ""}`),
                  ),
                  // A delivery that died used to say "dead" and leave you to guess. The
                  // sentence says what happened; the raw text is behind a disclosure that
                  // names itself, because a bot owner sometimes needs the exact error and
                  // nobody needs it in their face.
                  d.state !== "delivered" && (d.last_error || d.last_status)
                    ? h("div", { class: "mt-1" },
                        h("p", { class: "text-[12px]", style: "color: var(--kf-muted)" }, deliveryReason(d)),
                        d.last_error
                          ? h("details", { class: "mt-1" },
                              h("summary", { class: "kf-mono text-[11px] cursor-pointer", style: "color: var(--kf-muted)" }, "Raw error"),
                              h("pre", { class: "kf-mono text-[11px] whitespace-pre-wrap break-all mt-1", style: "color: var(--kf-muted)" }, d.last_error),
                            )
                          : null,
                      )
                    : null,
                ),
              ),
            ),
          ),
      actions: [{ label: "Close", primary: true, onClick: () => {} }],
    });
  }

  /** What went wrong with a delivery, in a sentence, before the raw text behind it. */
  function deliveryReason(d: Delivery): string {
    if (d.last_status && d.last_status >= 400) return `The target answered HTTP ${d.last_status}.`;
    const raw = (d.last_error ?? "").toLowerCase();
    if (raw.includes("timed out") || raw.includes("timeout") || raw.includes("aborted")) {
      return "The target did not answer in time.";
    }
    if (raw.includes("refused") || raw.includes("econnrefused")) return "The target refused the connection.";
    if (raw.includes("enotfound") || raw.includes("getaddrinfo")) return "The target's host name could not be found.";
    if (raw) return "The target could not be reached.";
    return `The delivery ${d.state}.`;
  }

  function openNewToken(): void {
    const name = h("input", { class: "kf-input", placeholder: "Telegram bot", "aria-label": "Token name" }) as HTMLInputElement;
    const path = h("input", { class: "kf-input", value: "/bot-uploads", "aria-label": "Folder" }) as HTMLInputElement;
    const maxMb = h("input", { class: "kf-input", type: "number", min: "0", placeholder: "No cap", "aria-label": "Max size in MB" }) as HTMLInputElement;
    const hours = h("input", { class: "kf-input", type: "number", min: "0", placeholder: "Never", "aria-label": "Expires in hours" }) as HTMLInputElement;
    let close = () => {};
    close = sheet({
      title: "New inbound token",
      body: h("div", { class: "space-y-3" },
        h("label", { class: "block" }, h("span", { class: "kf-label kf-field-label block mb-1" }, "Name"), name),
        h("label", { class: "block" }, h("span", { class: "kf-label kf-field-label block mb-1" }, "Folder"), path),
        h("div", { class: "grid grid-cols-2 gap-3" },
          h("label", { class: "block" }, h("span", { class: "kf-label kf-field-label block mb-1" }, "Max size (MB)"), maxMb),
          h("label", { class: "block" }, h("span", { class: "kf-label kf-field-label block mb-1" }, "Expires (hours)"), hours),
        ),
      ),
      actions: [
        { label: "Cancel", onClick: () => close() },
        { label: "Create", primary: true, onClick: async () => {
          try {
            const made = await api.createWebhookToken({
              name: name.value.trim() || "bot",
              path: path.value.trim() || "/bot-uploads",
              max_bytes: Number(maxMb.value) ? Number(maxMb.value) * 1024 * 1024 : 0,
              expires_hours: Number(hours.value) || 0,
            });
            close();
            const curl = made.token.curl.replace("$KFILES_URL", location.origin).replace("<token>", made.secret);
            sheet({
              title: "Token created",
              body: h("div", { class: "space-y-3" },
                h("p", { class: "text-[13px]" }, "This is the only time the token is shown. It is stored as a hash."),
                codeBlock(curl),
              ),
              actions: [{ label: "Done", primary: true, onClick: async () => {
                const again = await api.webhookTokens();
                tokens.splice(0, tokens.length, ...again.tokens);
                render();
              } }],
            });
          } catch (err) { toast(personMessage(err, "Could not create the token."), { tone: "bad" }); }
        } },
      ],
    });
  }

  function openNewEndpoint(): void {
    const name = h("input", { class: "kf-input", placeholder: "My bot", "aria-label": "Endpoint name" }) as HTMLInputElement;
    const url = h("input", { class: "kf-input", placeholder: "https://bot.example.com/kfiles", "aria-label": "Endpoint URL" }) as HTMLInputElement;
    const events = h("input", { class: "kf-input", value: "*", "aria-label": "Events" }) as HTMLInputElement;
    let close = () => {};
    close = sheet({
      title: "New endpoint",
      body: h("div", { class: "space-y-3" },
        h("label", { class: "block" }, h("span", { class: "kf-label kf-field-label block mb-1" }, "Name"), name),
        h("label", { class: "block" }, h("span", { class: "kf-label kf-field-label block mb-1" }, "URL"), url),
        h("label", { class: "block" }, h("span", { class: "kf-label kf-field-label block mb-1" }, "Events (* or comma separated)"), events),
        h("p", { class: "text-[11px]", style: "color: var(--kf-muted)" }, webhookEvents.join(", ")),
      ),
      actions: [
        { label: "Cancel", onClick: () => close() },
        { label: "Add", primary: true, onClick: async () => {
          try {
            const made = await api.createEndpoint({
              name: name.value.trim() || "endpoint",
              url: url.value.trim(),
              events: events.value.split(",").map((s) => s.trim()).filter(Boolean),
            });
            close();
            sheet({
              title: "Endpoint added",
              body: h("div", { class: "space-y-3" },
                h("p", { class: "text-[13px]" }, "Verify deliveries with this secret:"),
                codeBlock(`${made.secret}\n\n// node\nimport { createHmac, timingSafeEqual } from "node:crypto";\nconst expected = "v1," + createHmac("sha256", Buffer.from(secret.slice(6), "base64"))\n  .update(id + "." + ts + "." + rawBody).digest("base64");\ntimingSafeEqual(Buffer.from(expected), Buffer.from(signature));`),
              ),
              actions: [{ label: "Done", primary: true, onClick: async () => {
                const again = await api.endpoints();
                endpoints.splice(0, endpoints.length, ...again.endpoints);
                render();
              } }],
            });
          } catch (err) { toast(personMessage(err, "Could not add the endpoint."), { tone: "bad" }); }
        } },
      ],
    });
  }

  render();
}
