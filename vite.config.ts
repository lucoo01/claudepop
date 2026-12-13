import { defineConfig } from "vite";

// Tauri expects a fixed port and does not want vite to clear the screen.
export default defineConfig({
  clearScreen: false,
  server: {
    port: 5199,
    strictPort: true,
    watch: { ignored: ["**/src-tauri/**"] },
  },
  build: {
    target: "chrome105",
    minify: "esbuild",
    sourcemap: false,
  },
});
