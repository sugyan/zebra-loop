import { describe, expect, it } from "vitest";
import type { Conflict, Hint } from "../engine/hint";
import { DIRS, Grid } from "../grid";
import { WIRE, puzzleOf, wireSteps } from "../test-boards";
import { countOf, isBlack } from "../types";
import { closedSides, marksOf } from "../utils/marks";
import { hintPicture, outlineOf, stepPlace } from "./picture";

/** Both pictures of the step of a technique at a place in the golden file. */
function picturesFor(technique: Parameters<typeof wireSteps>[0], at = 0) {
  const { hint, puzzle, board } = wireSteps(technique)[at];
  return {
    place: stepPlace(hint.reason, puzzle),
    full: hintPicture(hint, puzzle, board),
  };
}

describe("every hint of the golden file", () => {
  const steps = WIRE.flatMap(({ hint, ...given }) =>
    hint.kind === "step" ? [{ ...given, hint }] : [],
  );

  it("offers the marks of a step as ghosts, but for a what-if", () => {
    for (const { hint, puzzle, board } of steps) {
      const { ghosts = [] } = hintPicture(hint, puzzle, board);
      const { reason, marks, technique } = hint;
      if (reason.kind !== "what-if") {
        expect(
          ghosts.map(({ side, mark }) => [side, mark]),
          technique,
        ).toEqual(marks);
        for (const { label, trial } of ghosts) {
          expect([label, trial], technique).toEqual([undefined, undefined]);
        }
        continue;
      }
      expect(ghosts.every(({ trial }) => trial === true)).toBe(true);
      const [assumed, ...rest] = ghosts;
      expect(assumed).toEqual({
        side: marks[0][0],
        mark: marks[0][1] === "line" ? "cross" : "line",
        label: "?",
        trial: true,
      });
      expect(rest).toEqual(
        reason.rounds.flatMap((round, i) =>
          round.map(({ side, mark }) => ({
            side,
            mark,
            label: `${i + 1}`,
            trial: true,
          })),
        ),
      );
    }
  });

  it("lights up a place first, and gives no mark away there but what is assumed", () => {
    for (const { hint, puzzle } of steps) {
      const { ghosts, gaps, ...place } = stepPlace(hint.reason, puzzle);
      const { reason, marks } = hint;
      if (reason.kind === "what-if") {
        const { side, assumed: mark } = reason;
        expect(ghosts).toEqual([{ side, mark, label: "?", trial: true }]);
        expect(marks[0][1]).not.toBe(mark);
      } else {
        expect(ghosts, hint.technique).toBeUndefined();
      }
      expect(gaps, hint.technique).toBeUndefined();
      const { cells = [], chain = [], lines = [], spots = [] } = place;
      const lit = [...cells, ...chain, ...lines, ...spots];
      expect(lit.length, hint.technique).toBeGreaterThan(0);
    }
  });

  it("lights up in red where a what-if breaks a rule, and nothing of another hint", () => {
    for (const { hint, puzzle, board } of steps) {
      const { reason, technique } = hint;
      const { broken } = hintPicture(hint, puzzle, board);
      expect(broken, technique).toBe(
        reason.kind === "what-if" ? true : undefined,
      );
      expect(stepPlace(reason, puzzle).broken, technique).toBeUndefined();
    }
  });

  it("lights up nothing that the board does not have", () => {
    for (const { hint, puzzle, board } of WIRE) {
      const grid = new Grid(puzzle.n);
      const picture = hintPicture(hint, puzzle, board);
      const { cells = [], framed = [], chain = [] } = picture;
      for (const cell of cells) expect(isBlack(puzzle, cell)).toBe(false);
      for (const cell of [...framed, ...chain]) {
        expect(cell).toBeLessThan(grid.nCells);
      }
      chain.slice(1).forEach((cell, i) => {
        expect(grid.sideBetween(chain[i], cell)).not.toBeNull();
      });
      // A ghost is on a side that has no mark yet.
      const marked = new Set([...board.lines, ...board.crosses]);
      for (const { side } of picture.ghosts ?? []) {
        expect(marked.has(side), `side ${side}`).toBe(false);
      }
    }
  });
});

describe("the picture of", () => {
  it.each([
    ["full-cell", 1],
    ["two-open-sides", 0],
  ] as const)("%s is the cell", (technique, cell) => {
    const { place, full } = picturesFor(technique);
    expect(place).toEqual({ cells: [cell] });
    expect(full).toMatchObject({ cells: [cell] });
  });

  it("no-early-loop is the chain", () => {
    const { place, full } = picturesFor("no-early-loop");
    expect(place).toEqual({ chain: [5, 0, 1, 6] });
    expect(full).toEqual({ ...place, ghosts: [{ side: 4, mark: "cross" }] });
  });

  it("line-count is the grid line", () => {
    const { place, full } = picturesFor("line-count");
    expect(place).toEqual({ lines: [{ vertical: false, index: 4 }] });
    expect(full).toMatchObject(place);
  });

  it("row-count is the row without its black cell, between two grid lines", () => {
    const { place, full } = picturesFor("row-count");
    expect(place).toEqual({
      cells: [10, 11, 13, 14],
      lines: [
        { vertical: false, index: 2 },
        { vertical: false, index: 3 },
      ],
    });
    expect(full).toMatchObject(place);
  });

  it("row-count of a column is the column, and leaves the frame out", () => {
    expect(picturesFor("row-count", 1).place).toEqual({
      cells: [2, 8, 14, 20, 26, 32],
      lines: [
        { vertical: true, index: 2 },
        { vertical: true, index: 3 },
      ],
    });
    expect(picturesFor("row-count", 2).place).toEqual({
      cells: [0, 1, 2, 3],
      lines: [{ vertical: false, index: 1 }],
    });
  });

  it("ways-through is the cell, and then the chain round it", () => {
    const { place, full } = picturesFor("ways-through");
    expect(place).toEqual({ cells: [7] });
    expect(full).toMatchObject({ cells: [7], chain: [1, 0, 6] });
  });

  it("two-ways-in is the part, and then its outline with two gaps", () => {
    const { place, full } = picturesFor("two-ways-in");
    const part = [0, 1, 2, 5, 6, 7];
    expect(place).toEqual({ cells: part });
    expect(full).toMatchObject({ cells: part, framed: part, gaps: [2, 25] });
  });

  it("line-colours is the half by its colours, and then the places of one", () => {
    // Right of the line between the columns 3 and 4, without the black cell 18.
    const { place, full } = picturesFor("line-colours");
    expect(place).toEqual({
      cells: [3, 4, 8, 9, 13, 14, 19, 23, 24],
      byColour: true,
      lines: [{ vertical: true, index: 3 }],
    });
    // Its dark cells at the line are 8 and 18. The second one is black, and the
    // place of the first one has the ghost.
    expect(full).toMatchObject({ ...place, sides: [], crossings: [] });
    expect(full.ghosts).toEqual([{ side: 6, mark: "cross" }]);
    // Above a line, with a place that has its line already.
    const above = picturesFor("line-colours", 1);
    expect(above.place.cells).toEqual([5, 6, 7, 8, 9]);
    expect(above.full.crossings).toEqual([25, 29]);
    expect(above.full.sides).toEqual([]);
  });

  it("line-colours tells the places with a line from the open ones, and leaves out those that are crossed out or closed", () => {
    const puzzle = puzzleOf(4, { walls: [5] });
    const hint: Hint = {
      kind: "step",
      technique: "line-colours",
      marks: [[2, "line"]],
      reason: {
        kind: "line-colours",
        line: { vertical: true, index: 3 },
        count: 2,
        half: "after",
        dark: 2,
        light: 2,
        colour: "dark",
        need: 1,
        drawn: 0,
        open: 1,
        case: "needs-all",
      },
    };
    const places = (lines: number[], crosses: number[]) => {
      const picture = hintPicture(hint, puzzle, { lines, crosses });
      return { sides: picture.sides, crossings: picture.crossings };
    };
    // The dark cells of the last column are 7 and 15, behind the wall 5 and
    // the side 11.
    expect(places([], [])).toEqual({ sides: [11], crossings: [] });
    expect(places([11], [])).toEqual({ sides: [], crossings: [11] });
    expect(places([], [11])).toEqual({ sides: [], crossings: [] });
  });

  it("area-colours is the area by its colours, with a frame", () => {
    const { place, full } = picturesFor("area-colours");
    const cells = [1, 2, 7, 8];
    expect(place).toEqual({ cells, framed: cells, byColour: true });
    expect(full).toMatchObject(place);
    const part = [3, 4, 5, 9, 10, 11, 16, 17];
    expect(picturesFor("area-colours", 1).place.framed).toEqual(part);
  });

  it("area-colours has the lines that leave the area, at cells of both colours", () => {
    // The left half of the first two rows, with a black cell on each side of
    // its edge.
    const puzzle = puzzleOf(4, { black: [5, 8] });
    const grid = new Grid(4);
    const out = [grid.vSide(0, 1), grid.hSide(1, 0)];
    const inner = grid.hSide(0, 0);
    const beyond = grid.vSide(1, 2);
    const crossings = { need: 1, drawn: 1, open: 1, case: "reached" } as const;
    const hint: Hint = {
      kind: "step",
      technique: "area-colours",
      marks: [[grid.vSide(2, 2), "cross"]],
      reason: {
        kind: "area-colours",
        area: { rectangle: { top: 0, left: 0, bottom: 1, right: 1 } },
        dark: 1,
        light: 2,
        at_dark: crossings,
        at_light: crossings,
      },
    };
    const lit = (lines: number[], crosses: number[] = [], on = puzzle) =>
      hintPicture(hint, on, { lines, crosses }).crossings;
    const open = puzzleOf(4);
    expect(lit([inner, beyond, ...out], [], open)).toEqual(out);
    expect(lit([out[0]], [out[1]], open)).toEqual([out[0]]);
    expect(lit([], [], open)).toEqual([]);
    // Nothing goes into the black cell under the area.
    expect(lit([inner, ...out])).toEqual([out[0]]);
    // The ones of the golden file, which counts them.
    for (const { hint, puzzle, board } of wireSteps("area-colours")) {
      const { reason } = hint;
      if (reason.kind !== "area-colours") throw hint;
      expect(hintPicture(hint, puzzle, board).crossings).toHaveLength(
        reason.at_dark.drawn + reason.at_light.drawn,
      );
      expect(stepPlace(reason, puzzle).crossings).toBeUndefined();
    }
  });

  it("area-colours has the black cells inside its frame, but gives them no tint", () => {
    const area = { rectangle: { top: 1, left: 0, bottom: 2, right: 1 } };
    const crossings = { need: 1, drawn: 0, open: 1, case: null };
    const reason = {
      kind: "area-colours",
      area,
      dark: 1,
      light: 2,
      at_dark: crossings,
      at_light: crossings,
    } as const;
    expect(stepPlace(reason, puzzleOf(4, { black: [5] }))).toEqual({
      cells: [4, 8, 9],
      framed: [4, 5, 8, 9],
      byColour: true,
    });
  });

  it("a what-if is its side, and then also where the rule is broken", () => {
    expect(picturesFor("what-if").place).toEqual({
      spots: [16],
      ghosts: [{ side: 16, mark: "cross", label: "?", trial: true }],
    });
    const broken = [0, 1, 2, 3].map((at) => {
      const { place, full } = picturesFor("what-if", at);
      const { ghosts, spots, ...rest } = full;
      expect(ghosts!.length).toBeGreaterThan(1);
      // The mark with the "?" was there first, on the side that is still lit.
      expect(ghosts!.slice(0, 1)).toEqual(place.ghosts);
      expect(spots).toEqual([ghosts![0].side]);
      expect(spots).toEqual(place.spots);
      return rest;
    });
    expect(broken).toEqual([
      { broken: true, chain: [11, 12, 19, 26, 25, 18, 11] },
      { broken: true, cells: [22], framed: [22] },
      {
        broken: true,
        lines: [{ vertical: true, index: 5 }],
        crossings: [4, 29],
      },
      { broken: true, cells: [15], framed: [15] },
    ]);
  });

  it("a revealed mark is that mark, and mistakes have none", () => {
    const of = (kind: Hint["kind"]) => {
      const { hint, puzzle, board } = WIRE.find((w) => w.hint.kind === kind)!;
      return hintPicture(hint, puzzle, board);
    };
    expect(of("reveal")).toEqual({ ghosts: [{ side: 5, mark: "line" }] });
    expect(of("mistakes")).toEqual({});
    expect(of("solved")).toEqual({});
  });
});

describe("the numbers of a conflict", () => {
  const whatIfs = [...wireSteps("what-if"), ...wireSteps("deep-what-if")];

  it("are those of the board with the marks that the picture shows", () => {
    const seen = whatIfs.map(({ hint, puzzle, board }) => {
      const { reason } = hint;
      if (reason.kind !== "what-if") throw hint;
      const { conflict } = reason;
      const grid = new Grid(puzzle.n);
      const marks: (string | undefined)[] = [...marksOf(puzzle, board)];
      closedSides(puzzle).forEach((closed, side) => {
        if (closed) marks[side] = "closed";
      });
      const { ghosts = [], crossings = [] } = hintPicture(hint, puzzle, board);
      for (const { side, mark } of ghosts) {
        expect(marks[side], `side ${side}`).toBe("unknown");
        marks[side] = mark;
      }
      const among = (sides: (number | null)[], mark: string) =>
        sides.filter((side) => side !== null && marks[side] === mark).length;
      const counted = ((): Conflict => {
        switch (conflict.kind) {
          case "too-many-lines":
          case "too-few-sides": {
            const { kind, cell } = conflict;
            const around = DIRS.map((d) => grid.cellSide(cell, d));
            const lines = among(around, "line");
            const left = lines + among(around, "unknown");
            if (kind === "too-many-lines") {
              expect(lines).toBeGreaterThan(2);
              return { kind, cell, lines };
            }
            expect(left).toBeLessThan(2);
            return { kind, cell, left };
          }
          case "count-exceeded":
          case "count-out-of-reach": {
            const { kind, line } = conflict;
            const count = countOf(puzzle, line)!;
            const drawn = among(grid.lineSides(line), "line");
            // Each of them can be seen: it is a trial, or has a halo.
            const tried = ghosts.filter(
              ({ side, mark }) =>
                mark === "line" && grid.lineSides(line).includes(side),
            );
            expect(crossings).toEqual(
              board.lines.filter((side) => grid.lineSides(line).includes(side)),
            );
            expect(crossings.length + tried.length).toBe(drawn);
            const open = among(grid.lineSides(line), "unknown");
            if (kind === "count-exceeded") {
              expect(drawn).toBeGreaterThan(count);
              return { kind, line, count, drawn };
            }
            expect(drawn + open).toBeLessThan(count);
            return { kind, line, count, drawn, open };
          }
          case "early-loop": {
            const { kind, cells } = conflict;
            const sides = cells.map((cell, i) =>
              grid.sideBetween(cell, cells[(i + 1) % cells.length])!,
            );
            expect(among(sides, "line")).toBe(cells.length);
            const nOpen = grid.nCells - puzzle.black.length;
            expect(new Set(cells).size).toBeLessThan(nOpen);
            return { kind, cells: [...new Set(cells)] };
          }
        }
      })();
      expect(conflict).toEqual(counted);
      return conflict.kind;
    });
    expect([...new Set(seen)].sort()).toEqual([
      "count-exceeded",
      "count-out-of-reach",
      "early-loop",
      "too-few-sides",
      "too-many-lines",
    ]);
  });
});

describe("the outline of cells", () => {
  const grid = new Grid(3);
  const pieces = (...args: Parameters<typeof outlineOf>) =>
    outlineOf(...args)
      .map(([from, to]) => [from, to].sort((a, b) => a - b).join("-"))
      .sort();

  it("goes round all of them, along the frame too", () => {
    // Two cells of the top row: the points are 0 to 3, and 4 to 7 below them.
    expect(pieces(grid, [0, 1])).toEqual(
      ["0-1", "1-2", "0-4", "2-6", "4-5", "5-6"].sort(),
    );
  });

  it("is open at the gaps", () => {
    // Below the first cell, and right of the second one.
    const gaps = [grid.hSide(0, 0), grid.vSide(0, 1)];
    expect(pieces(grid, [0, 1], gaps)).toEqual(
      ["0-1", "1-2", "0-4", "5-6"].sort(),
    );
  });
});
