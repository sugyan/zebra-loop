import type { Board, Difficulty, Puzzle, Solution } from "../types";
import type { Hint } from "./hint";

export interface GenerateResult {
  puzzle: Puzzle;
  solution: Solution;
  /** The lowest difficulty whose techniques solve the puzzle. */
  difficulty: Difficulty;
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
  randomSeed(): bigint;
}
