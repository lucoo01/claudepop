/**
 * Entry point: one Vite bundle serves three windows, chosen by `?view=`.
 * Loading a single bundle keeps the build simple and avoids a second HTML file
 * that would need its own CSP and asset list.
 */

import { invoke } from "@tauri-apps/api/core";

const view = new URLSearchParams(location.search).get("view") ?? "panel";

async function boot(): Promise<void> {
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
