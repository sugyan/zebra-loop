// @vitest-environment happy-dom
import { act, useRef } from "react";
import { createRoot } from "react-dom/client";
import { expect, it, onTestFinished, vi } from "vitest";
import { useRestHeight } from "./useRestHeight";

// Lets React know that the updates below are wrapped in act().
(
  globalThis as { IS_REACT_ACT_ENVIRONMENT?: boolean }
).IS_REACT_ACT_ENVIRONMENT = true;

function Layout() {
  const ref = useRef<HTMLDivElement>(null);
  useRestHeight(ref);
  return (
    <div ref={ref} className="layout">
      <header />
      <svg className="zebra-board" />
      <footer />
    </div>
  );
}

it("holds what the parts beside the board take, as they change", () => {
  const heights = { header: 40, board: 300.5, footer: 210.2 };
  const observed: Element[] = [];
  let change = () => {};
  const disconnect = vi.fn();
  vi.stubGlobal(
    "ResizeObserver",
    class {
      constructor(callback: () => void) {
        change = callback;
      }
      observe = (element: Element) => observed.push(element);
      disconnect = disconnect;
    },
  );
  const rect = vi
    .spyOn(Element.prototype, "getBoundingClientRect")
    .mockImplementation(function (this: Element) {
      const { header, board, footer } = heights;
      const isBoard = this.classList.contains("zebra-board");
      return new DOMRect(0, 0, 0, isBoard ? board : header + board + footer);
    });
  onTestFinished(() => {
    rect.mockRestore();
    vi.unstubAllGlobals();
  });

  const container = document.createElement("div");
  const root = createRoot(container);
  act(() => root.render(<Layout />));
  const layout = container.querySelector<HTMLElement>(".layout")!;
  const rest = () => layout.style.getPropertyValue("--zebra-rest-height");
  expect(rest()).toBe("251px");
  // The size of the board is not heard of, since it follows from this.
  expect(observed.map((element) => element.localName)).toEqual([
    "header",
    "footer",
  ]);
  heights.board = 200;
  change();
  expect(rest()).toBe("251px");
  heights.footer = 260;
  change();
  expect(rest()).toBe("300px");
  act(() => root.unmount());
  expect(disconnect).toHaveBeenCalledTimes(1);
});
