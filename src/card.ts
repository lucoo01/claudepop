/** Shared Markdown body with a collapsed preview and an expand toggle. */

import { t } from "./i18n";
import { el } from "./ipc";
import { renderMarkdown } from "./markdown";

export interface MarkdownBody {
  body: HTMLElement;
  toggle: HTMLButtonElement;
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
