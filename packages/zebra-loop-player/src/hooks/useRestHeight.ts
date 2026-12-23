import { useLayoutEffect, type RefObject } from "react";

/**
 * Keeps two CSS variables of a layout at the heights that the style sheet needs
 * to fit the whole into the window. `--zebra-rest-height` is what everything but
 * the board takes, and limits the board. `--zebra-fixed-height` is what is left of
 * that without the notes, whose place a hint takes, and limits the hint. Neither
 * what is limited has a part in its own limit, so that its size does not come
 * back to itself.
 */
export function useRestHeight(layoutRef: RefObject<HTMLElement | null>) {
  useLayoutEffect(() => {
    const layout = layoutRef.current;
    const board = layout?.querySelector(".zebra-board");
    if (!layout || !board) return;
    const measure = () => {
      const [all, ofBoard] = [layout, board].map(
        (element) => element.getBoundingClientRect().height,
      );
      layout.style.setProperty(
        "--zebra-rest-height",
        `${Math.ceil(all - ofBoard)}px`,
      );
      // Added up, since the column can stand beside the board.
      const parts = [...layout.children].filter((part) => part !== board);
      const heights = parts.map((part) => part.getBoundingClientRect().height);
      const notes = layout.querySelector("[data-slot=notes]");
      const gap = parseFloat(getComputedStyle(layout).rowGap) || 0;
      const fixed =
        heights.reduce((sum, height) => sum + height + gap, 0) -
        (notes?.getBoundingClientRect().height ?? 0);
      layout.style.setProperty("--zebra-fixed-height", `${Math.ceil(fixed)}px`);
    };
    measure();
    // The texts wrap anew with the width, the language and the font.
    const observer = new ResizeObserver(measure);
    for (const part of layout.children) {
      if (part !== board) observer.observe(part);
    }
    return () => observer.disconnect();
  }, [layoutRef]);
}
