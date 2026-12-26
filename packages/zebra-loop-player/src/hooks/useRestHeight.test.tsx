// @vitest-environment happy-dom
import { act, useRef } from "react";
import { createRoot } from "react-dom/client";
import { expect, it, onTestFinished, vi } from "vitest";
import { useRestHeight } from "./useRestHeight";

// Lets React know that the updates below are wrapped in act().
(
  globalThis as { IS_REACT_ACT_ENVIRONMENT?: boolean }
).IS_REACT_ACT_ENVIRONMENT = true;

function Layout({ notice = false }) {
  const ref = useRef<HTMLDivElement>(null);
  useRestHeight(ref);
  return (
    <div ref={ref} className="layout">
      {notice && <div data-slot="notice" />}
      <header />
      <svg className="zebra-board" />
      <section>
        <div data-slot="notes">
          <div data-slot="help">
            <div data-slot="status">
              <div data-slot="room" />
            </div>
          </div>
        </div>
      </section>
      <div data-slot="footer" />
    </div>
  );
}

it("holds what the parts beside the board take, whatever covers the notes", () => {
  const heights = {
    notice: 30,
    header: 40,
    board: 300.5,
    section: 210.2,
    notes: 90,
    help: 90,
    status: 92,
    room: 92,
    footer: 24,
  };
  let observed: Element[] = [];
  let change = () => {};
  const disconnect = vi.fn(() => (observed = []));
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
      const name = this.classList.contains("zebra-board")
        ? "board"
        : (this.getAttribute("data-slot") ?? this.localName);
      return new DOMRect(0, 0, 0, heights[name as keyof typeof heights]);
    });
  onTestFinished(() => {
    rect.mockRestore();
    vi.unstubAllGlobals();
  });

  const container = document.createElement("div");
  const root = createRoot(container);
  act(() => root.render(<Layout />));
  const layout = container.querySelector<HTMLElement>(".layout")!;
  const heard = () =>
    ["rest", "fixed"].map((name) =>
      layout.style.getPropertyValue(`--zebra-${name}-height`),
    );
  // The footer may be below the window, but it is a part of the column.
  expect(heard()).toEqual(["251px", "185px"]);
  // The size of the board is not heard of, since it follows from this.
  const parts = () =>
    observed.map((part) => part.getAttribute("data-slot") ?? part.localName);
  expect(parts()).toEqual(["header", "section", "footer"]);
  heights.board = 200;
  change();
  expect(heard()).toEqual(["251px", "185px"]);
  heights.header = 90;
  change();
  expect(heard()).toEqual(["301px", "235px"]);
  // A hint over the notes makes their place higher, and them not.
  heights.notes += 50;
  heights.section += 50;
  change();
  expect(heard()).toEqual(["301px", "235px"]);
  heights.help += 50;
  heights.status += 50;
  heights.room += 50;
  change();
  expect(heard()).toEqual(["351px", "235px"]);
  // An answer that needs more than its room moves what is under it alone.
  for (const part of ["help", "status", "notes", "section"] as const) {
    heights[part] += 15;
  }
  change();
  expect(heard()).toEqual(["351px", "235px"]);
  act(() => root.unmount());
  expect(observed).toEqual([]);
});

it("hears of a part that comes later", async () => {
  const observed: Element[] = [];
  vi.stubGlobal(
    "ResizeObserver",
    class {
      observe = (element: Element) => observed.push(element);
      disconnect = () => observed.splice(0);
    },
  );
  onTestFinished(() => {
    vi.unstubAllGlobals();
  });
  const container = document.createElement("div");
  const root = createRoot(container);
  act(() => root.render(<Layout />));
  await act(async () => root.render(<Layout notice />));
  expect(observed).toContain(container.querySelector("[data-slot=notice]"));
  act(() => root.unmount());
});
