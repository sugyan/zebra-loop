import type {
  Difficulty,
  GenerateResult,
  ZebraLoopEngine,
} from "zebra-loop-player";
import {
  easy8,
  medium10,
  tutorial6,
  type Fixture,
} from "zebra-loop-player/fixtures";

/** The puzzle of each size, with the difficulty that it has. */
const PUZZLES = new Map<number, Fixture & { difficulty: Difficulty }>([
  [6, { ...tutorial6, difficulty: "easy" }],
  [8, { ...easy8, difficulty: "easy" }],
  [10, { ...medium10, difficulty: "medium" }],
]);

/** How long it seems to work, in ms, so that the app shows that it waits. */
const DELAY_MS = 400;

/**
 * Stands in for the engine that will generate puzzles. It has one fixed puzzle
 * per size, whatever the seed and the difficulty, and no hints.
 */
export class FixtureEngine implements ZebraLoopEngine {
  async generatePuzzle(n: number): Promise<GenerateResult> {
    await new Promise((resolve) => setTimeout(resolve, DELAY_MS));
    const puzzle = PUZZLES.get(n);
    if (!puzzle) throw new Error(`there is no puzzle of size ${n}`);
    return puzzle;
  }

  requestHint(): Promise<null> {
    return Promise.resolve(null);
  }

  randomSeed(): bigint {
    return crypto.getRandomValues(new BigUint64Array(1))[0];
  }
}
