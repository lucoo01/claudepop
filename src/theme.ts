/** Apply the persisted theme. `system` removes the attribute so CSS media
 * queries decide; `light` / `dark` force it. */

export function applyTheme(theme: string): void {
  const root = document.documentElement;
  if (theme === "light" || theme === "dark") {
    root.dataset.theme = theme;
  } else {
    delete root.dataset.theme;
  }
}

/** Card background opacity; CSS falls back to 1 when the variable is unset. */
export function applyOpacity(value: number): void {
  const clamped = Math.min(1, Math.max(0.1, value));
  document.documentElement.style.setProperty(
    "--panel-opacity",
    String(clamped),
  );
}

/** Text scale; CSS falls back to 1 when the variable is unset. */
export function applyFontScale(value: number): void {
  const clamped = Number.isFinite(value)
    ? Math.min(1.5, Math.max(0.8, value))
    : 1;
  document.documentElement.style.setProperty("--font-scale", String(clamped));
}
