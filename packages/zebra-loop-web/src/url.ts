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
 * the screen, so that a link leads to the same puzzle, `v`, the version of the
 * generator that made it, and `lang`.
 *
 * The URL is replaced and gets no entry of its own in the history of the
 * browser, so that it always belongs to what is on the screen.
 */

/** What the URL says about a puzzle. */
export interface PuzzleLink {
  /** The puzzle that it names; `null` if it names none that there is. */
  request: PuzzleRequest | null;
  /** The parameters that are valid. */
  parts: Partial<PuzzleRequest>;
  /** The names of those that are not. */
  invalid: string[];
  /**
   * The version of the generator that the link was made with, as it stands
   * there. Any other text than that of the present version is another version.
   */
  version: string | null;
}

/**
 * Reads the parameters of the puzzle. It takes a size, a seed and, if there is
 * one, a difficulty that are all valid to name a puzzle: with another
 * difficulty in place of one that there is not, it would be another puzzle.
 */
export function linkFromUrl(): PuzzleLink {
  const params = new URLSearchParams(window.location.search);
  const read = {
    n: PUZZLE_SIZES.find((size) => String(size) === params.get("n")),
    seed: parseSeed(params.get("seed") ?? "") ?? undefined,
    difficulty: normalizeDifficultyParam(params.get("difficulty")),
  };
  const invalid = Object.entries(read)
    .filter(([name, value]) => params.has(name) && value === undefined)
    .map(([name]) => name);
  const { n, seed, difficulty } = read;
  const named = n !== undefined && seed !== undefined && invalid.length === 0;
  return {
    request: named ? { n, seed, difficulty } : null,
    parts: read,
    invalid,
    version: params.get("v"),
  };
}

/** Takes parameters out of the URL. */
export function dropFromUrl(names: readonly string[]) {
  replaceParams(Object.fromEntries(names.map((name) => [name, null])));
}

/** The language that the URL asks for, else that of the browser. */
export function langFromUrl(): Lang {
  const lang = new URLSearchParams(window.location.search).get("lang");
  return lang === "en" || lang === "ja" ? lang : browserLang();
}

/** Writes the puzzle, still without a version. */
export function putPuzzleInUrl(
  n: number,
  seed: string,
  difficulty: Difficulty,
) {
  replaceParams({ n: String(n), seed, difficulty, v: null });
}

export function putVersionInUrl(version: number) {
  replaceParams({ v: String(version) });
}

export function takePuzzleFromUrl() {
  dropFromUrl(["n", "seed", "difficulty", "v"]);
}

export function putLangInUrl(lang: Lang) {
  replaceParams({ lang });
}

/**
 * Sets parameters of the URL, or takes them away, and leaves the others. Where
 * the page may not write its URL, as in some frames, it stays as it is.
 */
function replaceParams(params: Record<string, string | null>) {
  const url = new URL(window.location.href);
  for (const [name, value] of Object.entries(params)) {
    if (value === null) url.searchParams.delete(name);
    else url.searchParams.set(name, value);
  }
  try {
    window.history.replaceState(window.history.state, "", url);
  } catch {
    // The game goes on; only a link and a reload do not lead back to it.
  }
}
