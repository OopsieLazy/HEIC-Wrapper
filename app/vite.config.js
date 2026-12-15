import { defineConfig } from "vite";

// Tauri expects a fixed port and never wants Vite to clear the Rust log.
export default defineConfig({
  clearScreen: false,
  server: {
    port: 1420,
    strictPort: true,
    watch: {
      // Rust rebuilds are driven by the Tauri CLI, not Vite.
      ignored: ["**/src-tauri/**"],
    },
  },
});
