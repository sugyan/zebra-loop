import { useLayoutEffect, type RefObject } from "react";

/**
 * Keeps two CSS variables of a layout at the heights that the style sheet needs
 * to fit the whole into the window. `--zebra-rest-height` is what stands above
 * and under the board in a single column, and limits the board: without the
 * footer, which may be below the window, and with the notes as high as they are
 * while no hint covers them, but no higher than the room that they keep. So
 * neither a hint nor an answer that is longer than that has a part in the size
 * of the board.
 * `--zebra-fixed-height` is what a hint in the column beside the board leaves
 * to the rest of that column, and limits the hint.
 */
export function useRestHeight(layoutRef: RefObject<HTMLElement | null>) {
  useLayoutEffect(() => {
    const layout = layoutRef.current;
    const board = layout?.querySelector(".zebra-board");
    if (!layout || !board) return;
    const heightOf = (part: Element | null | undefined) =>
      part?.getBoundingClientRect().height ?? 0;
    const measure = () => {
      const gap = parseFloat(getComputedStyle(layout).rowGap) || 0;
      let [rest, footer] = [0, 0];
      for (const part of layout.children) {
        if (part === board) continue;
        const height = heightOf(part) + gap;
        if (part.matches("[data-slot=footer]")) footer += height;
        else rest += height;
      }
      // The notes come first in their slot, and a hint over them.
      const notes = layout.querySelector("[data-slot=notes]");
      const fixed = rest - heightOf(notes);
      const room = notes?.querySelector("[data-slot=room]");
      const over = room ? heightOf(room.parentElement) - heightOf(room) : 0;
      const set = (name: string, height: number) =>
        layout.style.setProperty(name, `${Math.ceil(height)}px`);
      set(
        "--zebra-rest-height",
        fixed + heightOf(notes?.firstElementChild) - over,
      );
      set("--zebra-fixed-height", fixed + footer);
    };
    measure();
    // The texts wrap anew with the width, the language and the font, and the
    // host can bring a notice or take it away.
    const sizes = new ResizeObserver(measure);
    const observe = () => {
      sizes.disconnect();
      for (const part of layout.children) {
        if (part !== board) sizes.observe(part);
      }
    };
    observe();
    const parts = new MutationObserver(() => {
      observe();
      measure();
    });
    parts.observe(layout, { childList: true });
    return () => {
      sizes.disconnect();
      parts.disconnect();
    };
  }, [layoutRef]);
}
