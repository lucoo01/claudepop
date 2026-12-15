/**
 * Entry point: one Vite bundle serves three windows, chosen by `?view=`.
 * Loading a single bundle keeps the build simple and avoids a second HTML file
 * that would need its own CSP and asset list.
 */

import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import { setLang } from "./i18n";
import { applyFontScale, applyOpacity, applyTheme } from "./theme";
import { setUi, type UiState } from "./ui";

const params = new URLSearchParams(location.search);
const view = params.get("view") ?? "panel";
const showsCards = view !== "settings";

// Synchronous first paint: the URL carries the values Rust used when it created
// the window. `get_ui` below supplies the authoritative, resolved values.
applyTheme(params.get("theme") ?? "system");
setLang(params.get("lang") ?? "zh");
applyFontScale(Number(params.get("font_scale") ?? "1"));
if (showsCards) applyOpacity(Number(params.get("opacity") ?? "1"));

async function boot(): Promise<void> {
  try {
    const state = await invoke<UiState>("get_ui");
    setUi(state);
    applyTheme(state.theme);
    setLang(state.lang);
    applyFontScale(state.font_scale);
    if (showsCards) applyOpacity(state.panel_opacity);
  } catch (e) {
    console.error("get_ui failed", e);
  }

  // Live updates from the settings window or tray actions.
  void listen<UiState>("config-changed", (event) => {
    setUi(event.payload);
    applyTheme(event.payload.theme);
    setLang(event.payload.lang);
    applyFontScale(event.payload.font_scale);
    if (showsCards) applyOpacity(event.payload.panel_opacity);
  }).catch((e) => console.error("config-changed listener failed", e));

  switch (view) {
    case "panel": {
      const mod = await import("./panel");
      await mod.ready;
      await invoke("frontend_ready", { view }).catch((e) =>
        console.error("frontend_ready failed", e),
      );
      break;
    }
    case "alert": {
      const mod = await import("./alert");
      await mod.ready;
      await invoke("frontend_ready", { view }).catch((e) =>
        console.error("frontend_ready failed", e),
      );
      break;
    }
    case "settings":
      await import("./settings");
      break;
    default:
      document.getElementById("app")!.textContent = `unknown view: ${view}`;
  }
}

void boot();
