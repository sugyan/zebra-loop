import path from "path";
import { fileURLToPath } from "url";
import { defineConfig } from "vitest/config";
import react from "@vitejs/plugin-react";
import tailwindcss from "@tailwindcss/vite";

const __dirname = path.dirname(fileURLToPath(import.meta.url));

// https://vite.dev/config/
export default defineConfig({
  // The path under which the site is served, such as `/zebra-loop/`.
  base: process.env.BASE_PATH ?? "/",
  plugins: [react(), tailwindcss()],
  resolve: {
    // zebra-loop-player is a `file:` link and has a React of its own in its
    // node_modules, for its tests. Without this the bundle would hold two
    // copies of React, and the hooks of the player would fail.
    dedupe: ["react", "react-dom"],
  },
  optimizeDeps: {
    // zebra-loop-player is source only: Vite compiles its files where they
    // are, so that hot reload and source maps point at them. zebra-loop-wasm
    // looks for its .wasm file beside itself, where a bundle would not have it.
    exclude: ["zebra-loop-player", "zebra-loop-wasm"],
  },
  // The worker imports the package as a module and finds its files by
  // `import.meta.url`.
  worker: { format: "es" },
  server: {
    fs: {
      // The player and the WebAssembly package are linked from there.
      allow: [
        path.resolve(__dirname, ".."),
        path.resolve(__dirname, "../../crates/zebra-loop-wasm/pkg"),
      ],
    },
  },
  test: {
    environment: "node",
    // The tests in e2e/ are for Playwright.
    include: ["src/**/*.test.{ts,tsx}"],
  },
});
