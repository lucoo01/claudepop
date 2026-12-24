/**
 * Centred alert: one card for events that need attention.
 *
 * Action cards stay until the user decides. Info cards (when "centred" is the
 * configured position) auto-dismiss after their TTL; hovering pauses that
 * timer. Escape or a button dismisses either kind.
 */

import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import {
  cardAriaLabel,
  createMarkdownBody,
  footNote,
  iconButton,
  pathLine,
  projectBadge,
  statusChip,
} from "./card";
import { t } from "./i18n";
import { CardView, el } from "./ipc";
import type { UiState } from "./ui";

const app = document.getElementById("app")!;
const shell = el("div", "alert-shell");
app.appendChild(shell);

let current: CardView | null = null;
let hintEl: HTMLElement | null = null;
let timer: number | null = null;
let remaining = 0;
let startedAt = 0;
let hovering = false;

function clearTimer(): void {
  if (timer !== null) {
    window.clearTimeout(timer);
    timer = null;
  }
}

function startTimer(): void {
  if (hovering || !current || current.urgency !== "info" || current.ttl_ms <= 0) {
    return;
  }
  const id = current.id;
  startedAt = Date.now();
  timer = window.setTimeout(() => void dismissCard(id), remaining);
}

function pauseTimer(): void {
  if (timer === null) return;
  window.clearTimeout(timer);
  timer = null;
  remaining = Math.max(0, remaining - (Date.now() - startedAt));
}

function resizeAlert(box: HTMLElement): void {
  // +24 accounts for the shell's 12px padding on each side.
  void invoke("alert_resize", { height: box.scrollHeight + 24 }).catch(() => {});
}

function build(card: CardView): HTMLElement {
  const box = el("div", "alert");
  const cardId = card.id;
  box.dataset.urgency = card.urgency;
  box.setAttribute("role", "alertdialog");
  box.setAttribute("aria-label", cardAriaLabel(card));

  const head = el("div", "card-head");
  head.appendChild(statusChip());
  head.appendChild(projectBadge(card));
  head.appendChild(pathLine(card));

  // Always-visible close: dismiss without opening the project.
  const close = iconButton("alert-close", t("close"), t("closeAria"));
  close.addEventListener("click", () => void dismissCard(cardId));
  head.appendChild(close);

  const title = el("div", "card-title", card.title);
  title.title = card.title;

  const { body, toggle } = createMarkdownBody(card.body, () => resizeAlert(box));
  const foot = el("div", "alert-foot");
  const note = footNote(card);
  if (note) foot.appendChild(el("span", "card-sub", note));
  foot.appendChild(toggle);

  const actions = el("div", "actions");
  for (const a of card.actions) {
    const btn = el("button", "btn", a.label);
    // Reminders only: a popup never navigates or moves focus elsewhere.
    btn.addEventListener("click", () => void dismissCard(cardId));
    actions.appendChild(btn);
  }

  // One footer row: the hint on the left, the buttons on the right.
  hintEl = el("div", "alert-hint", t("alertHint"));
  const row = el("div", "alert-actions-row");
  row.append(hintEl, actions);
  box.append(head, title, body, foot, row);
  return box;
}

function show(card: CardView): void {
  clearTimer();
  current = card;
  remaining = card.ttl_ms;
  const box = build(card);
  shell.replaceChildren(box);
  // Let Rust grow the window to the card's natural height; the shell keeps the
  // card centred inside it.
  resizeAlert(box);
  startTimer();
}

/** Dismiss only if `id` is still on screen. A newer card may have replaced it
 * while an action was awaiting, and hiding the window then would be wrong. */
async function dismissCard(id: string): Promise<void> {
  if (current?.id !== id) return;
  clearTimer();
  current = null;
  // The window is about to hide; a stale `hovering` would suppress the next
  // info card's timer until the pointer leaves a window it is no longer over.
  hovering = false;
  shell.replaceChildren();
  await invoke("dismiss", { id, surface: "alert" }).catch(() => {});
}

shell.addEventListener("pointerenter", () => {
  hovering = true;
  pauseTimer();
});

shell.addEventListener("pointerleave", () => {
  hovering = false;
  startTimer();
});

// `card` and `replace` are addressed to one window with `emit_to`. A listener
// must name that window: the default target (`Any`) also receives what was
// sent to the other surface, and shows every card twice.
const target = { kind: "WebviewWindow", label: "alert" } as const;

/** Resolves once every event listener is attached; the daemon waits for this
 * before emitting. */
export const ready: Promise<void> = Promise.all([
  listen<CardView>("card", (event) => show(event.payload), { target }),
  // Same session + kind again: re-render in place rather than stacking.
  listen<{ id: string; card: CardView }>(
    "replace",
    (event) => show(event.payload.card),
    { target },
  ),
  listen<UiState>("config-changed", () => {
    if (hintEl) hintEl.textContent = t("alertHint");
  }),
]).then(() => undefined);

document.addEventListener("keydown", (ev) => {
  if (ev.key === "Escape" && current) {
    ev.preventDefault();
    void dismissCard(current.id);
  }
});
