import {
  useEffect,
  useMemo,
  useRef,
  useState,
  type CSSProperties,
} from "react";
import {
  PuzzleApp,
  type Difficulty,
  type ZebraLoopEngine,
} from "zebra-loop-player";
import { Notice } from "./Notice";
import {
  dropFromUrl,
  linkFromUrl,
  putPuzzleInUrl,
  putVersionInUrl,
  takePuzzleFromUrl,
} from "./url";
import "zebra-loop-player/styles.css";

/** What the page says around the app. */
const TEXTS = {
  noPuzzle: "This link does not lead to a puzzle.",
  otherVersion:
    "The generator has changed since this link was made, so this may be a different puzzle.",
  close: "Close",
};

/** The engine of the page, which also knows the version of its generator. */
export interface AppEngine extends ZebraLoopEngine {
  generatorVersion(): Promise<number>;
}

/** What there is to say about the link that the page was opened with. */
type LinkNotice =
  /** It speaks of a puzzle, but names none. */
  | "noPuzzle"
  /**
   * Its puzzle is on the screen, but it is from another version of the
   * generator than this one.
   */
  | "otherVersion";

/**
 * The storage of this tab, which a reload leaves as it is. To read it throws
 * where the browser blocks it; the game is then not kept.
 */
function tabStorage(): Storage | undefined {
  try {
    return window.sessionStorage;
  } catch {
    return undefined;
  }
}

/**
 * The web page around `<PuzzleApp>`. It brings the storage for the game, keeps
 * the parameters of the puzzle in the URL, and says what there is to say about
 * the link that led here.
 */
function App({ engine }: { engine: AppEngine }) {
  const [storage] = useState(tabStorage);
  const [link] = useState(linkFromUrl);
  const [notice, setNotice] = useState<LinkNotice | null>(
    !link.request &&
      (link.invalid.length > 0 ||
        Object.values(link.parts).some((part) => part !== undefined))
      ? "noPuzzle"
      : null,
  );
  const [noticeHeight, setNoticeHeight] = useState(0);
  // Changes whenever another puzzle, or none, is on the screen.
  const turnRef = useRef(0);

  useEffect(() => {
    if (link.useless.length > 0) dropFromUrl(link.useless);
  }, [link]);

  // The engine as the app gets it. A puzzle that it has made for a request that
  // is still wanted comes on the screen, be it that of the link, of which
  // `onGenerated` does not tell, or one of the form.
  const appEngine = useMemo<ZebraLoopEngine>(() => {
    const onShown = async (
      n: number,
      seed: bigint,
      difficulty?: Difficulty,
    ) => {
      const turn = ++turnRef.current;
      setNotice(null);
      const { request } = link;
      if (
        link.version === null ||
        request?.n !== n ||
        request.seed !== seed ||
        request.difficulty !== difficulty
      ) {
        return;
      }
      const version = await engine.generatorVersion().catch(() => null);
      if (version === null || turn !== turnRef.current) return;
      if (String(version) === link.version) return;
      setNotice("otherVersion");
      // From now on the URL is for the puzzle that is shown.
      putVersionInUrl(version);
    };
    return {
      generatePuzzle: async (n, seed, difficulty, options) => {
        const made = await engine.generatePuzzle(n, seed, difficulty, options);
        if (!options?.signal?.aborted) void onShown(n, seed, difficulty);
        return made;
      },
      requestHint: (...asked) => engine.requestHint(...asked),
      randomSeed: () => engine.randomSeed(),
    };
  }, [engine, link]);

  const onGenerated = async (
    n: number,
    seed: string,
    difficulty: Difficulty,
  ) => {
    putPuzzleInUrl(n, seed, difficulty);
    const turn = turnRef.current;
    const version = await engine.generatorVersion().catch(() => null);
    if (version !== null && turn === turnRef.current) putVersionInUrl(version);
  };

  const onCleared = () => {
    turnRef.current++;
    setNotice(null);
    takePuzzleFromUrl();
  };

  return (
    <div
      className="mx-auto max-w-6xl px-2 [--zebra-player-max-height:calc(100svh-0.75rem-var(--notice-height))]"
      style={{ "--notice-height": `${noticeHeight}px` } as CSSProperties}
    >
      {/* The player gets the height of the window but for the space here. */}
      <main className="pt-2 pb-1">
        {notice && (
          <Notice onHeight={setNoticeHeight}>
            <p
              role="status"
              className={
                notice === "noPuzzle"
                  ? "px-3 py-1 text-center text-sm"
                  : "py-1 pl-3 text-xs"
              }
            >
              {TEXTS[notice]}
            </p>
            {notice === "otherVersion" && (
              <button
                type="button"
                aria-label={TEXTS.close}
                onClick={() => setNotice(null)}
                className="size-10 shrink-0 cursor-pointer touch-manipulation text-xl"
              >
                <span aria-hidden="true">×</span>
              </button>
            )}
          </Notice>
        )}
        <PuzzleApp
          engine={appEngine}
          initialRequest={link.request}
          initialForm={link.parts}
          storage={storage}
          lang="en"
          onGenerated={onGenerated}
          onCleared={onCleared}
        />
      </main>
    </div>
  );
}

export default App;
