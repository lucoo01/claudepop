/** Runtime UI state shared by the three views. */

export interface UiState {
  theme: string;
  lang: string;
  max_visible: number;
  panel_opacity: number;
  font_scale: number;
  version: string;
  /** False where the app cannot replace itself (macOS): no "update" button. */
  installable: boolean;
}

let state: UiState = {
  theme: "system",
  lang: "zh",
  max_visible: 4,
  panel_opacity: 1,
  font_scale: 1,
  version: "",
  installable: false,
};

export function setUi(next: UiState): void {
  state = next;
}

export function maxVisible(): number {
  return state.max_visible;
}

export function setMaxVisible(value: number): void {
  state.max_visible = value;
}
