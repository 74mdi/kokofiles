// Sign-in. One owner account; the first password is in data/INITIAL_PASSWORD on the server.
import { api } from "../api.ts";
import { h } from "../ui.ts";

export function renderLogin(root: HTMLElement, onSuccess: () => void | Promise<void>): void {
  const error = h("p", { class: "text-[12px] min-h-[16px]", style: "color: var(--kf-danger)", role: "alert" });
  const username = h("input", { class: "kf-input", name: "username", value: "owner", autocomplete: "username", "aria-label": "Username" }) as HTMLInputElement;
  const password = h("input", { class: "kf-input", name: "password", type: "password", autocomplete: "current-password", "aria-label": "Password", placeholder: "Password" }) as HTMLInputElement;
  const submit = h("button", { class: "kf-btn kf-btn-primary w-full justify-center", type: "submit" }, "Sign in") as HTMLButtonElement;

  const form = h("form", {
    class: "space-y-3",
    onSubmit: async (e: Event) => {
      e.preventDefault();
      error.textContent = "";
      submit.disabled = true;
      submit.textContent = "Signing in…";
      try {
        await api.login(username.value.trim() || "owner", password.value);
        await onSuccess();
      } catch (err) {
        error.textContent = err instanceof Error ? err.message : "Could not sign in.";
      } finally {
        submit.disabled = false;
        submit.textContent = "Sign in";
      }
    },
  },
    h("label", { class: "block" }, h("span", { class: "kf-label block mb-1" }, "Username"), username),
    h("label", { class: "block" }, h("span", { class: "kf-label block mb-1" }, "Password"), password),
    error,
    submit,
  );

  root.append(
    h("main", { class: "min-h-dvh grid place-items-center px-5" },
      h("div", { class: "w-full max-w-[360px]" },
        h("div", { class: "mb-8" },
          h("h1", { class: "kf-display text-[28px] mb-1" }, "KFiles"),
          h("p", { class: "kf-subtitle" }, "Your files, your server"),
        ),
        form,
        h("p", { class: "mt-6 text-[12px] leading-5", style: "color: var(--kf-muted)" },
          "The first password is written to ", h("code", { class: "kf-mono" }, "data/INITIAL_PASSWORD"), " on the machine running the server."),
      ),
    ),
  );
  password.focus();
}
