/**
 * Centred alert: one blocking card for events that stop Claude.
 *
 * It stays until the user decides. Escape or "忽略" dismisses; "前往处理"
 * focuses the editor window and dismisses. Hovering does not pause it because
 * it has no timer — action cards wait indefinitely.
 */

import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import { CardView, el } from "./ipc";

const app = document.getElementById("app")!;
const shell = el("div", "alert-shell");
app.appendChild(shell);

let current: CardView | null = null;

function build(card: CardView): HTMLElement {
  const box = el("div", "alert");
  box.dataset.urgency = card.urgency;
  box.setAttribute("role", "alertdialog");
  box.setAttribute("aria-label", `${card.title}。${card.body}`);

  const head = el("div", "card-head");
  head.appendChild(el("span", "dot"));
  head.appendChild(el("span", "card-title", card.title));

  const body = el("div", "card-body", card.body);
  const sub = el("div", "card-sub", card.subtitle);

  const actions = el("div", "actions");
  for (const a of card.actions) {
    const btn = el("button", a.id === "focus" ? "btn primary" : "btn", a.label);
    btn.addEventListener("click", async () => {
      if (a.id === "focus") {
        try {
          await invoke<boolean>("focus_project", { cwd: card.cwd });
        } catch (e) {
          console.error(e);
        }
      }
      await dismiss();
    });
    actions.appendChild(btn);
  }

  box.append(head, body, sub, actions);
  return box;
}

async function dismiss(): Promise<void> {
  current = null;
  shell.replaceChildren();
  await invoke("dismiss", { id: "alert", surface: "alert" }).catch(() => {});
}

/** Resolves once every event listener is attached; the daemon waits for this
 * before emitting. */
export const ready: Promise<void> = Promise.all([
  listen<CardView>("card", (event) => {
    current = event.payload;
    shell.replaceChildren(build(event.payload));
    // Focus the primary action so the dialog is keyboard-reachable. This window
    // is focusable(false) until the user interacts, so this is a no-op unless
    // the daemon enabled focus for this surface.
    const primary = shell.querySelector<HTMLButtonElement>(".btn.primary");
    primary?.focus({ preventScroll: true });
  }),
  // Same session + kind again: re-render in place rather than stacking.
  listen<{ id: string; card: CardView }>("replace", (event) => {
    current = event.payload.card;
    shell.replaceChildren(build(event.payload.card));
  }),
]).then(() => undefined);

document.addEventListener("keydown", (ev) => {
  if (ev.key === "Escape" && current) {
    ev.preventDefault();
    void dismiss();
  }
});
