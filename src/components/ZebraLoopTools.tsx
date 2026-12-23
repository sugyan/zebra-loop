import { useId } from "react";
import type { Texts } from "../i18n";

interface ZebraLoopToolsProps {
  autoCrosses: boolean;
  onAutoCrossesChange: (on: boolean) => void;
  /** Whether the switch goes without its note, for the sake of a hint. */
  brief: boolean;
  texts: Texts;
}

/**
 * The tools that belong to this puzzle, right under its board: the switch for
 * the automatic crosses. The controls that any puzzle has are those of
 * `CommonControls`. In the column beside the board the tools come last, so that
 * Undo is on the screen even where the window is lowest.
 */
export function ZebraLoopTools({
  autoCrosses,
  onAutoCrossesChange,
  brief,
  texts,
}: ZebraLoopToolsProps) {
  const noteId = useId();
  return (
    <div className="flex w-full max-w-md flex-wrap items-center gap-x-3 zebra-beside:order-last">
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
      {/* It keeps its room while it does not show, so that nothing under it
          moves when the switch is pressed. Where little is left beside the
          switch, it goes under it. */}
      <p
        id={noteId}
        className={`min-w-0 flex-1 basis-32 text-xs leading-tight text-gray-600 dark:text-slate-400 ${autoCrosses && !brief ? "" : "invisible"}`}
      >
        {texts.autoCrossesNote}
      </p>
    </div>
  );
}
