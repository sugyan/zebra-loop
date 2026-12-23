// @vitest-environment happy-dom
import { act } from "react";
import { createRoot } from "react-dom/client";
import { expect, it, onTestFinished, vi } from "vitest";
import { useNoteHeight } from "./useNoteHeight";

// Lets React know that the updates below are wrapped in act().
(
  globalThis as { IS_REACT_ACT_ENVIRONMENT?: boolean }
).IS_REACT_ACT_ENVIRONMENT = true;

function Page({ note }: { note: boolean }) {
  const ref = useNoteHeight();
  return <div className="page">{note && <p ref={ref} />}</div>;
}

it("holds the height of a note for as long as it is there", () => {
  let height = 20.4;
  let change = () => {};
  const disconnect = vi.fn();
  vi.stubGlobal(
    "ResizeObserver",
    class {
      constructor(callback: () => void) {
        change = callback;
      }
      observe() {}
      disconnect = disconnect;
    },
  );
  const rect = vi
    .spyOn(Element.prototype, "getBoundingClientRect")
    .mockImplementation(() => new DOMRect(0, 0, 0, height));
  onTestFinished(() => {
    rect.mockRestore();
    vi.unstubAllGlobals();
  });

  const container = document.createElement("div");
  const root = createRoot(container);
  const render = (note: boolean) =>
    act(() => root.render(<Page note={note} />));
  render(false);
  const page = container.querySelector<HTMLElement>(".page")!;
  const noted = () => page.style.getPropertyValue("--zebra-note-height");
  expect(noted()).toBe("");
  render(true);
  expect(noted()).toBe("21px");
  height = 36;
  change();
  expect(noted()).toBe("36px");
  render(false);
  expect(noted()).toBe("");
  expect(disconnect).toHaveBeenCalledTimes(1);
  act(() => root.unmount());
});
