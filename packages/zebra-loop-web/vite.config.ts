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
    // are, so that hot reload and source maps point at them.
    exclude: ["zebra-loop-player"],
  },
  server: {
    fs: {
      allow: [path.resolve(__dirname, "..")],
    },
  },
  test: {
    environment: "node",
  },
});
