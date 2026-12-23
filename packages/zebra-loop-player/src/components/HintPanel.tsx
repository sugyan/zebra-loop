import { useLayoutEffect, useRef, type KeyboardEvent } from "react";
import type { Hint } from "../engine/hint";
import type { Texts } from "../i18n";
import { ignoreHeldKey, isFurtherClick } from "../utils/press";

interface HintPanelProps {
  hint: Hint;
  /** Whether the hint is told whole, and not only its place. */
  whole: boolean;
  /** What the hint is called, and what it says at this stage. */
  name: string;
  text: string;
  onShowWhole: () => void;
  /** Sets the marks of the hint. */
  onApply: () => void;
  /** Takes the marks off that the hint has found wrong. */
  onErase: () => void;
  onClose: () => void;
  /** Called when the panel goes away with the focus in it. */
  onFocusLost: () => void;
  texts: Texts;
}

const button =
  "h-10 shrink-0 cursor-pointer touch-manipulation rounded-md border px-3 text-sm font-semibold whitespace-nowrap select-none";
const primary = `${button} border-amber-700 bg-amber-700 text-white hover:bg-amber-800 dark:border-amber-500 dark:bg-amber-500 dark:text-slate-900 dark:hover:bg-amber-400`;

/**
 * A hint in words, where the lines for a beginner stand otherwise. A step is
 * told in two stages, so that a player who only wants to know where to look can
 * close it before it gives anything away.
 *
 * The buttons are beside the name, above the text: they stay where they are
 * when the text gets longer, and are there when it has to scroll.
 *
 * Escape closes it and gives the focus back to what had it before the panel. An
 * Escape outside the panel is for the player.
 */
export function HintPanel({
  hint,
  whole,
  name,
  text,
  onShowWhole,
  onApply,
  onErase,
  onClose,
  onFocusLost,
  texts,
}: HintPanelProps) {
  const panelRef = useRef<HTMLElement>(null);
  const focusLostRef = useRef(onFocusLost);
  useLayoutEffect(() => {
    focusLostRef.current = onFocusLost;
  });
  useLayoutEffect(() => {
    const panel = panelRef.current;
    // It runs just before the panel leaves the document.
    return () => {
      const root = panel?.getRootNode() as Partial<DocumentOrShadowRoot>;
      if (root?.activeElement && panel?.contains(root.activeElement)) {
        focusLostRef.current();
      }
    };
  }, []);

  // What had the focus before it came into the panel.
  const cameFromRef = useRef<EventTarget | null>(null);
  const onKeyDown = (event: KeyboardEvent) => {
    ignoreHeldKey(event);
    if (event.key !== "Escape") return;
    event.preventDefault();
    // Where that is gone or disabled, the focus stays here until the panel goes.
    const cameFrom = cameFromRef.current;
    if (cameFrom instanceof HTMLElement || cameFrom instanceof SVGElement) {
      cameFrom.focus({ preventScroll: true });
    }
    onClose();
  };

  const [label, act] = !whole
    ? [texts.showWhy, onShowWhole]
    : hint.kind === "mistakes"
      ? [texts.takeOff, onErase]
      : hint.kind === "solved"
        ? []
        : [texts.apply, onApply];
  return (
    <section
      ref={panelRef}
      data-slot="hint"
      data-stage={whole ? "whole" : "place"}
      aria-label={texts.hint}
      onKeyDown={onKeyDown}
      onFocus={({ currentTarget, relatedTarget }) => {
        if (!currentTarget.contains(relatedTarget)) {
          cameFromRef.current = relatedTarget;
        }
      }}
      className="zebra-hint flex w-full max-w-md flex-col self-start rounded-md border border-amber-500 bg-amber-50 text-gray-900 dark:border-amber-600 dark:bg-slate-800 dark:text-slate-100"
    >
      <div className="flex items-center gap-1 py-0.5 pr-0.5 pl-3">
        <h2 className="min-w-0 flex-1 text-sm leading-tight font-bold text-amber-900 dark:text-amber-200">
          {name}
        </h2>
        {act && (
          <button
            type="button"
            className={primary}
            // The second click of a double click on "Show why", or that key
            // held down, would set the marks before anybody has read what they
            // are for.
            onClick={(event) => {
              if (!isFurtherClick(event)) act();
            }}
          >
            {label}
          </button>
        )}
        <button
          type="button"
          className="size-10 shrink-0 cursor-pointer touch-manipulation rounded-md text-2xl leading-none text-gray-600 hover:bg-amber-100 dark:text-slate-300 dark:hover:bg-slate-700"
          onClick={onClose}
          aria-label={texts.close}
        >
          &times;
        </button>
      </div>
      <p className="min-h-0 overflow-y-auto overscroll-contain px-3 pb-2 text-sm leading-snug">
        {text}
      </p>
    </section>
  );
}
