/**
 * Corner panel: a single continuous stack of cards, zero gap between them.
 *
 * Timer policy: every card owns its own countdown, but the countdown pauses
 * while the pointer is anywhere over the stack — moving between cards should not
 * reset a neighbour's timer. Dismissal is reported back to Rust, which owns the
 * window height, so the window shrinks as cards leave.
 */

import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import {
  cardAriaLabel,
  createMarkdownBody,
  pathLine,
  projectBadge,
} from "./card";
import { t } from "./i18n";
import { CardView, el } from "./ipc";
import { maxVisible, setMaxVisible, type UiState } from "./ui";

interface Entry {
  card: CardView;
  node: HTMLElement;
  remaining: number;
  timer: number | null;
  startedAt: number;
}

const app = document.getElementById("app")!;
const stack = el("div", "stack empty");
let overflowNode: HTMLElement | null = null;
app.appendChild(stack);

const entries: Entry[] = [];
/** Cards pushed past the visible limit; shown in the "+N" row. */
const collapsed: CardView[] = [];
let hovering = false;

// Dragging the panel: grab a card's header row. Rust moves the window from
// the real cursor position, so DPI and multi-monitor coordinates stay right.
let dragPointer: number | null = null;
let dragStart = { x: 0, y: 0 };
let dragActive = false;
let dragMoveQueued = false;
/** Timestamp of the last drag end, used to swallow the trailing card click. */
let lastDragEnd = 0;

function endDrag(ev: PointerEvent): void {
  if (ev.pointerId !== dragPointer) return;
  dragPointer = null;
  if (stack.hasPointerCapture(ev.pointerId)) {
    stack.releasePointerCapture(ev.pointerId);
  }
  if (!dragActive) return;
  dragActive = false;
  stack.classList.remove("dragging");
  lastDragEnd = Date.now();
  void invoke("panel_drag_end").catch(() => {});
}

stack.addEventListener("pointerdown", (ev) => {
  if (ev.button !== 0) return;
  if (!(ev.target as HTMLElement).closest(".card-head")) return;
  dragPointer = ev.pointerId;
  dragStart = { x: ev.screenX, y: ev.screenY };
  dragActive = false;
  stack.setPointerCapture(ev.pointerId);
});

stack.addEventListener("pointermove", (ev) => {
  if (ev.pointerId !== dragPointer) return;
  if (!dragActive) {
    if (Math.hypot(ev.screenX - dragStart.x, ev.screenY - dragStart.y) < 4) {
      return;
    }
    dragActive = true;
    stack.classList.add("dragging");
    void invoke("panel_drag_begin").catch(() => {});
  }
  if (dragMoveQueued) return;
  dragMoveQueued = true;
  requestAnimationFrame(() => {
    dragMoveQueued = false;
    if (dragActive) void invoke("panel_drag_update").catch(() => {});
  });
});

stack.addEventListener("pointerup", endDrag);
stack.addEventListener("pointercancel", endDrag);

function startTimer(entry: Entry): void {
  if (hovering || entry.card.ttl_ms <= 0) return;
  entry.startedAt = Date.now();
  entry.timer = window.setTimeout(
    () => dismiss(entry.card.id),
    entry.remaining,
  );
}

function pauseTimers(): void {
  for (const e of entries) {
    if (e.timer === null) continue;
    window.clearTimeout(e.timer);
    e.timer = null;
    e.remaining = Math.max(0, e.remaining - (Date.now() - e.startedAt));
  }
}

function resumeTimers(): void {
  for (const e of entries) startTimer(e);
}

stack.addEventListener("pointerenter", () => {
  hovering = true;
  stack.classList.add("paused");
  pauseTimers();
});

stack.addEventListener("pointerleave", () => {
  hovering = false;
  stack.classList.remove("paused");
  resumeTimers();
});

function buildCard(card: CardView): HTMLElement {
  const node = el("div", "card");
  node.dataset.urgency = card.urgency;
  node.dataset.id = card.id;
  node.tabIndex = 0;
  node.setAttribute("role", "button");
  node.setAttribute("aria-label", cardAriaLabel(card));

  const head = el("div", "card-head");
  head.appendChild(el("span", "dot"));
  head.appendChild(projectBadge(card));
  head.appendChild(pathLine(card));

  const close = el("button", "card-close", "✕");
  close.title = t("close");
  close.setAttribute("aria-label", t("closeAria"));
  close.addEventListener("click", (ev) => {
    ev.stopPropagation();
    void dismiss(card.id);
  });

  const title = el("div", "card-title", card.title);
  title.title = card.title;

  const { body, toggle } = createMarkdownBody(card.body, syncGeometry);

  const foot = el("div", "card-foot");
  foot.appendChild(el("span", "card-sub", card.subtitle));
  foot.appendChild(toggle);

  node.append(head, close, title, body, foot);

  const open = () => void openProject(card);
  node.addEventListener("click", () => {
    // The pointerup that finishes a drag also fires a click on the card.
    if (Date.now() - lastDragEnd < 300) return;
    open();
  });
  node.addEventListener("keydown", (ev) => {
    // Let the close button, toggle and links handle their own keys.
    if ((ev.target as HTMLElement).closest("button, a")) return;
    if (ev.key === "Enter" || ev.key === " ") {
      ev.preventDefault();
      open();
    } else if (ev.key === "Escape") {
      void dismiss(card.id);
    }
  });

  return node;
}

async function openProject(card: CardView): Promise<void> {
  try {
    if (card.click_action === "settings") {
      await invoke("open_settings");
    } else {
      await invoke<boolean>("focus_project", { cwd: card.cwd });
    }
  } catch (e) {
    console.error("card click failed", e);
  }
  await dismiss(card.id);
}

async function dismiss(id: string): Promise<void> {
  const idx = entries.findIndex((e) => e.card.id === id);
  if (idx >= 0) {
    const entry = entries[idx];
    if (entry.timer !== null) window.clearTimeout(entry.timer);
    entries.splice(idx, 1);
    entry.node.remove();
    // Promote a collapsed card into the freed slot.
    const promoted = collapsed.shift();
    if (promoted) {
      pushEntry(promoted);
      // Eviction removed its dedupe mapping; restore it so a later notice for
      // the same session+kind replaces this card instead of duplicating it.
      void invoke("restore_dedupe", {
        key: promoted.dedupe_key,
        id: promoted.id,
      }).catch(() => {});
    }
  } else {
    const ci = collapsed.findIndex((c) => c.id === id);
    if (ci >= 0) collapsed.splice(ci, 1);
  }

  renderOverflow();
  await invoke("dismiss", { id, surface: "panel" }).catch(() => {});

  if (entries.length === 0 && collapsed.length === 0) {
    stack.classList.add("empty");
  }
  syncGeometry();
}

function pushEntry(card: CardView): void {
  const node = buildCard(card);
  // The overflow row is always last; insert new/promoted cards before it.
  if (overflowNode) stack.insertBefore(node, overflowNode);
  else stack.appendChild(node);
  const entry: Entry = {
    card,
    node,
    remaining: card.ttl_ms,
    timer: null,
    startedAt: 0,
  };
  entries.push(entry);
  startTimer(entry);
}

/** Last geometry sent to Rust, so re-syncs stay idempotent instead of looping. */
let lastGeometry = "";

/**
 * Tell Rust how big the panel should be. The frontend is the source of truth:
 * it is the only place that knows which cards are rendered after eviction,
 * folding and expiry.
 */
function syncGeometry(): void {
  // Measure at full width: a transient scrollbar (window still at the old
  // height, or content clamped to the screen) narrows every card and inflates
  // the wrapped height. Restore overflow and the scroll offset afterwards.
  const prevOverflow = stack.style.overflowY;
  const prevScroll = stack.scrollTop;
  stack.style.overflowY = "hidden";
  // Cards have variable heights (expanded Markdown), so measure the rendered
  // stack instead of assuming one fixed row per card.
  const height = Array.from(stack.children).reduce(
    (sum, child) => sum + child.getBoundingClientRect().height,
    0,
  );
  stack.style.overflowY = prevOverflow;
  stack.scrollTop = prevScroll;

  // Round up: Rust sizes the window in physical pixels, and a window even a
  // fraction shorter than its content makes the stack scroll.
  const rounded = Math.ceil(height);
  const geometry = `${rounded}|${entries.length}|${collapsed.length > 0}`;
  if (geometry === lastGeometry) return;
  lastGeometry = geometry;
  void invoke("panel_resize", {
    visible: entries.length,
    overflow: collapsed.length > 0,
    height: rounded,
  }).catch((e) => console.error("panel_resize failed", e));
}

// Content can settle after the synchronous measurement (Markdown images, web
// fonts, or a scrollbar appearing/disappearing). Re-sync whenever the stack's
// box changes; syncGeometry dedupes, so this converges instead of looping.
new ResizeObserver(() => syncGeometry()).observe(stack);

function renderOverflow(): void {
  const hidden = collapsed.length;

  if (hidden <= 0) {
    overflowNode?.remove();
    overflowNode = null;
    return;
  }

  if (!overflowNode) {
    overflowNode = el("div", "overflow");
    overflowNode.setAttribute("role", "button");
    overflowNode.tabIndex = 0;
    overflowNode.addEventListener("click", () => clearCollapsed());
    overflowNode.addEventListener("keydown", (ev) => {
      if (ev.key === "Enter" || ev.key === " ") {
        ev.preventDefault();
        clearCollapsed();
      }
    });
    stack.appendChild(overflowNode);
  }
  // Folded cards are older ones pushed out by newer arrivals. Raising the
  // configured limit promotes them back (see the config-changed listener).
  overflowNode.textContent = t("clearOlder", { n: hidden });
  overflowNode.title = t("clearOlderTitle");
}

/** Drop every folded card and tell the daemon, so its count matches. */
function clearCollapsed(): void {
  const gone = collapsed.splice(0, collapsed.length);
  for (const card of gone) {
    void invoke("dismiss", { id: card.id, surface: "panel" }).catch(() => {});
  }
  renderOverflow();
  syncGeometry();
}

/** Move the oldest visible card into the folded list. Returns false when empty. */
function evictOldest(): boolean {
  const oldest = entries.shift();
  if (!oldest) return false;
  if (oldest.timer !== null) window.clearTimeout(oldest.timer);
  oldest.node.remove();
  collapsed.push(oldest.card);
  void invoke("dismiss", { id: oldest.card.id, surface: "panel" }).catch(
    () => {},
  );
  return true;
}

function addCard(card: CardView): void {
  stack.classList.remove("empty");

  // When the stack is full, evict the oldest visible card so the newest one is
  // always readable. Hiding new cards behind a "+N" row means the user cannot
  // see the notification that just happened, which defeats the purpose.
  // Evicted cards move to the folded list; their dedupe entry is dropped so a
  // later notice for the same session+kind renders fresh.
  while (entries.length >= maxVisible() && evictOldest()) {}

  pushEntry(card);
  renderOverflow();
  syncGeometry();
}

/** Keep the strip sized to what it shows. */
function reportSize(): void {
  // Rust owns the window rect; nothing to do here beyond CSS. Hook kept for
  // clarity if we later add a measured-height path.
}

void reportSize;

/** Resolves once every event listener is attached. The daemon waits for this
 * (via `frontend_ready`) before emitting, so no card is dropped on startup. */
export const ready: Promise<void> = Promise.all([
  listen<CardView>("card", (event) => addCard(event.payload)),
  listen<{ id: string; card: CardView }>("replace", (event) => {
    const { id, card } = event.payload;
    const entry = entries.find((e) => e.card.id === id);
    if (!entry) {
      // The card may already have expired; render the new one normally.
      addCard(card);
      return;
    }
    if (entry.timer !== null) window.clearTimeout(entry.timer);
    entry.card = card;
    entry.remaining = card.ttl_ms;
    const fresh = buildCard(card);
    entry.node.replaceWith(fresh);
    entry.node = fresh;
    startTimer(entry);
    // The replaced card may be shorter/taller (different Markdown body).
    syncGeometry();
  }),
  listen<UiState>("config-changed", (event) => {
    setMaxVisible(event.payload.max_visible);
    while (entries.length > maxVisible() && evictOldest()) {}
    // Raising the limit should refill the panel from the folded list.
    while (entries.length < maxVisible() && collapsed.length > 0) {
      const card = collapsed.shift();
      if (!card) break;
      pushEntry(card);
      void invoke("restore_dedupe", {
        key: card.dedupe_key,
        id: card.id,
      }).catch(() => {});
    }
    // Re-localise existing chrome; card titles come from Rust and update on the
    // next notice.
    for (const entry of entries) {
      const close = entry.node.querySelector<HTMLButtonElement>(".card-close");
      if (close) {
        close.title = t("close");
        close.setAttribute("aria-label", t("closeAria"));
      }
      entry.node.setAttribute("aria-label", cardAriaLabel(entry.card));
    }
    renderOverflow();
    syncGeometry();
  }),
]).then(() => undefined);

document.addEventListener("keydown", (ev) => {
  if (ev.key === "Escape" && entries.length > 0) {
    void dismiss(entries[entries.length - 1].card.id);
  }
});
