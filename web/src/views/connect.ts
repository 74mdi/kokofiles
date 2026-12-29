// Connect phone: a QR the app scans, the server fingerprint, and the paired device list.
import { api, type Device } from "../api.ts";
import { confirmDialog, countdown, emptyState, h, icon, personMessage, relativeTime, toast } from "../ui.ts";
import { copyAndSay } from "../main.ts";

/** The app sends a word like "android" or "ios"; a sentence capitalises it and knows iOS. */
function platformName(raw: string): string {
  const word = raw.trim().toLowerCase();
  if (word === "ios") return "iOS";
  if (word === "android") return "Android";
  // The server records "unknown" when a client sent no platform. It says what is true rather
  // than guessing, and the list should read as a sentence and not as the server's word.
  if (word === "unknown" || !word) return "Not recorded";
  return word[0].toUpperCase() + word.slice(1);
}

export async function connectView(outlet: HTMLElement): Promise<void> {
  let qr: { code: string; svg: string; expires_at: number; fingerprint: string; url: string } | null = null;
  let devices: Device[] = [];
  let fingerprint = "";

  // 280 px is the code's natural size, not a floor: at 200 % zoom the layout is 195 CSS px
  // wide and a fixed 280 pushed the whole page sideways.
  const qrBox = h("div", { class: "kf-card kf-qr-box p-4 w-full max-w-[280px]" },
    // The box is on the page before the code arrives: an empty card with nothing in it
    // reads as a broken page, and it was one when the request failed.
    h("p", { class: "text-[13px]", style: "color: var(--kf-muted)" }, "Making a code…"));
  const deviceList = h("div", { class: "kf-card overflow-hidden" });
  const fingerprintEl = h("p", { class: "kf-mono text-[11px] break-all", style: "color: var(--kf-muted)" });

  async function load(): Promise<void> {
    let res: { devices: Device[]; fingerprint: string };
    try {
      res = await api.devices();
    } catch (err) {
      deviceList.replaceChildren(h("p", { class: "p-4 text-[13px]", style: "color: var(--kf-danger)" },
        personMessage(err, "Could not read the paired devices. Try Refresh devices.")));
      return;
    }
    devices = res.devices;
    fingerprint = res.fingerprint;
    fingerprintEl.textContent = `server fingerprint ${fingerprint}`;
    renderDevices();
  }

  // The code lives for minutes, so it says how many are left and counts down.
  let tick: number | undefined;
  function expiryLine(expiresAt: number): HTMLElement {
    const el = h("p", { class: "kf-mono text-[11px] mt-2", style: "color: var(--kf-muted)" });
    const paint = () => {
      // The view is replaced without a teardown hook, so the countdown stops itself
      // once its line is off the page instead of ticking into a detached node.
      if (!el.isConnected) { clearInterval(tick); return; }
      const left = expiresAt - Date.now() / 1000;
      el.textContent = left > 0 ? `expires in ${countdown(expiresAt)}` : "expired, make a new code";
    };
    paint();
    if (tick) clearInterval(tick);
    tick = setInterval(paint, 1000) as unknown as number;
    return el;
  }

  async function newCode(): Promise<void> {
    try {
      qr = await api.pairQr();
    } catch (err) {
      qrBox.replaceChildren(h("p", { class: "text-[13px]", style: "color: var(--kf-danger)" },
        personMessage(err, "Could not make a code. Try New code again.")));
      return;
    }
    qrBox.replaceChildren(
      h("div", { html: qr.svg, class: "mb-3", "aria-hidden": "true" }),
      h("p", { class: "kf-label mb-1" }, "Pairing code"),
      h("div", { class: "flex flex-wrap items-center gap-2" },
        h("p", { class: "kf-mono kf-pair flex-1" }, qr.code),
        h("button", { class: "kf-btn kf-icon-btn", "aria-label": "Copy code", onClick: async () => { await copyAndSay(qr!.code, "Code copied"); } }, icon("copy", 14)),
      ),
      expiryLine(qr.expires_at),
      h("p", { class: "kf-mono text-[11px] mt-1 break-all", style: "color: var(--kf-muted)" }, qr.url),
    );
  }

  function renderDevices(): void {
    deviceList.replaceChildren(
      ...(devices.length === 0
        ? [emptyState("No devices paired", "Open KFiles on the phone, choose Connect, and scan the code.")]
        : devices.map((device) =>
            h("div", { class: "kf-row" },
              h("div", { class: "flex-1 min-w-0" },
                h("p", { class: "text-[13px] truncate" }, device.name),
                h("p", { class: "kf-mono text-[11px]", style: "color: var(--kf-muted)" },
                  `${platformName(device.platform)} · paired ${relativeTime(device.created_at)}${device.last_seen_at ? ` · seen ${relativeTime(device.last_seen_at)}` : ""}${device.revoked_at ? " · revoked" : ""}`),
              ),
              device.revoked_at
                ? h("span", { class: "kf-badge" }, "revoked")
                : h("button", { class: "kf-btn kf-btn-danger text-[12px]", onClick: async () => {
                    if (!(await confirmDialog("Revoke device", `${device.name} loses access immediately.`, "Revoke"))) return;
                    await api.revokeDevice(device.id);
                    toast("Device revoked");
                    await load();
                  } }, "Revoke"),
            ),
          )),
    );
  }

  outlet.replaceChildren(
    h("header", { class: "mb-6" },
      h("p", { class: "kf-eyebrow mb-1 trove-only" }, "Devices"),
        h("h1", { class: "kf-display text-[24px]" }, "Connect phone"),
      h("p", { class: "kf-subtitle" }, "Scan once. The app keeps a device token, not your password."),
    ),
    // Stacked until there is room for two columns. A flex row with a shrinking text
    // column put the instructions in a 40px gutter at 360px, and the QR box beside them.
    h("div", { class: "flex flex-col md:flex-row flex-wrap gap-6 items-start mb-8" },
      qrBox,
      h("div", { class: "flex-1 min-w-0 space-y-3 w-full" },
        h("p", { class: "text-[13px] leading-6" }, "In the KFiles app: ", h("span", { class: "kf-mono" }, "Connect"), " → ", h("span", { class: "kf-mono" }, "Scan QR"), ". The code works once and expires in five minutes."),
        fingerprintEl,
        h("div", { class: "flex flex-wrap gap-2" },
          h("button", { class: "kf-btn kf-btn-primary", onClick: () => void newCode() }, icon("qr", 14), "New code"),
          h("button", { class: "kf-btn", onClick: () => void load() }, icon("refresh", 14), "Refresh devices"),
        ),
      ),
    ),
    h("section", {},
      h("h2", { class: "kf-display text-[17px] mb-3" }, "Paired devices"),
      deviceList,
    ),
  );

  await newCode();
  await load();
}
