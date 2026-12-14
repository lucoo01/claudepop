/** Apply the persisted theme. `system` removes the attribute so CSS media
 * queries decide; `light` / `dark` force it. */

export type Theme = "system" | "light" | "dark";

export function applyTheme(theme: string): void {
  const root = document.documentElement;
  if (theme === "light" || theme === "dark") {
    root.dataset.theme = theme;
  } else {
    delete root.dataset.theme;
  }
}
