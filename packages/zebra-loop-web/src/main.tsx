import { StrictMode } from "react";
import { createRoot } from "react-dom/client";
import App from "./App.tsx";
import { WasmEngine } from "./engine/wasm-engine.ts";

// One engine for as long as the page lives. It begins to load right away.
const engine = new WasmEngine();

createRoot(document.getElementById("root")!).render(
  <StrictMode>
    <App engine={engine} />
  </StrictMode>,
);
