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
  const path = el("span", "card-path", card.cwd || "");
  path.title = card.cwd;
  return path;
}

export function cardAriaLabel(card: CardView): string {
  const meta = [card.project, card.subtitle].filter(Boolean).join(" · ");
  return t("cardAria", { title: card.title, body: meta });
}

/** Footer metadata. When there is nothing to report beyond the status, Rust
 * repeats the title ("回复完成" under the title "回复完成"); drop that case.
 * Any extra part (mode, agent) keeps the full text, since "Explore" alone
 * would not say what it is. */
export function footNote(card: CardView): string {
  return card.subtitle === card.title ? "" : card.subtitle;
}

const SVG_NS = "http://www.w3.org/2000/svg";

/** Inline stroke icon. Unlike a text glyph it stays crisp at every font scale
 * and centred in its box. Each group is toggled by CSS through `i-<group>`. */
function icon(groups: Record<string, string[]>): SVGSVGElement {
  const svg = document.createElementNS(SVG_NS, "svg");
  svg.setAttribute("viewBox", "0 0 24 24");
  svg.setAttribute("aria-hidden", "true");
  for (const [group, paths] of Object.entries(groups)) {
    for (const d of paths) {
      const path = document.createElementNS(SVG_NS, "path");
      path.setAttribute("d", d);
      path.setAttribute("class", `i-${group}`);
      svg.appendChild(path);
    }
  }
  return svg;
}

/** Leading status chip. The card's `data-urgency` picks the glyph: a check for
 * completions, an exclamation mark for anything that waits on the user. */
export function statusChip(): HTMLElement {
  const chip = el("span", "card-status");
  chip.appendChild(
    icon({
      info: ["M5 12.5l4.2 4.2L19 7.5"],
      action: ["M12 6.5v6.8", "M12 17.4h.01"],
    }),
  );
  return chip;
}

/** Icon-only close button; the text alternatives stay on the element. */
export function iconButton(
  className: string,
  title: string,
  ariaLabel: string,
): HTMLButtonElement {
  const button = el("button", className);
  button.type = "button";
  button.title = title;
  button.setAttribute("aria-label", ariaLabel);
  button.appendChild(icon({ close: ["M6 6l12 12", "M18 6L6 18"] }));
  return button;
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

  // Only offer the fade and the expand toggle when the collapsed preview is
  // actually truncating. `is-clamped` is read together with `collapsed`, so it
  // does not need to change when the user expands.
  requestAnimationFrame(() => {
    const clamped = md.scrollHeight > body.clientHeight + 2;
    toggle.hidden = !clamped;
    body.classList.toggle("is-clamped", clamped);
  });

  return { body, toggle };
}
