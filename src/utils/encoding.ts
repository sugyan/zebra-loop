import { Grid, MAX_N, MIN_N } from "../grid";
import { countOf, type Puzzle } from "../types";

/*
 * The compact form of a puzzle: one line, safe in a URL. It is
 * `z1.<n>.<black>.<walls>.<counts>`, as the README of the Rust crate
 * `zebra-loop-core` describes it. Both sides write the same text for a puzzle
 * and refuse the same texts.
 */

/** The version of the form, its first part. */
const VERSION = "z1";

/** Bits per grid line in the last field. */
const COUNT_BITS = 5;

/** The digits of base64url. */
const BASE64 =
  "ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789-_";

/** Why a text is not the compact form of a puzzle. */
export type PuzzleTextErrorKind =
  /** It does not start with the known version `z1.`. */
  | "version"
  /** It does not have five parts between its dots. */
  | "parts"
  /** The second part is no board size, in plain decimal. */
  | "size"
  /** A field has a character that is no digit of base64url. */
  | "base64"
  /** A field is not as long as the size asks for. */
  | "length"
  /** A bit after the end of the data of a field is set. */
  | "unused-bits"
  /** Five bits stand for a count that is larger than the board size. */
  | "count-code";

/**
 * What `decodePuzzle` throws. The `message` says in English what was expected;
 * `kind` is for a host that has words of its own.
 */
export class PuzzleTextError extends Error {
  readonly kind: PuzzleTextErrorKind;

  constructor(kind: PuzzleTextErrorKind, message: string) {
    super(message);
    this.name = "PuzzleTextError";
    this.kind = kind;
  }
}

/** The compact form of a valid puzzle. Every puzzle has exactly one. */
export function encodePuzzle(puzzle: Puzzle): string {
  const grid = new Grid(puzzle.n);
  const flags = (length: number, ids: readonly number[]) => {
    const set = new Set(ids);
    return Array.from({ length }, (_, id) => set.has(id));
  };
  const counts = grid.lines().flatMap((line) => {
    const count = countOf(puzzle, line);
    const code = count === null ? 0 : count / 2 + 1;
    return Array.from(
      { length: COUNT_BITS },
      (_, k) => ((code >> (COUNT_BITS - 1 - k)) & 1) === 1,
    );
  });
  return [
    VERSION,
    puzzle.n,
    encodeBits(flags(grid.nCells, puzzle.black)),
    encodeBits(flags(grid.nSides, puzzle.walls)),
    encodeBits(counts),
  ].join(".");
}

/**
 * Reads what `encodePuzzle` writes, and nothing else: any other text throws a
 * `PuzzleTextError`. Whether the puzzle has exactly one solution is not
 * checked.
 */
export function decodePuzzle(text: string): Puzzle {
  const parts = text.split(".");
  if (parts[0] !== VERSION) {
    throw new PuzzleTextError(
      "version",
      `expected a text that starts with "${VERSION}."`,
    );
  }
  if (parts.length !== 5) {
    throw new PuzzleTextError(
      "parts",
      `expected 5 parts separated by ".", found ${parts.length}`,
    );
  }
  const n = Number(parts[1]);
  if (String(n) !== parts[1] || !(n >= MIN_N && n <= MAX_N && n % 1 === 0)) {
    throw new PuzzleTextError(
      "size",
      `expected a board size from ${MIN_N} to ${MAX_N}`,
    );
  }

  const grid = new Grid(n);
  const lines = grid.lines();
  const black = decodeBits("black cells", parts[2], grid.nCells);
  const walls = decodeBits("walls", parts[3], grid.nSides);
  const codes = decodeBits("counts", parts[4], lines.length * COUNT_BITS);
  const counts = lines.map(({ vertical, index }, k) => {
    const code = codes
      .slice(k * COUNT_BITS, (k + 1) * COUNT_BITS)
      .reduce((value, bit) => value * 2 + Number(bit), 0);
    if (code > n / 2 + 1) {
      const line = `${vertical ? "vertical" : "horizontal"} line ${index}`;
      throw new PuzzleTextError(
        "count-code",
        `counts: the code ${code} of ${line} is no count`,
      );
    }
    return code === 0 ? null : (code - 1) * 2;
  });
  const idsOf = (bits: boolean[]) =>
    bits.flatMap((bit, id) => (bit ? [id] : []));
  return {
    n,
    black: idsOf(black),
    walls: idsOf(walls),
    vertical: counts.slice(0, n - 1),
    horizontal: counts.slice(n - 1),
  };
}

/** The characters that a field of `bits` bits takes: base64 of whole bytes. */
function encodedLength(bits: number): number {
  return Math.ceil((Math.ceil(bits / 8) * 8) / 6);
}

/**
 * Unpadded base64url of the bytes that `bits` fill, the first bit being the
 * highest of the first byte; the bits left over at the end are 0.
 */
function encodeBits(bits: readonly boolean[]): string {
  return Array.from({ length: encodedLength(bits.length) }, (_, digit) => {
    let value = 0;
    for (let k = 0; k < 6; k++) {
      value = value * 2 + Number(bits[6 * digit + k] ?? false);
    }
    return BASE64[value];
  }).join("");
}

/** The `length` bits of a field, whose name is for the errors. */
function decodeBits(field: string, text: string, length: number): boolean[] {
  const bits = [...text].flatMap((character) => {
    const value = BASE64.indexOf(character);
    if (value < 0) {
      throw new PuzzleTextError(
        "base64",
        `${field}: ${JSON.stringify(character)} is not a base64url character`,
      );
    }
    return [5, 4, 3, 2, 1, 0].map((bit) => ((value >> bit) & 1) === 1);
  });
  const expected = encodedLength(length);
  if (text.length !== expected) {
    throw new PuzzleTextError(
      "length",
      `${field}: expected ${expected} characters, found ${text.length}`,
    );
  }
  if (bits.slice(length).includes(true)) {
    throw new PuzzleTextError(
      "unused-bits",
      `${field}: the unused bits at the end are not 0`,
    );
  }
  return bits.slice(0, length);
}
