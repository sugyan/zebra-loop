import { useId } from "react";
import type { Texts } from "../messages/types";

interface ZebraLoopToolsProps {
  autoCrosses: boolean;
  onAutoCrossesChange: (on: boolean) => void;
  /** Whether an automatic cross is on the board, which its note explains. */
  noted: boolean;
  texts: Texts;
}

/**
 * The tools that belong to this puzzle: the switch for the automatic crosses.
 * The controls that any puzzle has are those of `CommonControls`. The tools come
 * last, under the notes, since they are rarely used: an open hint may move them.
 */
export function ZebraLoopTools({
  autoCrosses,
  onAutoCrossesChange,
  noted,
  texts,
}: ZebraLoopToolsProps) {
  const noteId = useId();
  return (
    <div className="flex w-full max-w-md flex-wrap items-center gap-x-3">
      <label className="flex min-h-10 cursor-pointer touch-manipulation items-center gap-2 text-sm select-none">
        <input
          type="checkbox"
          role="switch"
          className="peer sr-only"
          checked={autoCrosses}
          onChange={(event) => onAutoCrossesChange(event.target.checked)}
          aria-describedby={noteId}
        />
        {/* Forced colours paint every background in one colour, but for the
            colours of the system. */}
        <span
          className="flex h-6 w-10 shrink-0 items-center rounded-full bg-gray-300 p-0.5 dark:bg-slate-600 forced-colors:border forced-colors:p-px forced-colors:peer-checked:bg-[Highlight] forced-colors:*:bg-[ButtonText] forced-colors:peer-checked:*:bg-[HighlightText] peer-checked:bg-blue-600 dark:peer-checked:bg-blue-500 peer-focus-visible:outline-2 peer-focus-visible:outline-offset-2 peer-focus-visible:outline-blue-600 dark:peer-focus-visible:outline-blue-400 *:transition-transform peer-checked:*:translate-x-4 motion-reduce:*:transition-none"
          aria-hidden="true"
        >
          <span className="size-5 rounded-full bg-white shadow-sm" />
        </span>
        {texts.autoCrosses}
      </label>
      {/* It keeps its room while it does not show, so that nothing moves and the
          board keeps its size when the first cross comes. Where little is left beside the
          switch, it goes under it. */}
      <p
        id={noteId}
        className={`min-w-0 flex-1 basis-32 text-xs leading-tight text-gray-600 dark:text-slate-400 ${noted ? "" : "invisible"}`}
      >
        {texts.autoCrossesNote}
      </p>
    </div>
  );
}
