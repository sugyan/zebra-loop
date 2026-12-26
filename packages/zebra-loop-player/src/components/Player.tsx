import {
  useCallback,
  useEffect,
  useId,
  useLayoutEffect,
  useMemo,
  useReducer,
  useRef,
  useState,
  type CSSProperties,
  type KeyboardEvent,
  type ReactNode,
} from "react";
import type { Technique } from "../engine/hint";
import type { ZebraLoopEngine } from "../engine/types";
import type { Line } from "../grid";
import { useBoardInput } from "../hooks/useBoardInput";
import { useBoardKeys } from "../hooks/useBoardKeys";
import { useHint } from "../hooks/useHint";
import { useRestHeight } from "../hooks/useRestHeight";
import { hintPicture, stepPlace } from "../hints/picture";
import { hintWords, splitWords } from "../hints/words";
import { wordsOf, type Lang } from "../messages";
import type { Messages } from "../messages/types";
import { createInitialState, gameReducer } from "../state/reducer";
import type { GameAction } from "../state/types";
import type { Assist, Board, Difficulty, Puzzle, Solution } from "../types";
import { crossingsByKind, splitByColour } from "../utils/colour-split";
import { derive, isComplete } from "../utils/derive";
import { layOut } from "../utils/geometry";
import { callHost } from "../utils/host";
import { boardOf } from "../utils/marks";
import { countsText, spokenText, type KeyOutcome } from "../utils/speech";
import { strokeMarks } from "../utils/stroke";
import { BoardDrawing } from "./BoardView";
import { CommonControls, NextPuzzleButton } from "./CommonControls";
import { ConfirmDialog } from "./ConfirmDialog";
import { HintPanel } from "./HintPanel";
import { StatusLine, type Notice } from "./StatusLine";
import { ZebraLoopTools } from "./ZebraLoopTools";

export interface PlayerProps {
  /**
   * The puzzle to play, with its `solution`. Passing a different puzzle or
   * solution starts that puzzle from scratch: the marks, the undo history and
   * the completion are reset. An equal one passed again keeps the progress.
   */
  puzzle: Puzzle;
  solution: Solution;
  /**
   * The marks that the game starts with, for a host that kept them from
   * `onBoardChange`. They are read once per puzzle, like the puzzle itself, and
   * those that do not fit it are left out. There is nothing to undo at first.
   * A board that is complete is shown as completed, without a call of
   * `onComplete`: nothing was completed now.
   */
  initialBoard?: Board;
  engine: ZebraLoopEngine;
  /** The difficulty of the puzzle, which the header then shows. */
  difficulty?: Difficulty;
  /**
   * The help the player may ask for, which uses the solution: `"hint"`, the
   * default, shows Check and Hint, `"check"` only Check, and `"none"` neither.
   * A host that ranks plays can leave them out where help would not be fair.
   * With `"hint"` a tap on a number, or C and an arrow key, also shows how its
   * crossings split by the colours of the cells, which uses the puzzle alone.
   */
  assist?: Assist;
  /**
   * Whether the switch for the automatic crosses is on, for a host that keeps
   * it, with `onAutoCrossesChange`. By default the player keeps it itself: it
   * is on at first, and stays as it is from puzzle to puzzle for as long as
   * the player is mounted.
   */
  autoCrosses?: boolean;
  /** Called when the player turns that switch. */
  onAutoCrossesChange?: (on: boolean) => void;
  /** The language of the texts. By default that of the browser. */
  lang?: Lang;
  /**
   * The texts, hints included, for a host that has its own: in a language that
   * the player does not speak, or in other words. By default those of `lang`.
   */
  messages?: Messages;
  /**
   * Whether the header has the name of the puzzle as its heading, an `<h1>`,
   * which it has by default. For a host whose page has a heading of its own.
   */
  showTitle?: boolean;
  /**
   * Shows a "New puzzle" link that calls it. While the board has marks and is
   * not completed, the player is asked first.
   */
  onNewPuzzle?: () => void;
  /**
   * Shows a "Next puzzle" button that calls it, beside "Solved!". The host then
   * passes another puzzle.
   */
  onNextPuzzle?: () => void;
  /**
   * Whether that puzzle is still in the making: the button says so and takes no
   * press.
   */
  nextPuzzlePending?: boolean;
  /**
   * A line of the host about the puzzle, above the header. The board makes room
   * for it, and where the player has a column beside the board, it is in there.
   */
  notice?: ReactNode;
  /**
   * A line of the host under everything else, such as where the puzzle comes
   * from. Under the board it has no part in the height that the player fits into
   * the window.
   */
  footer?: ReactNode;
  /**
   * Shows a "?" button that calls it, and makes the name of the technique in a
   * hint a button that does. While a hint of a technique is open, both give that
   * technique, for `<HowToPlayModal technique>`.
   */
  onShowHowToPlay?: (technique?: Technique) => void;
  /**
   * Called when the lines are the loop of the solution. Called again if the
   * player undoes a step and completes the loop again.
   */
  onComplete?: () => void;
  /**
   * Called with every action that reaches the reducer, just before the reducer
   * applies it. Actions that leave the game as it was are reported too.
   * Feeding the reported actions, in order, through `gameReducer` from
   * `createInitialState(puzzle, solution, initialBoard)`, both exported by this
   * package, rebuilds the game after each of them, so a host can record a play and
   * replay it. The host adds its own timestamps.
   *
   * An error the callback throws is reported with `reportError` (logged where
   * there is none), and the game carries on. The same goes for the other
   * callbacks that tell of the play: `onBoardChange`, `onComplete`,
   * `onHintRequest` and `onAutoCrossesChange`.
   */
  onAction?: (action: GameAction) => void;
  /**
   * Called with the marks on the board after every action that changes them,
   * and before `onComplete`. A host that keeps them can hand them in as
   * `initialBoard` later. A stroke counts once it has ended, and an Undo in the
   * middle of one together with it.
   */
  onBoardChange?: (board: Board) => void;
  /**
   * Called each time the player asks for a hint, before the engine answers,
   * whether or not a hint comes back.
   */
  onHintRequest?: () => void;
}

/**
 * The play surface for one puzzle.
 *
 * The session below reads `puzzle` and `solution` once, when it mounts, so it
 * is remounted whenever they change to another puzzle. The key is built from
 * their content rather than their identity, so that a host that builds an
 * equal puzzle on every render keeps the player's progress. The switch for the
 * automatic crosses is a preference and not part of a session.
 */
export function Player(props: PlayerProps) {
  const [ownAutoCrosses, setOwnAutoCrosses] = useState(true);
  return (
    <PuzzleSession
      key={puzzleKey(props.puzzle, props.solution)}
      {...props}
      autoCrosses={props.autoCrosses ?? ownAutoCrosses}
      onAutoCrossesChange={(on) => {
        setOwnAutoCrosses(on);
        callHost(props.onAutoCrossesChange, on);
      }}
    />
  );
}

/** Identifies a puzzle by its givens, counts and solution. */
function puzzleKey(puzzle: Puzzle, solution: Solution): string {
  const { n, black, walls, vertical, horizontal } = puzzle;
  return JSON.stringify([
    n,
    black,
    walls,
    vertical,
    horizontal,
    solution.lines,
  ]);
}

interface PuzzleSessionProps extends PlayerProps {
  autoCrosses: boolean;
  onAutoCrossesChange: (on: boolean) => void;
}

function PuzzleSession({
  puzzle,
  solution,
  initialBoard,
  engine,
  difficulty,
  assist = "hint",
  lang: hostLang,
  messages,
  showTitle = true,
  onNewPuzzle,
  onNextPuzzle,
  nextPuzzlePending = false,
  notice: hostNotice,
  footer,
  onShowHowToPlay,
  onComplete,
  onAction,
  onBoardChange,
  onHintRequest,
  autoCrosses,
  onAutoCrossesChange,
}: PuzzleSessionProps) {
  const { texts, lang } = wordsOf(hostLang, messages);
  const [state, reducerDispatch] = useReducer(gameReducer, null, () =>
    createInitialState(puzzle, solution, initialBoard),
  );
  const rootRef = useRef<HTMLDivElement>(null);
  const layoutRef = useRef<HTMLDivElement>(null);
  useRestHeight(layoutRef);

  // The latest callbacks are read through a ref: a host that passes new
  // functions on every render sets off nothing by that.
  const host = { onAction, onBoardChange, onComplete, onHintRequest };
  const hostRef = useRef(host);
  useEffect(() => {
    hostRef.current = host;
  });

  // How many times this play used Check and Hint, shown on their buttons.
  // Reset and Undo leave them as they are, since the player was told
  // something all the same.
  const [checksUsed, setChecksUsed] = useState(0);
  const [hintsUsed, setHintsUsed] = useState(0);
  const [notice, setNotice] = useState<Notice>(null);
  // The grid line whose count is split by colour. It is help like a hint, and no
  // part of the game: the host does not hear of it.
  const [inspected, setInspected] = useState<Line | null>(null);
  const canSplit = assist === "hint" && !state.completed;
  if (inspected && !canSplit) setInspected(null);
  // The question that is open before something is thrown away.
  const [asking, setAsking] = useState<"reset" | "leave" | null>(null);
  // What the last key did, for the live region; `null` once the player goes on
  // in another way. The number tells one key from the next.
  const [heard, setHeard] = useState<{
    number: number;
    outcome: KeyOutcome;
  } | null>(null);
  const keysHeardRef = useRef(0);
  const say = (outcome: KeyOutcome) =>
    setHeard({ number: ++keysHeardRef.current, outcome });

  // Every action goes through here, so the host hears of each one.
  const dispatch = useCallback((action: GameAction) => {
    if (action.type === "CHECK") setChecksUsed((count) => count + 1);
    setHeard(null);
    if (action.type === "RESET") setInspected(null);
    setNotice(
      action.type === "CHECK"
        ? "check"
        : action.type === "RESET"
          ? "reset"
          : null,
    );
    // Queued before the host hears of it. The reducer applies it at the next
    // render all the same, and an action that the host's callback sets off is
    // then applied after this one, in the order the host heard of them.
    reducerDispatch(action);
    callHost(hostRef.current.onAction, action);
  }, []);

  // Marks that changed are another list, and only then. The one that the host
  // knows is remembered, since the effect can run again without a change.
  const toldMarksRef = useRef(state.marks);
  useEffect(() => {
    if (toldMarksRef.current === state.marks) return;
    toldMarksRef.current = state.marks;
    callHost(hostRef.current.onBoardChange, boardOf(state.marks));
  }, [state.marks]);

  // Tell the host about each completion once, when `completed` turns true.
  // The effect also runs again while the board stays completed (React
  // re-creates effects when an `<Activity>` is shown again), so remember
  // whether this completion was reported. One that the game started with is none
  // of this play.
  const reportedRef = useRef(state.completed);
  useEffect(() => {
    if (!state.completed) {
      reportedRef.current = false;
    } else if (!reportedRef.current) {
      reportedRef.current = true;
      callHost(hostRef.current.onComplete);
    }
  }, [state.completed]);

  // Splits the count of a grid line, or ends that if it is the one that is split.
  // While an answer covers its tallies, asking for it again brings them back.
  const splitLine = (line: Line) => {
    if (!crossingsByKind(puzzle, line)) return "refused";
    const again =
      inspected?.vertical === line.vertical && inspected.index === line.index;
    if (again && notice === null) {
      setInspected(null);
      return "ended";
    }
    setInspected(line);
    // Its sentence stands where a control has answered, or where a hint is. The
    // pictures of both would be in each other's way.
    setNotice(null);
    closeHint();
    return "split";
  };

  const input = useBoardInput({
    puzzle,
    disabled: state.completed,
    onStroke: (cells) => dispatch({ type: "STROKE", cells }),
    onToggleCross: (side, overLine) =>
      dispatch(
        overLine
          ? { type: "TOGGLE_CROSS", side, overLine }
          : { type: "TOGGLE_CROSS", side },
      ),
    onTapCount: (line) => {
      if (canSplit) splitLine(line);
      setHeard(null);
    },
    onEnd: (cell) => {
      keys.moveTo(cell);
      setHeard(null);
    },
    completes: (cells) =>
      isComplete(strokeMarks(puzzle, state.marks, cells), solution),
  });

  // What is on the board: the marks, with the stroke that is being drawn.
  const marks = useMemo(
    () => strokeMarks(puzzle, state.marks, input.cells),
    [puzzle, state.marks, input.cells],
  );
  const derived = useMemo(
    () => derive(puzzle, marks, { autoCrosses }),
    [puzzle, marks, autoCrosses],
  );
  const drawing = marks !== state.marks;
  const split =
    inspected && splitByColour(puzzle, marks, derived.autoCrosses, inspected);

  const help = useHint({
    engine,
    puzzle,
    solution,
    marks,
    autoCrosses,
    crossedOut: derived.autoCrosses,
  });
  const closeHint = help.close;
  // A host can leave Hint out in the middle of a play, also with a hint open.
  const asked = assist === "hint" ? help.current : null;
  const whole = asked?.stage === "whole";
  const hint = whole || asked?.stage === "place" ? asked.hint : null;
  const words =
    asked && hint ? hintWords(hint, puzzle, asked.board, texts.hints) : null;
  const technique = hint?.kind === "step" ? hint.technique : undefined;
  const hintText = words && (whole ? words.sentence : words.pointer);
  const highlight = useMemo(() => {
    if (!asked || !hint) return undefined;
    return hint.kind === "step" && !whole
      ? stepPlace(hint.reason, puzzle)
      : hintPicture(hint, puzzle, asked.board);
  }, [asked, hint, whole, puzzle]);

  // What Check found, without the marks that the stroke has just changed, and
  // the mistakes that a hint has found.
  const wrong = new Set([
    ...[...state.wrong].filter((side) => marks[side] === state.marks[side]),
    ...(hint?.kind === "mistakes" ? hint.sides : []),
  ]);
  const canUndo = state.history.length > 0 || drawing;
  const canRedo = state.undone.length > 0;
  const hasMarks = marks.some((mark) => mark !== "unknown");

  // What a control does comes after what the stroke in progress has done.
  const control = (action: GameAction) => {
    input.settle();
    dispatch(action);
    // The answer of Check stands where the hint is.
    if (action.type === "CHECK") help.close();
  };

  const ask = (question: "reset" | "leave") => {
    input.settle();
    setAsking(question);
  };

  const requestHint = () => {
    // The hint that is open is the one for this board. Another press asks for the
    // rest of it.
    if (hint) {
      help.showWhole();
      return;
    }
    input.settle();
    setHintsUsed((count) => count + 1);
    setNotice(null);
    setInspected(null);
    callHost(hostRef.current.onHintRequest);
    help.ask();
  };

  const applyHint = () => {
    if (hint?.kind === "step") {
      const marks = hint.marks.map(([side, mark]) => ({ side, mark }));
      control({ type: "APPLY_HINT", marks });
    } else if (hint?.kind === "reveal") {
      const { side, mark } = hint;
      control({ type: "APPLY_HINT", marks: [{ side, mark }] });
    }
  };
  const eraseMistakes = () => {
    if (hint?.kind === "mistakes") {
      control({ type: "ERASE_MARKS", sides: [...hint.sides] });
    }
  };

  const keysHelpId = useId();
  const keys = useBoardKeys({
    puzzle,
    marks,
    drawing: input.cells,
    disabled: state.completed,
    onStroke: (cells) => control({ type: "STROKE", cells }),
    onToggleCross: (side) => control({ type: "TOGGLE_CROSS", side }),
    onRefused: input.refuse,
    onSplit: canSplit ? splitLine : null,
    onKey: (outcome) => (outcome ? say(outcome) : setHeard(null)),
  });

  // Whether the Escape that is down was used in the player: by the board, by the
  // panel of the hint, or here. It stays used while it is held, or its repeats
  // would close a dialog of the host around the player.
  const escapeUsedRef = useRef(false);
  const onKeyDown = (event: KeyboardEvent) => {
    if (event.key === "Escape") {
      if (event.repeat) {
        if (escapeUsedRef.current) event.preventDefault();
        return;
      }
      escapeUsedRef.current = event.defaultPrevented || hint !== null;
      if (hint && !event.defaultPrevented) {
        event.preventDefault();
        help.close();
      }
      return;
    }
    if (!(event.ctrlKey || event.metaKey) || event.altKey) return;
    const key = event.key.toLowerCase();
    const redo =
      (key === "z" && event.shiftKey) ||
      (key === "y" && event.ctrlKey && !event.shiftKey);
    if (!redo && key !== "z") return;
    event.preventDefault();
    if (redo ? canRedo : canUndo) {
      control({ type: redo ? "REDO" : "UNDO" });
      say({ kind: redo ? "redone" : "undone" });
    } else {
      say({ kind: "none" });
    }
  };

  const focusBoard = () =>
    rootRef.current
      ?.querySelector<SVGSVGElement>(".zebra-playable")
      ?.focus({ preventScroll: true });

  // A button that is disabled by its own press loses the focus, and the keys
  // with it. The board takes both over.
  useLayoutEffect(() => {
    const root = rootRef.current;
    const tree = root?.getRootNode() as Partial<DocumentOrShadowRoot>;
    const focused = tree?.activeElement;
    if (
      focused instanceof HTMLButtonElement &&
      focused.disabled &&
      root?.contains(focused)
    ) {
      focusBoard();
    }
  });

  const counts = countsText(puzzle, texts);
  const drawn = layOut(puzzle);
  // The dialogs are siblings of the player and not inside it, so that the keys
  // pressed in them do not reach the board behind them.
  return (
    <>
      <div
        ref={rootRef}
        lang={lang}
        className="zebra-player w-full dark:text-slate-100"
        onKeyDown={onKeyDown}
        onKeyUp={(event) => {
          if (event.key === "Escape") escapeUsedRef.current = false;
        }}
      >
        <div
          ref={layoutRef}
          className="zebra-layout"
          style={
            {
              "--zebra-board-ratio": drawn.width / drawn.height,
            } as CSSProperties
          }
        >
          {hostNotice && (
            <div data-slot="notice" className="w-full max-w-md">
              {hostNotice}
            </div>
          )}
          <header
            data-slot="header"
            className="flex w-full max-w-md flex-wrap items-center gap-x-2 whitespace-nowrap zebra-low:gap-x-1"
          >
            {showTitle && (
              <h1 className="text-xl font-bold zebra-low:text-base">
                {texts.title}
              </h1>
            )}
            {difficulty && (
              <span className="rounded-sm bg-gray-200 px-2 py-0.5 text-xs dark:bg-slate-700">
                {texts.difficulties[difficulty]}
              </span>
            )}
            {onShowHowToPlay && (
              <button
                type="button"
                onClick={() => onShowHowToPlay(technique)}
                className="group -mx-1.5 zebra-low:-mr-1 flex size-10 cursor-pointer touch-manipulation items-center justify-center text-sm font-bold text-gray-600 dark:text-slate-300"
                aria-label={texts.howToPlay}
              >
                <span className="flex size-7 items-center justify-center rounded-full border border-gray-400 group-hover:bg-gray-200 dark:border-slate-500 dark:group-hover:bg-slate-700">
                  ?
                </span>
              </button>
            )}
            {onNewPuzzle && (
              <button
                type="button"
                onClick={() => {
                  if (hasMarks && !state.completed) ask("leave");
                  else onNewPuzzle();
                }}
                className="ml-auto min-h-10 min-w-10 cursor-pointer touch-manipulation text-sm text-blue-700 underline hover:text-blue-900 dark:text-blue-400 dark:hover:text-blue-300"
              >
                {texts.newPuzzle}
              </button>
            )}
          </header>
          <BoardDrawing
            puzzle={puzzle}
            board={boardOf(marks)}
            loop={state.completed ? solution : undefined}
            derived={derived}
            wrong={wrong}
            refused={input.refused}
            highlight={highlight}
            inspected={split ?? undefined}
            label={texts.board(puzzle.n)}
            handlers={input.handlers}
            cursor={{ ...keys, describedBy: keysHelpId }}
          />
          <div
            data-slot="controls"
            // Above it is the count of the uses, at the corner of Check and Hint.
            className="flex w-full flex-col items-center gap-1 pt-1.5"
          >
            <p id={keysHelpId} hidden>
              {texts.speech.help}
              {canSplit && texts.sentenceGap + texts.speech.helpSplit}
            </p>
            {counts !== null && <p className="sr-only">{counts}</p>}
            {/* A new element for each key, so that a sentence is said again
                when the next key leads to the same one. */}
            <div aria-live="polite" aria-atomic="true" className="sr-only">
              {heard && (
                <p key={heard.number}>
                  {spokenText(
                    puzzle,
                    state.marks,
                    keys.cell,
                    heard.outcome,
                    texts,
                  )}
                </p>
              )}
            </div>
            <div aria-live="polite" aria-atomic="true" className="sr-only">
              {words && `${words.name}${texts.nameGap}${hintText}`}
            </div>
            <CommonControls
              canUndo={canUndo}
              onUndo={() => control({ type: "UNDO" })}
              canRedo={canRedo}
              onRedo={() => control({ type: "REDO" })}
              canReset={hasMarks}
              onReset={() => ask("reset")}
              onCheck={() => control({ type: "CHECK" })}
              onHint={requestHint}
              allowCheck={assist !== "none"}
              allowHint={assist === "hint"}
              completed={state.completed}
              checksUsed={checksUsed}
              hintsUsed={hintsUsed}
              hintPending={asked?.stage === "asking"}
              texts={texts}
            />
            {/* The notes keep their room behind a hint. It stands under the
                buttons and grows down, so that they and the board stay where
                they are. `useRestHeight` measures the notes without it, and
                the space over them, a margin, with the buttons. */}
            <div
              data-slot="notes"
              className="mt-1 grid w-full justify-items-center *:[grid-area:1/1]"
            >
              <div
                className={`flex w-full justify-center self-start ${words ? "invisible" : ""}`}
              >
                <StatusLine
                  state={state}
                  derived={derived}
                  notice={asked?.stage === "none" ? "noHint" : notice}
                  split={split && splitWords(split, texts)}
                  next={
                    onNextPuzzle && (
                      <NextPuzzleButton
                        onClick={onNextPuzzle}
                        pending={nextPuzzlePending}
                        texts={texts}
                      />
                    )
                  }
                  texts={texts}
                />
              </div>
              {hint && words && (
                <HintPanel
                  hint={hint}
                  whole={whole}
                  name={words.name}
                  text={hintText ?? ""}
                  onShowWhole={help.showWhole}
                  onApply={applyHint}
                  onErase={eraseMistakes}
                  onClose={help.close}
                  onAbout={
                    technique &&
                    onShowHowToPlay &&
                    (() => onShowHowToPlay(technique))
                  }
                  onFocusLost={focusBoard}
                  texts={texts}
                />
              )}
            </div>
            <ZebraLoopTools
              noted={derived.autoCrosses.length > 0 && !state.completed}
              autoCrosses={autoCrosses}
              onAutoCrossesChange={onAutoCrossesChange}
              texts={texts}
            />
          </div>
          {footer && (
            <div data-slot="footer" className="w-full max-w-md">
              {footer}
            </div>
          )}
        </div>
      </div>
      {asking === "reset" && (
        <ConfirmDialog
          title={texts.resetTitle}
          message={texts.resetMessage}
          confirmLabel={texts.reset}
          cancelLabel={texts.cancel}
          lang={lang}
          onConfirm={() => {
            setAsking(null);
            control({ type: "RESET" });
          }}
          onCancel={() => setAsking(null)}
        />
      )}
      {asking === "leave" && (
        <ConfirmDialog
          title={texts.leaveTitle}
          message={texts.leaveMessage}
          confirmLabel={texts.leaveConfirm}
          cancelLabel={texts.cancel}
          lang={lang}
          onConfirm={() => {
            setAsking(null);
            onNewPuzzle?.();
          }}
          onCancel={() => setAsking(null)}
        />
      )}
    </>
  );
}
