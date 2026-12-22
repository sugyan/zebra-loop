import { useLayoutEffect, type RefObject } from "react";

/**
 * Keeps the CSS variable `--zebra-rest-height` of a layout at the height that
 * everything in it but its board takes. The style sheet limits the board with
 * it, so that the whole fits into the window. The board has no part in it, so
 * that its size does not come back to itself.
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
