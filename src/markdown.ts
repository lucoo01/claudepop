/** Markdown rendering for notification bodies.
 *
 * `html: false` escapes raw HTML from the transcript, and markdown-it's default
 * link validator rejects `javascript:` URLs. Links are rendered for reading;
 * clicks are handled by the surface so the webview never navigates away.
 */

import MarkdownIt from "markdown-it";

const md = new MarkdownIt({
  html: false,
  linkify: true,
  breaks: true,
  typographer: false,
});

export function renderMarkdown(text: string): string {
  return md.render(text);
}
