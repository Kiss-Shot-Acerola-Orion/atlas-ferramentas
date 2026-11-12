import { defineConfig } from "vite";
import { svelte } from "@sveltejs/vite-plugin-svelte";

export default defineConfig({
  plugins: [svelte()],
  // O Tauri espera a interface sempre na mesma porta.
  server: { port: 5173, strictPort: true },
  clearScreen: false,
});
