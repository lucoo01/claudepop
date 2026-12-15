/** Shared card pieces: project header, Markdown body and the expand toggle. */

import { t } from "./i18n";
import { CardView, el } from "./ipc";
import { renderMarkdown } from "./markdown";

export interface MarkdownBody {
  body: HTMLElement;
  toggle: HTMLButtonElement;
}

export function projectLabel(card: CardView): string {
  if (card.project) return card.project;
  const trimmed = card.cwd.replace(/[\\/]+$/, "");
  const leaf = trimmed.split(/[\\/]/).pop();
  return leaf || card.cwd || "?";
}

/** Prominent project pill shown above the conversation title. */
export function projectBadge(card: CardView): HTMLElement {
  const label = projectLabel(card);
  const badge = el("span", "card-project", label);
  badge.title = card.cwd || label;
  return badge;
}

/** Full working directory next to the project pill, truncated by CSS. */
export function pathLine(card: CardView): HTMLElement {
  const path = el("span", "card-path", card.cwd || projectLabel(card));
  path.title = card.cwd;
  return path;
}

export function cardAriaLabel(card: CardView): string {
  const meta = [card.project, card.subtitle].filter(Boolean).join(" · ");
  return t("cardAria", { title: card.title, body: meta });
}

export function createMarkdownBody(
  text: string,
  onResize: () => void,
): MarkdownBody {
  const body = el("div", "card-body collapsed");
  const md = el("div", "md");
  md.innerHTML = renderMarkdown(text);
  body.appendChild(md);

  // Reading the body (selecting text, clicking a link) must not open the
  // project or navigate the webview.
  body.addEventListener("click", (ev) => {
    ev.stopPropagation();
    if ((ev.target as HTMLElement).closest("a")) {
      ev.preventDefault();
    }
  });
  md.querySelectorAll<HTMLAnchorElement>("a").forEach((anchor) => {
    anchor.title = anchor.getAttribute("href") ?? "";
  });

  const toggle = el("button", "card-toggle", t("expand"));
  toggle.type = "button";
  toggle.hidden = true;
  toggle.addEventListener("click", (ev) => {
    ev.preventDefault();
    ev.stopPropagation();
    const expanded = body.classList.toggle("expanded");
    body.classList.toggle("collapsed", !expanded);
    toggle.textContent = t(expanded ? "collapse" : "expand");
    requestAnimationFrame(onResize);
  });

  // Only offer expand when the collapsed preview is actually truncating.
  requestAnimationFrame(() => {
    toggle.hidden = md.scrollHeight <= body.clientHeight + 2;
  });

  return { body, toggle };
}
