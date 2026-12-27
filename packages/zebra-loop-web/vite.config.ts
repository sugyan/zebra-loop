import { defineConfig } from "vite";
import react from "@vitejs/plugin-react";

// https://vite.dev/config/
export default defineConfig({
  // The path under which the site is served, such as `/zebra-loop/`.
  base: process.env.BASE_PATH ?? "/",
  plugins: [react()],
  // zebra-loop-wasm looks for its .wasm file beside itself, where a bundle would
  // not have it.
  optimizeDeps: { exclude: ["zebra-loop-wasm"] },
  // The dev server reads that package from there.
  server: { fs: { allow: [".", "../../crates/zebra-loop-wasm/pkg"] } },
});
