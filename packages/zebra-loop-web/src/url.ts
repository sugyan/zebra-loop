import {
  PUZZLE_SIZES,
  browserLang,
  normalizeDifficultyParam,
  parseSeed,
  type Difficulty,
  type Lang,
  type PuzzleRequest,
} from "zebra-loop-player";

/*
 * What the app keeps in the URL: `n`, `seed` and `difficulty` of the puzzle on
 * the screen, so that a link leads to the same puzzle, and `lang`.
 *
 * The URL is replaced and gets no entry of its own in the history of the
 * browser, so that it always belongs to what is on the screen.
 */

/** The puzzle that the URL asks for; `null` if it names none that there is. */
export function requestFromUrl(): PuzzleRequest | null {
  const params = new URLSearchParams(window.location.search);
  const n = PUZZLE_SIZES.find((size) => String(size) === params.get("n"));
  const seed = parseSeed(params.get("seed") ?? "");
  if (n === undefined || seed === null) return null;
  const difficulty = normalizeDifficultyParam(params.get("difficulty"));
  return { n, seed, difficulty };
}

/** The language that the URL asks for, else that of the browser. */
export function langFromUrl(): Lang {
  const lang = new URLSearchParams(window.location.search).get("lang");
  return lang === "en" || lang === "ja" ? lang : browserLang();
}

export function putPuzzleInUrl(
  n: number,
  seed: string,
  difficulty: Difficulty,
) {
  replaceParams({ n: String(n), seed, difficulty });
}

export function takePuzzleFromUrl() {
  replaceParams({ n: null, seed: null, difficulty: null });
}

export function putLangInUrl(lang: Lang) {
  replaceParams({ lang });
}

/** Sets parameters of the URL, or takes them away, and leaves the others. */
function replaceParams(params: Record<string, string | null>) {
  const url = new URL(window.location.href);
  for (const [name, value] of Object.entries(params)) {
    if (value === null) url.searchParams.delete(name);
    else url.searchParams.set(name, value);
  }
  window.history.replaceState(window.history.state, "", url);
}
