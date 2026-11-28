import { defineConfig } from "vite";
import { chameleonGrant } from "@materia-technologies-inc/chameleon-grant/vite";

// Tauri runs the dev server on a fixed port and serves `dist/` in a build.
// https://v2.tauri.app/start/frontend/vite/
export default defineConfig({
  plugins: [chameleonGrant()],
  clearScreen: false,
  server: {
    port: 1420,
    strictPort: true,
    watch: { ignored: ["**/src-tauri/**", "**/target/**"] },
  },
  build: {
    target: "es2022",
  },
});
