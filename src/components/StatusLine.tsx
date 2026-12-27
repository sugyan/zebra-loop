import { Fragment, useSyncExternalStore, type ReactNode } from "react";
import type { SplitWords } from "../hints/words";
import type { Texts } from "../messages/types";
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
  /** How the count of the grid line that is inspected splits by colour. */
  split: SplitWords | null;
  /** What stands beside "Solved!". */
  next: ReactNode;
  texts: Texts;
}

/**
 * What the player says about the board: how to draw, how a count splits by
 * colour, what a control has done, that the puzzle is solved. Where something is
 * red it says which rule is broken, in the place of the help or under the others.
 * Under that it says how to read the tally of a count, while the board or the
 * split shows one.
 *
 * It has the room for the longest of these from the start, `data-slot="room"`, so
 * that the board above it keeps its size and nothing under it moves. Only what
 * Check or the split says over something red can need more, and then what is under
 * it moves, but not the board: `useRestHeight` leaves out what is over the room.
 * "Solved!" has that room for itself and what is beside it. It is mostly not
 * full, so what comes next may be a little nearer than the gap that there is
 * otherwise: on a small phone that height is the board's.
 */
export function StatusLine({
  state,
  derived,
  notice,
  split,
  next,
  texts,
}: StatusLineProps) {
  const coarse = useCoarsePointer();
  const help = coarse ? texts.helpTouch : texts.help;
  const { completed } = state;
  const brokenCounts = derived.tallies.filter(
    ({ state }) => state === "broken",
  );
  const over = brokenCounts.filter(({ drawn, count }) => drawn > count).length;
  const short = brokenCounts.length - over;
  const rules = [
    derived.crowded && texts.ruleCrowded(derived.crowdedCells.length),
    derived.early && texts.ruleEarly,
    over > 0 && texts.ruleNumberOver(over),
    short > 0 && texts.ruleNumberShort(short),
  ].filter((rule) => rule !== false);

  // An answer, and no help: it does not look like the text that it replaces.
  const nothingWrong = (
    <strong className="text-green-700 dark:text-green-400">
      <CheckMark />
      {texts.checkNone}
    </strong>
  );
  let said: ReactNode = rules.length > 0 ? null : help;
  // The line about a closed loop says itself that a rule is broken.
  let lead = [texts.ruleBroken];
  if (completed) {
    said = (
      <strong className="rounded-full bg-green-700 px-3 py-0.5 text-white">
        {texts.solved}
      </strong>
    );
  } else if (notice === "check") {
    const wrong = [...state.wrong];
    const lines = wrong.filter((side) => state.marks[side] === "line").length;
    said =
      wrong.length > 0 ? (
        <strong>{texts.checkSome(lines, wrong.length - lines)}</strong>
      ) : (
        nothingWrong
      );
  } else if (notice === "reset") {
    said = texts.resetDone;
  } else if (notice === "noHint") {
    said = texts.noHint;
  } else if (split !== null) {
    // It was asked for, so it stands over what is red as well. The band on the
    // board shows which grid line it is; who does not see it hears its name.
    // Each kind stays in one piece where the line breaks, and begins with the
    // mark that its places have on the board.
    said = (
      <>
        <span className="sr-only">{split.lead}</span>
        {split.kinds.map(({ kind, label, tally }) => (
          <Fragment key={kind}>
            {" "}
            <span className="mx-1.5 inline-block">
              <span className="zebra-kind" aria-hidden="true">
                {kind === "dark" ? "●" : "○"}
              </span>{" "}
              {label}
              <strong className="tabular-nums">{tally}</strong>
            </span>
          </Fragment>
        ))}
      </>
    );
  } else if (derived.closed && rules.length > 0) {
    said = (
      <strong className="text-red-700 dark:text-red-400">
        {texts.loopBroken}
      </strong>
    );
    lead = [];
  }

  const counted = derived.tallies.length > 0;
  // Without a line across it a count stands alone, and also where it is broken.
  const tallied = derived.tallies.some(
    ({ drawn, state }) => drawn > 0 && state !== "met",
  );
  const join = (sentences: string[]) => sentences.join(texts.sentenceGap);
  // The longest that these can be: with a number, of several.
  const several = Math.max(2, derived.tallies.length);
  const numberRules = [
    texts.ruleNumberOver(several),
    texts.ruleNumberShort(several),
  ];
  const allRules = [
    texts.ruleBroken,
    texts.ruleCrowded(several),
    texts.ruleEarly,
    ...numberRules,
  ];
  const everySide = state.marks.length;
  // What can stand there: a text, and what is red under it.
  const longest: [said: ReactNode, red?: string][] = [
    [help],
    [texts.resetDone],
    [nothingWrong],
    [texts.noHint],
    [<strong>{texts.checkSome(everySide, everySide)}</strong>],
    [<strong>{texts.loopBroken}</strong>, join(numberRules)],
    [null, join(allRules)],
  ];
  return (
    <div className="-mb-0.5 grid w-full max-w-md text-center text-sm leading-snug *:[grid-area:1/1] zebra-beside:text-left">
      <div data-slot="room" className="grid self-start *:[grid-area:1/1]">
        {longest.map(([said, red], i) => (
          <div key={i} className="invisible" aria-hidden="true">
            <p>{said}</p>
            <p className={small}>{red}</p>
            {counted && <p className={small}>{texts.tallyNote}</p>}
          </div>
        ))}
      </div>
      <div
        className={
          completed
            ? "flex items-center justify-center zebra-beside:justify-start"
            : undefined
        }
      >
        <p role="status" className={completed && next ? "mr-4" : undefined}>
          {said}
        </p>
        {completed && next}
        <p role="status" className={`${small} text-red-700 dark:text-red-400`}>
          {rules.length > 0 && join([...lead, ...rules])}
        </p>
        {(tallied || split !== null) && !completed && (
          <p
            data-slot="tally-note"
            className={`${small} text-gray-600 dark:text-slate-400`}
          >
            {texts.tallyNote}
          </p>
        )}
      </div>
    </div>
  );
}

/** It stands in the line of the text after it. */
function CheckMark() {
  return (
    <svg
      viewBox="0 0 24 24"
      fill="none"
      stroke="currentColor"
      strokeWidth={3.5}
      strokeLinecap="round"
      strokeLinejoin="round"
      className="mr-1 inline-block size-4 align-[-0.15em]"
      aria-hidden="true"
    >
      <path d="m4 13 5 5L20 6" />
    </svg>
  );
}

/** A line under the first one. An empty one takes no room. */
const small = "text-xs leading-tight not-empty:pt-0.5";

const COARSE = "(pointer: coarse)";

/** Whether the main pointer is a finger. */
export function useCoarsePointer(): boolean {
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
