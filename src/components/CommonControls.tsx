import { useId, type ReactNode } from "react";
import type { Texts } from "../messages/types";
import { ignoreHeldKey, isDoubleClick } from "../utils/press";

interface CommonControlsProps {
  canUndo: boolean;
  onUndo: () => void;
  canRedo: boolean;
  onRedo: () => void;
  canReset: boolean;
  onReset: () => void;
  onCheck: () => void;
  onHint: () => void;
  /** Whether to show Check. */
  allowCheck: boolean;
  /** Whether to show Hint. */
  allowHint: boolean;
  /** Whether Check and Hint have nothing left to say. */
  completed: boolean;
  /** Presses of Check in this play. */
  checksUsed: number;
  /** Presses of Hint in this play, whether or not a hint came back. */
  hintsUsed: number;
  /** Whether a hint was asked for and is not there yet. */
  hintPending: boolean;
  texts: Texts;
}

function Icon({ children }: { children: ReactNode }) {
  return (
    <svg
      viewBox="0 0 24 24"
      fill="none"
      stroke="currentColor"
      strokeWidth={2}
      strokeLinecap="round"
      strokeLinejoin="round"
      className="size-5"
      aria-hidden="true"
    >
      {children}
    </svg>
  );
}

function UndoIcon() {
  return (
    <Icon>
      <path d="M9 14 4 9l5-5" />
      <path d="M4 9h10.5a5.5 5.5 0 0 1 0 11H11" />
    </Icon>
  );
}

function RedoIcon() {
  return (
    <Icon>
      <path d="m15 14 5-5-5-5" />
      <path d="M20 9H9.5a5.5 5.5 0 0 0 0 11H13" />
    </Icon>
  );
}

function ResetIcon() {
  return (
    <Icon>
      <path d="M3 12a9 9 0 1 0 9-9 9.75 9.75 0 0 0-6.74 2.74L3 8" />
      <path d="M3 3v5h5" />
    </Icon>
  );
}

function CheckIcon() {
  return (
    <Icon>
      <circle cx="12" cy="12" r="9" />
      <path d="m8.5 12 2.5 2.5 4.5-5" />
    </Icon>
  );
}

function HintIcon() {
  return (
    <Icon>
      <path d="M15 14c.2-1 .7-1.7 1.5-2.5 1-.9 1.5-2.2 1.5-3.5A6 6 0 0 0 6 8c0 1 .2 2.2 1.5 3.5.7.7 1.3 1.5 1.5 2.5" />
      <path d="M9 18h6" />
      <path d="M10 22h4" />
    </Icon>
  );
}

function NextIcon() {
  return (
    <Icon>
      <path d="M5 12h14" />
      <path d="m13 6 6 6-6 6" />
    </Icon>
  );
}

const buttonBase =
  "flex h-14 min-w-15 flex-col items-center justify-center gap-0.5 rounded-md border px-1.5 text-xs whitespace-nowrap cursor-pointer touch-manipulation select-none disabled:cursor-not-allowed disabled:opacity-50";
const plainButton = `${buttonBase} border-gray-400 bg-white text-gray-700 enabled:hover:bg-gray-200 dark:border-slate-600 dark:bg-slate-800 dark:text-slate-200 dark:enabled:hover:bg-slate-700`;
const assistButton = `${buttonBase} border-amber-500 bg-amber-50 font-semibold text-amber-900 enabled:hover:bg-amber-100 dark:border-amber-600 dark:bg-amber-900/30 dark:text-amber-100 dark:enabled:hover:bg-amber-900/50`;

/**
 * The way on from a solved puzzle, as large as the buttons of the bar. While the
 * next puzzle is in the making it says so and takes no press.
 */
export function NextPuzzleButton({
  onClick,
  pending,
  texts,
}: {
  onClick: () => void;
  pending: boolean;
  texts: Texts;
}) {
  return (
    <button
      type="button"
      className={`${buttonBase} min-w-24 border-blue-700 bg-blue-700 font-semibold text-white hover:bg-blue-800 dark:border-blue-500 dark:bg-blue-600 dark:hover:bg-blue-700 aria-disabled:cursor-progress aria-disabled:opacity-60`}
      onClick={(event) => {
        if (!pending && !isDoubleClick(event)) onClick();
      }}
      onKeyDown={ignoreHeldKey}
      // It is not disabled, which would take the focus from it.
      aria-busy={pending}
      aria-disabled={pending || undefined}
    >
      <span className={pending ? "zebra-busy" : undefined}>
        <NextIcon />
      </span>
      {pending ? texts.generating : texts.nextPuzzle}
    </button>
  );
}

/**
 * Check or Hint, with how many times it was used in this play.
 *
 * The count sits beside the button rather than in it, so that the name of the
 * button stays the same however often it is pressed; screen readers hear the
 * count as its description. It keeps to the width of the button, which can stand
 * at the edge of the page.
 *
 * A double click and a key that is held down are one press. A third click in a
 * row is the next one.
 */
function AssistButton({
  label,
  icon,
  used,
  usedText,
  onClick,
  disabled,
  busy = false,
}: {
  label: string;
  icon: ReactNode;
  used: number;
  usedText: string;
  onClick: () => void;
  disabled: boolean;
  /** Whether it is still at work, and takes no press. */
  busy?: boolean;
}) {
  const usedId = useId();
  return (
    <div className="relative">
      <button
        type="button"
        className={assistButton}
        onClick={(event) => {
          if (!busy && !isDoubleClick(event)) onClick();
        }}
        onKeyDown={ignoreHeldKey}
        disabled={disabled}
        // It is not disabled, which would take the focus from it.
        aria-busy={busy}
        aria-disabled={busy || undefined}
        aria-describedby={used > 0 ? usedId : undefined}
      >
        <span className={busy ? "zebra-busy" : undefined}>{icon}</span>
        {label}
      </button>
      {used > 0 && (
        <>
          <span
            className="pointer-events-none absolute -top-2 right-0 flex h-5 min-w-5 items-center justify-center rounded-full bg-amber-700 px-1 text-[11px] font-bold text-white tabular-nums dark:bg-amber-500 dark:text-slate-900"
            aria-hidden="true"
          >
            {used}
          </span>
          <span id={usedId} className="sr-only">
            {usedText}
          </span>
        </>
      )}
    </div>
  );
}

/**
 * The controls every puzzle has, whatever its rules, in one bar right under the
 * board, or at the top of the column beside it: Undo, Redo and Reset on the left,
 * which only change the board, and Check and Hint on the right, which tell the
 * player something about the solution. A host may count those against a play
 * (`onAction` reports each check, `onHintRequest` each hint), so they look
 * different from the rest and show how many times they were used. A host can
 * leave out Hint, or both (`assist` on `<Player>`).
 *
 * Nothing here knows the rules of the puzzle. The tools that belong to it are
 * those of `ZebraLoopTools`.
 */
export function CommonControls({
  canUndo,
  onUndo,
  canRedo,
  onRedo,
  canReset,
  onReset,
  onCheck,
  onHint,
  allowCheck,
  allowHint,
  completed,
  checksUsed,
  hintsUsed,
  hintPending,
  texts,
}: CommonControlsProps) {
  return (
    <div className="flex w-full max-w-md flex-wrap items-center justify-between gap-x-3 gap-y-2">
      <div className="flex flex-wrap gap-1.5">
        <button
          type="button"
          className={plainButton}
          onClick={onUndo}
          disabled={!canUndo}
        >
          <UndoIcon />
          {texts.undo}
        </button>
        <button
          type="button"
          className={plainButton}
          onClick={onRedo}
          disabled={!canRedo}
        >
          <RedoIcon />
          {texts.redo}
        </button>
        <button
          type="button"
          className={plainButton}
          onClick={onReset}
          disabled={!canReset}
        >
          <ResetIcon />
          {texts.reset}
        </button>
      </div>
      {(allowCheck || allowHint) && (
        <div className="flex flex-wrap gap-1.5">
          {allowCheck && (
            <AssistButton
              label={texts.check}
              icon={<CheckIcon />}
              used={checksUsed}
              usedText={texts.used(checksUsed)}
              onClick={onCheck}
              disabled={completed}
            />
          )}
          {allowHint && (
            <AssistButton
              label={texts.hint}
              icon={<HintIcon />}
              used={hintsUsed}
              usedText={texts.used(hintsUsed)}
              onClick={onHint}
              disabled={completed}
              busy={hintPending}
            />
          )}
        </div>
      )}
    </div>
  );
}
