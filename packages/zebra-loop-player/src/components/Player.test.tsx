// @vitest-environment happy-dom
import { act } from "react";
import { createRoot } from "react-dom/client";
import { expect, it, onTestFinished } from "vitest";
import type { ZebraLoopEngine } from "../engine/types";
import { easy8 } from "../fixtures";
import { Player } from "./Player";

// Lets React know that the updates below are wrapped in act().
(
  globalThis as { IS_REACT_ACT_ENVIRONMENT?: boolean }
).IS_REACT_ACT_ENVIRONMENT = true;

const engine: ZebraLoopEngine = {
  generatePuzzle: () => Promise.reject(new Error("not used")),
  requestHint: () => Promise.reject(new Error("not used")),
  randomSeed: () => 0n,
};

it("shows the puzzle between its header and its controls, not the solution", () => {
  const container = document.createElement("div");
  const root = createRoot(container);
  onTestFinished(() => act(() => root.unmount()));
  act(() => root.render(<Player {...easy8} engine={engine} />));

  const [header, board, controls] = container.firstElementChild!.children;
  expect(header.getAttribute("data-slot")).toBe("header");
  expect(board.querySelectorAll("[data-cell]")).toHaveLength(64);
  expect(board.querySelectorAll("[data-layer=marks] [data-side]")).toHaveLength(
    0,
  );
  expect(controls.getAttribute("data-slot")).toBe("controls");
});
