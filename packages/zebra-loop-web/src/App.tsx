import init, { generate_puzzle, next_hint } from "zebra-loop-wasm";
import {
  PUZZLE_SIZES,
  PuzzleApp,
  normalizeDifficultyParam,
  parseSeed,
  wasmEngine,
  type PuzzleRequest,
  type ZebraLoopEngine,
} from "puzzle-players/zebra-loop";
import "puzzle-players/zebra-loop/styles.css";

let loading: Promise<unknown> | undefined;

/** Fetches the WebAssembly once. After a failure the next call tries again. */
function load(): Promise<unknown> {
  loading ??= init().catch((error: unknown) => {
    loading = undefined;
    throw error;
  });
  return loading;
}

// The page starts the fetch as it opens, so that the WebAssembly is mostly
// there when somebody presses Generate. A failure here is silent: the next
// puzzle fetches again and reports a failure of its own.
load().catch(() => undefined);

const wasm = wasmEngine(async () => {
  await load();
  return { generate_puzzle, next_hint };
});

const engine: ZebraLoopEngine = {
  ...wasm,
  // The seed is shown under the puzzle and is in its link. One of at most nine
  // digits can be read out and written down, one of up to twenty hardly.
  randomSeed: () => wasm.randomSeed() % 1_000_000_000n,
};

/** The puzzle that the page's URL asks for, if any. */
function requestFromUrl(): PuzzleRequest | null {
  const params = new URLSearchParams(window.location.search);
  const n = PUZZLE_SIZES.find((size) => String(size) === params.get("n"));
  const seed = parseSeed(params.get("seed") ?? "");
  if (n === undefined || seed === null) return null;
  const difficulty = normalizeDifficultyParam(params.get("difficulty"));
  // Without its difficulty the seed would give another puzzle than the link
  // was made for.
  if (params.has("difficulty") && difficulty === undefined) return null;
  return { n, seed, difficulty };
}

/** Makes the URL that of the puzzle on the screen, or of the form. */
function putInUrl(params: Record<string, string>) {
  const url = new URL(window.location.href);
  url.search = new URLSearchParams(params).toString();
  window.history.replaceState(null, "", url);
}

/** Where the marks outlive a reload, unless the browser blocks it. */
function tabStorage(): Storage | undefined {
  try {
    return window.sessionStorage;
  } catch {
    return undefined;
  }
}

const initialRequest = requestFromUrl();
const storage = tabStorage();

/**
 * The player of Zebra Loop with the engine of this repository. The puzzle's
 * parameters are in the URL, so a link leads to the same puzzle as long as the
 * generator's version stays the same.
 */
export default function App() {
  return (
    <PuzzleApp
      engine={engine}
      initialRequest={initialRequest}
      storage={storage}
      // A puzzle of any difficulty has none in its link.
      onGenerated={(n, seed, difficulty) =>
        putInUrl({ n: String(n), seed, ...(difficulty && { difficulty }) })
      }
      onCleared={() => putInUrl({})}
    />
  );
}
