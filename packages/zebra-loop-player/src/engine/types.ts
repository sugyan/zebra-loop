import type { Board, Difficulty, Puzzle, Solution } from "../types";
import type { Hint } from "./hint";

/** What a call of `generatePuzzle` can be given besides the puzzle's own. */
export interface GenerateOptions {
  /**
   * Aborts when nobody waits for the puzzle any more. An engine that can stop
   * its work does so then, and rejects with an `AbortError`. One that cannot may
   * ignore the signal: an answer that comes all the same is dropped.
   */
  signal?: AbortSignal;
}

export interface GenerateResult {
  puzzle: Puzzle;
  solution: Solution;
  /** The lowest difficulty whose techniques solve the puzzle. */
  difficulty: Difficulty;
  /**
   * Whether that is the difficulty that was asked for. An engine that knows of
   * no other case can leave it out.
   */
  exact?: boolean;
}

/**
 * Engine behind the player.
 *
 * This package ships no implementation: each host injects its own, such as one
 * that runs the Rust crates as WebAssembly or one that asks a remote API.
 *
 * `generatePuzzle` and `requestHint` return promises, so that the player does
 * not have to know how its engine works. `randomSeed` is synchronous: a seed is
 * drawn on the spot, for example from Web Crypto. Seeds are `bigint`s because
 * the generator takes any 64-bit number, which a `number` cannot hold.
 */
export interface ZebraLoopEngine {
  generatePuzzle(
    n: number,
    seed: bigint,
    difficulty?: Difficulty,
    options?: GenerateOptions,
  ): Promise<GenerateResult>;
  /**
   * A hint for `board`; `null` from an engine that has none. The engine gets the
   * solution with it, so that it can tell a wrong mark without solving the puzzle
   * again.
   */
  requestHint(
    puzzle: Puzzle,
    solution: Solution,
    board: Board,
  ): Promise<Hint | null>;
  /**
   * A seed for a puzzle that the player asks for without one. Any that
   * `generatePuzzle` takes will do, but it is shown under the puzzle, and players
   * tell it to others and write it down: a short one, of nine digits say, is
   * kinder to them than one of 64 random bits.
   */
  randomSeed(): bigint;
}
