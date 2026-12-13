/** Card shape emitted by the Rust daemon. Keep in sync with daemon.rs::CardView. */
export interface Action {
  id: "focus" | "dismiss" | string;
  label: string;
}

export interface CardView {
  id: string;
  title: string;
  body: string;
  subtitle: string;
  urgency: "info" | "action";
  project: string;
  cwd: string;
  ttl_ms: number;
  actions: Action[];
}

export const MAX_VISIBLE = 4;

/** Element helper that never returns null, so callers stay linear. */
export function el<K extends keyof HTMLElementTagNameMap>(
  tag: K,
  className?: string,
  text?: string,
): HTMLElementTagNameMap[K] {
  const node = document.createElement(tag);
  if (className) node.className = className;
  if (text !== undefined) node.textContent = text;
  return node;
}

/** True when the OS asks for less motion. */
export function reducedMotion(): boolean {
  return window.matchMedia("(prefers-reduced-motion: reduce)").matches;
}
