import { useCallback } from "react";

/**
 * The ref of a note that stands above the player, in the same parent. While
 * the note is there, the CSS variable `--zebra-note-height` of the parent holds
 * its height. The style sheet takes it off the height of the player, so that
 * the note does not push the board and the controls out of the window.
 */
export function useNoteHeight() {
  return useCallback((note: HTMLElement | null) => {
    const parent = note?.parentElement;
    if (!note || !parent) return;
    const measure = () =>
      parent.style.setProperty(
        "--zebra-note-height",
        `${Math.ceil(note.getBoundingClientRect().height)}px`,
      );
    measure();
    // The text wraps anew with the width, the language and the font.
    const observer = new ResizeObserver(measure);
    observer.observe(note);
    return () => {
      observer.disconnect();
      parent.style.removeProperty("--zebra-note-height");
    };
  }, []);
}
