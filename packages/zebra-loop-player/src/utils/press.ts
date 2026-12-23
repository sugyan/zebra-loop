import type { KeyboardEvent, MouseEvent } from "react";

/*
 * What tells the presses of a button apart. A button that does the next thing
 * when it is pressed again must not take one press for two.
 */

/** Whether it is the second click of a double click, or a later one of a row. */
export function isFurtherClick({ detail }: MouseEvent): boolean {
  return detail > 1;
}

/**
 * Keeps a key that is held down from pressing a button again and again, as Enter
 * does in a browser. Space presses it once, when it is let go.
 */
export function ignoreHeldKey(event: KeyboardEvent): void {
  if (event.repeat && event.key === "Enter") event.preventDefault();
}
