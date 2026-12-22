import { afterEach, describe, expect, it, vi } from "vitest";
import { PUZZLE_SIZES } from "zebra-loop-player";
import { easy8, medium10, tutorial6 } from "zebra-loop-player/fixtures";
import { FixtureEngine } from "./fixture-engine";

afterEach(() => {
  vi.useRealTimers();
});

describe("FixtureEngine", () => {
  it("has a puzzle for every size that the app offers, after a moment", async () => {
    vi.useFakeTimers();
    const engine = new FixtureEngine();
    const puzzles = Promise.all(
      PUZZLE_SIZES.map((n) => engine.generatePuzzle(n)),
    );
    const settled = vi.fn();
    void puzzles.then(settled);
    await vi.advanceTimersByTimeAsync(200);
    expect(settled).not.toHaveBeenCalled();
    await vi.advanceTimersByTimeAsync(1000);
    expect(await puzzles).toEqual([
      { ...tutorial6, difficulty: "easy" },
      { ...easy8, difficulty: "easy" },
      { ...medium10, difficulty: "medium" },
    ]);
  });

  it("fails for any other size", async () => {
    await expect(new FixtureEngine().generatePuzzle(7)).rejects.toThrow(
      "there is no puzzle of size 7",
    );
  });

  it("has no hints", async () => {
    expect(await new FixtureEngine().requestHint()).toBeNull();
  });

  it("draws seeds of 64 bits", () => {
    const engine = new FixtureEngine();
    const seeds = Array.from({ length: 64 }, () => engine.randomSeed());
    expect(new Set(seeds).size).toBe(64);
    expect(seeds.every((seed) => seed >= 0n && seed < 2n ** 64n)).toBe(true);
    // The chance that none of them needs the highest bit is 2^-64.
    expect(seeds.some((seed) => seed >= 2n ** 63n)).toBe(true);
  });
});
