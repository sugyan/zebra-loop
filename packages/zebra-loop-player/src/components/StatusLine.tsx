import { useSyncExternalStore, type ReactNode } from "react";
import type { Texts } from "../i18n";
import type { GameState } from "../state/types";
import type { Derived } from "../utils/derive";

/**
 * What a control has just done and the status line has to say; `null` once the
 * player goes on.
 */
export type Notice = "reset" | "check" | "noHint" | null;

interface StatusLineProps {
  state: GameState;
  derived: Derived;
  notice: Notice;
  texts: Texts;
}

/**
 * What the player says about the board: how to draw, what a control has done,
 * that the puzzle is solved; and in a line of its own which rule is broken
 * where something is red.
 *
 * It has the room for the longest that it can say from the start, so that
 * nothing under it moves when it says something else.
 */
export function StatusLine({ state, derived, notice, texts }: StatusLineProps) {
  const coarse = useCoarsePointer();
  const help = coarse ? texts.helpTouch : texts.help;
  const rules = [
    derived.crowded && texts.ruleCrowded,
    derived.early && texts.ruleEarly,
    derived.tallies.some((tally) => tally.state === "broken") &&
      texts.ruleNumber,
  ].filter((rule) => rule !== false);

  let said: ReactNode = help;
  // The line about a closed loop says itself that a rule is broken.
  let lead = [texts.ruleBroken];
  if (state.completed) {
    said = (
      <strong className="rounded-full bg-green-700 px-3 py-0.5 text-white">
        {texts.solved}
      </strong>
    );
  } else if (notice === "check") {
    const { size } = state.wrong;
    said =
      size > 0 ? <strong>{texts.checkSome(size)}</strong> : texts.checkNone;
  } else if (notice === "reset") {
    said = texts.resetDone;
  } else if (notice === "noHint") {
    said = texts.noHint;
  } else if (derived.closed && rules.length > 0) {
    said = (
      <strong className="text-red-700 dark:text-red-400">
        {texts.loopBroken}
      </strong>
    );
    lead = [];
  }

  const join = (sentences: string[]) => sentences.join(texts.sentenceGap);
  return (
    <div className="grid w-full max-w-md gap-y-0.5 text-center">
      <Room
        className="text-sm leading-snug"
        longest={[
          help,
          texts.resetDone,
          texts.checkNone,
          texts.noHint,
          <strong>{texts.checkSome(state.marks.length)}</strong>,
          <strong>{texts.loopBroken}</strong>,
        ]}
      >
        {said}
      </Room>
      <Room
        className="text-xs leading-tight text-red-700 dark:text-red-400"
        longest={[
          join([
            texts.ruleBroken,
            texts.ruleCrowded,
            texts.ruleEarly,
            texts.ruleNumber,
          ]),
        ]}
      >
        {rules.length > 0 && join([...lead, ...rules])}
      </Room>
    </div>
  );
}

/** Shows its children in the room of the largest of `longest`. */
function Room({
  className,
  longest,
  children,
}: {
  className: string;
  longest: ReactNode[];
  children: ReactNode;
}) {
  return (
    <div className={`grid *:[grid-area:1/1] ${className}`}>
      {longest.map((text, i) => (
        <p key={i} className="invisible" aria-hidden="true">
          {text}
        </p>
      ))}
      <p role="status">{children}</p>
    </div>
  );
}

const COARSE = "(pointer: coarse)";

/** Whether the main pointer is a finger. */
function useCoarsePointer(): boolean {
  return useSyncExternalStore(
    onPointerChange,
    () => window.matchMedia(COARSE).matches,
    () => false,
  );
}

function onPointerChange(onChange: () => void): () => void {
  const query = window.matchMedia(COARSE);
  query.addEventListener("change", onChange);
  return () => query.removeEventListener("change", onChange);
}
