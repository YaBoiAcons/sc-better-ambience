import { svelte } from "@sveltejs/vite-plugin-svelte";
import { defineConfig } from "vite";

export default defineConfig({
  plugins: [svelte()],
  clearScreen: false,
  server: { host: "127.0.0.1", port: 5183, strictPort: true },
  // WebView2 updates itself, so no old browsers need support.
  build: { target: "chrome120", assetsInlineLimit: 0 },
});
