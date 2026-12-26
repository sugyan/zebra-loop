import {
  useCallback,
  useEffect,
  useId,
  useRef,
  useState,
  type SyntheticEvent,
} from "react";
import { flushSync } from "react-dom";
import type { Technique } from "../engine/hint";
import type { GenerateResult, ZebraLoopEngine } from "../engine/types";
import { wordsOf, type Lang } from "../messages";
import type { Messages } from "../messages/types";
import {
  DIFFICULTIES,
  PUZZLE_SIZES,
  type Board,
  type Difficulty,
  type Puzzle,
} from "../types";
import { callHost } from "../utils/host";
import { parseSeed } from "../utils/seed";
import {
  forgetBoard,
  keepAutoCrosses,
  keepBoard,
  keptAutoCrosses,
  keptBoard,
  type GameStorage,
} from "../utils/storage";
import { HowToPlayModal } from "./HowToPlayModal";
import { Player } from "./Player";

/** A puzzle to generate. */
export interface PuzzleRequest {
  n: number;
  seed: bigint;
  difficulty?: Difficulty;
}

export interface PuzzleAppProps {
  /**
   * The engine that generates the puzzles and gives the hints. Keep the same
   * one across renders: a puzzle that is being generated starts over with
   * another engine.
   */
  engine: ZebraLoopEngine;
  /**
   * A puzzle to generate right away, for a host that restores one from
   * somewhere, such as a URL. Only that of the first render counts.
   */
  initialRequest?: PuzzleRequest | null;
  /**
   * What the form holds at first, for a host that knows only a part of a
   * puzzle. Only that of the first render counts, and none beside an
   * `initialRequest`, whose values the form has.
   */
  initialForm?: Partial<PuzzleRequest>;
  /**
   * Where to keep the marks on the board, such as `window.sessionStorage`, so
   * that they are there again when the same puzzle comes back after a reload.
   * They are kept until the board is empty or the player leaves the puzzle. The
   * switch for the automatic crosses is kept as well, and nothing else. By
   * default nothing is kept. A storage that throws is one that keeps nothing.
   */
  storage?: GameStorage;
  /** The language of the texts. By default that of the browser. */
  lang?: Lang;
  /**
   * Every text of the form, the player and How to play, for a host that has its
   * own. By default those of `lang`.
   */
  messages?: Messages;
  /**
   * Whether the form and the player have the name of the puzzle as their
   * heading, an `<h1>`, which they have by default.
   */
  showTitle?: boolean;
  /**
   * Called with what the player asked for once the puzzle is generated, so
   * that the host can record it: in the form, or with "Next puzzle", which asks
   * for the size and the difficulty of the puzzle before. It is not called for
   * `initialRequest`, which the host knows.
   */
  onGenerated?: (n: number, seed: string, difficulty: Difficulty) => void;
  /**
   * Called when the player leaves a puzzle for the form. After "Next puzzle"
   * that is only where the next one does not come within a second.
   */
  onCleared?: () => void;
  /**
   * Called when the puzzle on the screen is solved, as `onComplete` of
   * `<Player>` is, for a host that celebrates it in its own way.
   */
  onComplete?: () => void;
}

/** How long a puzzle is in the making before the form offers Cancel, in ms. */
const CANCEL_AFTER_MS = 1000;

/** What went wrong with the last request. */
type Failure =
  | { kind: "seed" }
  /** What the engine said about it, in its own words. */
  | { kind: "engine"; message: string };

function engineFailure(error: unknown): Failure {
  const message = error instanceof Error ? error.message : String(error);
  return { kind: "engine", message };
}

/** A request that the engine is working on. */
interface Pending extends PuzzleRequest {
  /** What to tell the host when it is done; not for the initial request. */
  asked?: Difficulty;
  /** The solved puzzle that is on the screen until this one is there. */
  after?: Puzzle;
}

/** The puzzle on the screen, with the marks that were kept for it. */
interface Game extends GenerateResult {
  /** Tells it from the one before, which may be the same puzzle. */
  number: number;
  board?: Board;
  /** The difficulty that was asked for, if the puzzle has another one. */
  missed?: Difficulty;
}

/**
 * The whole app for one puzzle at a time: the form that asks for a puzzle, the
 * player, and How to play.
 *
 * It knows nothing of where it runs. What a host does with the parameters of a
 * puzzle, such as keeping them in the URL, goes through the callbacks.
 */
export function PuzzleApp({
  engine,
  initialRequest,
  initialForm,
  storage,
  lang: hostLang,
  messages,
  showTitle = true,
  onGenerated,
  onCleared,
  onComplete,
}: PuzzleAppProps) {
  const { texts, lang } = wordsOf(hostLang, messages);
  const [pending, setPending] = useState<Pending | null>(
    initialRequest ?? null,
  );
  const [game, setGame] = useState<Game | null>(null);
  const [failure, setFailure] = useState<Failure | null>(null);
  // The request that has taken so long that it can be cancelled.
  const [slow, setSlow] = useState<Pending | null>(null);
  // The seed of the last request that came to an end, which may be a failure.
  const [lastSeed, setLastSeed] = useState<string>();
  // How to play is open, and at which technique.
  const [showHowToPlay, setShowHowToPlay] = useState<
    { technique?: Technique } | false
  >(false);
  // A preference of the player, which is kept while no puzzle is on the screen.
  const [autoCrosses, setAutoCrosses] = useState(() =>
    keptAutoCrosses(storage),
  );

  const filled = initialRequest ?? initialForm;
  const [size, setSize] = useState<number>(
    PUZZLE_SIZES.find((n) => n === filled?.n) ?? PUZZLE_SIZES[0],
  );
  const [difficulty, setDifficulty] = useState<Difficulty>(
    filled?.difficulty ?? DIFFICULTIES[0],
  );
  const [seedText, setSeedText] = useState(filled?.seed?.toString() ?? "");
  const id = useId();
  const appRef = useRef<HTMLDivElement>(null);
  const generateRef = useRef<HTMLButtonElement>(null);
  const gamesRef = useRef(0);
  // Whether the focus has yet to follow from the form to the player, or back.
  const focusDueRef = useRef(false);
  // Whether the puzzle came by itself. Nobody is at the keys then, and a ring
  // round the board would only puzzle.
  const quietRef = useRef(false);

  const hostRef = useRef({ onGenerated, onCleared, storage });
  useEffect(() => {
    hostRef.current = { onGenerated, onCleared, storage };
  }, [onGenerated, onCleared, storage]);

  // Gives the screen back to the form.
  const leave = useCallback((puzzle: Puzzle) => {
    // The player has left the marks for good, also where the next puzzle turns
    // out to be the same.
    forgetBoard(hostRef.current.storage, puzzle);
    focusDueRef.current = true;
    setGame(null);
    // The next puzzle is a new one unless the player types this seed again.
    setSeedText("");
    callHost(hostRef.current.onCleared);
  }, []);

  // The one place that generates, for the initial request, for the form and for
  // "Next puzzle". That leaves the solved puzzle on the screen, since the next one
  // mostly comes at once. When it does not, or fails, the form is there for it. When
  // the request is cancelled or the app is gone, the engine is told, an answer
  // that comes all the same is dropped, and the host does not hear of it.
  useEffect(() => {
    if (!pending) return;
    let dropped = false;
    let ended = false;
    const { n, seed, difficulty, asked, after } = pending;
    const controller = new AbortController();
    let left = after === undefined;
    const toForm = () => {
      if (after && !left) leave(after);
      left = true;
    };
    const timer = setTimeout(() => {
      setSlow(pending);
      toForm();
    }, CANCEL_AFTER_MS);
    const generate = async () => {
      try {
        const { signal } = controller;
        const result = await engine.generatePuzzle(n, seed, difficulty, {
          signal,
        });
        if (dropped) return;
        focusDueRef.current = true;
        quietRef.current = asked === undefined;
        if (after && !left) forgetBoard(hostRef.current.storage, after);
        const board = keptBoard(hostRef.current.storage, result.puzzle);
        const missed = result.exact === false ? difficulty : undefined;
        setGame({ ...result, number: ++gamesRef.current, board, missed });
        if (asked) {
          callHost(hostRef.current.onGenerated, n, seed.toString(), asked);
        }
      } catch (error) {
        if (dropped) return;
        toForm();
        setFailure(engineFailure(error));
      }
      ended = true;
      setLastSeed(seed.toString());
      setPending(null);
    };
    void generate();
    return () => {
      dropped = true;
      clearTimeout(timer);
      if (!ended) controller.abort();
    };
  }, [engine, pending, leave]);

  // What had the focus goes away with the form or the player, and the keys of
  // the board work only while the player has it. How to play keeps the focus
  // until it is closed, and so does what is outside of the app.
  useEffect(() => {
    const app = appRef.current;
    if (!app || !focusDueRef.current || showHowToPlay) return;
    focusDueRef.current = false;
    const root = app.getRootNode() as Partial<DocumentOrShadowRoot>;
    const focused = root.activeElement ?? document.activeElement;
    if (focused && focused !== document.body && !app.contains(focused)) return;
    const target = app.querySelector<HTMLElement | SVGElement>(
      game ? ".zebra-playable" : "form select",
    );
    if (game && quietRef.current) target?.setAttribute("data-quiet", "");
    target?.focus({ preventScroll: true });
  }, [game, showHowToPlay]);

  const cancel = () => {
    // The effect above aborts the request once it is no longer pending. Cancel
    // goes away with it, and the focus moves on to the button that comes back.
    flushSync(() => setPending(null));
    generateRef.current?.focus({ preventScroll: true });
  };

  const submit = (event: SyntheticEvent) => {
    // The page stays, and the form is not submitted by a click.
    event.preventDefault();
    if (pending) return;
    let seed: bigint | null;
    try {
      seed = seedText.trim() === "" ? engine.randomSeed() : parseSeed(seedText);
    } catch (error) {
      setFailure(engineFailure(error));
      return;
    }
    if (seed === null) {
      setFailure({ kind: "seed" });
      return;
    }
    setFailure(null);
    setPending({ n: size, seed, difficulty, asked: difficulty });
  };

  /** Asks for a puzzle like the one on the screen, which is solved. */
  const goOn = ({ puzzle, difficulty: has, missed }: Game) => {
    // What was asked for, where the puzzle is of another difficulty.
    const difficulty = missed ?? has;
    // The form asks for the same, for when it takes over.
    if (PUZZLE_SIZES.some((n) => n === puzzle.n)) setSize(puzzle.n);
    setDifficulty(difficulty);
    setFailure(null);
    try {
      const seed = engine.randomSeed();
      const { n } = puzzle;
      setPending({ n, seed, difficulty, asked: difficulty, after: puzzle });
    } catch (error) {
      leave(puzzle);
      setFailure(engineFailure(error));
    }
  };

  const cancellable = pending !== null && slow === pending;
  const field =
    "min-h-10 rounded-md border border-gray-400 bg-white placeholder:text-gray-500 dark:border-slate-600 dark:bg-slate-800 dark:placeholder:text-slate-400";
  const seedErrorId = `${id}-seed-error`;
  return (
    <div
      ref={appRef}
      lang={lang}
      className="zebra-app flex w-full flex-col items-center dark:text-slate-100"
    >
      {game ? (
        <Player
          key={game.number}
          puzzle={game.puzzle}
          solution={game.solution}
          initialBoard={game.board}
          onBoardChange={(board) => keepBoard(storage, game.puzzle, board)}
          difficulty={game.difficulty}
          engine={engine}
          lang={lang}
          messages={texts}
          showTitle={showTitle}
          autoCrosses={autoCrosses}
          onAutoCrossesChange={(on) => {
            setAutoCrosses(on);
            keepAutoCrosses(storage, on);
          }}
          onNewPuzzle={() => {
            setPending(null);
            leave(game.puzzle);
          }}
          onComplete={onComplete}
          onNextPuzzle={() => goOn(game)}
          nextPuzzlePending={pending !== null}
          onShowHowToPlay={(technique) => setShowHowToPlay({ technique })}
          notice={
            game.missed && (
              <p
                role="status"
                className="mb-1 rounded-md bg-amber-100 px-3 py-1 text-center text-xs dark:bg-amber-900/30 dark:text-amber-100"
              >
                {texts.notExact(
                  texts.difficulties[game.missed],
                  texts.difficulties[game.difficulty],
                )}
              </p>
            )
          }
          footer={
            lastSeed !== undefined && (
              <p className="pt-2 text-center text-xs text-gray-600 zebra-beside:text-left dark:text-slate-400">
                {texts.seedOf(lastSeed)}
              </p>
            )
          }
        />
      ) : (
        <>
          {showTitle && <h1 className="text-2xl font-bold">{texts.title}</h1>}
          <button
            type="button"
            onClick={() => setShowHowToPlay({})}
            className="mt-1 min-h-10 cursor-pointer px-2 text-sm text-blue-700 underline hover:text-blue-900 dark:text-blue-400 dark:hover:text-blue-300"
          >
            {texts.howToPlay}
          </button>
          <form
            onSubmit={submit}
            className="mt-4 grid w-full max-w-xs grid-cols-[auto_1fr] items-center gap-3"
          >
            <label htmlFor={`${id}-size`}>{texts.size}</label>
            <select
              id={`${id}-size`}
              className={`${field} px-2`}
              value={size}
              onChange={(event) => setSize(Number(event.target.value))}
            >
              {PUZZLE_SIZES.map((n) => (
                <option key={n} value={n}>
                  {`${n}×${n}`}
                </option>
              ))}
            </select>
            <label htmlFor={`${id}-difficulty`}>{texts.difficulty}</label>
            <select
              id={`${id}-difficulty`}
              className={`${field} px-2`}
              value={difficulty}
              onChange={(event) =>
                setDifficulty(event.target.value as Difficulty)
              }
            >
              {DIFFICULTIES.map((name) => (
                <option key={name} value={name}>
                  {texts.difficulties[name]}
                </option>
              ))}
            </select>
            <label htmlFor={`${id}-seed`}>{texts.seed}</label>
            <input
              id={`${id}-seed`}
              className={`${field} min-w-0 px-3`}
              type="text"
              inputMode="numeric"
              autoComplete="off"
              placeholder={texts.seedRandom}
              value={seedText}
              onChange={(event) => {
                setSeedText(event.target.value);
                if (failure?.kind === "seed") setFailure(null);
              }}
              aria-invalid={failure?.kind === "seed"}
              aria-describedby={
                failure?.kind === "seed" ? seedErrorId : undefined
              }
            />
            {/* Two buttons, and not one that changes: a press on Cancel would
                submit the form if the button became Generate under it. */}
            {cancellable ? (
              <button
                key="cancel"
                type="button"
                onClick={cancel}
                className="col-span-2 mt-1 min-h-11 cursor-pointer touch-manipulation rounded-md border border-gray-400 bg-white px-4 font-semibold hover:bg-gray-200 dark:border-slate-600 dark:bg-slate-800 dark:hover:bg-slate-700"
              >
                {texts.cancel}
              </button>
            ) : (
              <button
                key="generate"
                ref={generateRef}
                type="submit"
                // A frame that may not submit forms does not even send the event
                // of the form, but it does the click, also for Enter in a field.
                onClick={submit}
                disabled={pending !== null}
                className="col-span-2 mt-1 min-h-11 cursor-pointer touch-manipulation rounded-md border border-blue-700 bg-blue-700 px-4 font-semibold text-white enabled:hover:bg-blue-800 dark:border-blue-500 dark:bg-blue-600 dark:enabled:hover:bg-blue-700 disabled:cursor-progress disabled:opacity-60"
              >
                {pending ? texts.generating : texts.generate}
              </button>
            )}
          </form>
          <div className="mt-3 flex w-full max-w-xs flex-col gap-1 text-sm">
            {cancellable && (
              <p role="status" className="text-center">
                {texts.generating}
              </p>
            )}
            {failure && (
              <p
                role="alert"
                id={seedErrorId}
                className="text-red-700 dark:text-red-400"
              >
                {failure.kind === "seed"
                  ? texts.seedInvalid
                  : texts.generateFailed}
              </p>
            )}
            {failure?.kind === "engine" && failure.message !== "" && (
              <p className="text-xs wrap-anywhere text-gray-600 dark:text-slate-400">
                {failure.message}
              </p>
            )}
            {lastSeed !== undefined && !pending && (
              <p className="text-xs text-gray-600 dark:text-slate-400">
                {texts.lastSeed(lastSeed)}
              </p>
            )}
          </div>
        </>
      )}
      {showHowToPlay && (
        <HowToPlayModal
          lang={lang}
          messages={texts}
          technique={showHowToPlay.technique}
          onClose={() => setShowHowToPlay(false)}
        />
      )}
    </div>
  );
}
