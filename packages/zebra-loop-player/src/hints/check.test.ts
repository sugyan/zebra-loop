import { describe, expect, it } from "vitest";
import type { Hint, Reason } from "../engine/hint";
import { WIRE_HINTS } from "../engine/wire.generated";
import { Grid } from "../grid";
import { WIRE, comb4, walled4 } from "../test-boards";
import type { Board, Puzzle, Solution } from "../types";
import { isHint } from "./check";

const GIVEN = WIRE_HINTS.map((call, i) => ({
  ...WIRE[i],
  solution: structuredClone(call.arguments.solution) as unknown as Solution,
  name: "technique" in call.hint ? call.hint.technique : call.hint.kind,
}));

/** The paths to every value in a hint, those of lists and objects included. */
function pathsIn(value: unknown, path: string[] = []): string[][] {
  if (typeof value !== "object" || value === null) return [path];
  return [
    ...(path.length > 0 ? [path] : []),
    ...Object.entries(value).flatMap(([key, inner]) =>
      pathsIn(inner, [...path, key]),
    ),
  ];
}

/** A copy of a hint with another value at a path. */
function withValue(hint: Hint, path: string[], value: unknown): unknown {
  const copy = structuredClone(hint) as unknown as Record<string, unknown>;
  let at = copy;
  for (const key of path.slice(0, -1)) at = at[key] as typeof at;
  at[path.at(-1)!] = value;
  return copy;
}

describe.each(GIVEN)(
  "a hint of the golden file: $name",
  ({ hint, puzzle, solution, board }) => {
    it("is one", () => {
      expect(isHint(hint, puzzle, solution, board)).toBe(true);
    });

    it("is none with any part of it missing or odd", () => {
      const paths = pathsIn(hint);
      for (const path of paths) {
        for (const odd of [undefined, null, -1, 0.5, 1000, "other", []]) {
          // These two can be empty: colours that decide nothing, and an
          // assumption that breaks a rule at once.
          const [last] = path.slice(-1);
          if (odd === null && /^at_/.test(path.at(-2)!) && last === "case") {
            continue;
          }
          if (Array.isArray(odd) && last === "rounds") continue;
          expect(
            isHint(withValue(hint, path, odd), puzzle, solution, board),
            `${path.join(".")}: ${JSON.stringify(odd)}`,
          ).toBe(false);
        }
      }
    });
  },
);

describe("what is no hint", () => {
  it.each([
    [undefined],
    [null],
    ["hello"],
    [5],
    [[]],
    [{}],
    [{ kind: "joke" }],
  ])("is %j", (answer) => {
    const { puzzle, solution } = comb4;
    const board = { lines: [], crosses: [] };
    expect(isHint(answer, puzzle, solution, board)).toBe(false);
  });
});

/*
 * One thing after another is wrong about a hint for a board with a wall, two
 * black cells and a line, on which every place and every mark is possible.
 */
describe("a hint for another board", () => {
  const { solution } = walled4;
  const puzzle: Puzzle = {
    ...walled4.puzzle,
    vertical: [2, null, 2],
    horizontal: [null, 2, null],
  };
  const grid = new Grid(4);
  const [top, left] = [grid.vSide(0, 0), grid.hSide(0, 0)];
  const wrongLine = grid.vSide(2, 2);
  const empty: Board = { lines: [], crosses: [] };
  const vertical = (index: number) => ({ vertical: true, index });

  const passes = (hint: Hint, board = empty, on = puzzle) =>
    isHint(hint, on, solution, board);
  const step = (
    reason: Reason,
    marks: Extract<Hint, { kind: "step" }>["marks"],
  ) => ({ kind: "step", technique: reason.kind, marks, reason }) as const;
  const corner = step({ kind: "two-open-sides", cell: 0 }, [
    [top, "line"],
    [left, "line"],
  ]);

  it("is one as long as all of it fits", () => {
    expect(passes(corner)).toBe(true);
    expect(passes({ kind: "reveal", side: top, mark: "line" })).toBe(true);
  });

  it("offers a mark that the solution does not have", () => {
    expect(passes({ ...corner, marks: [[top, "cross"]] })).toBe(false);
    expect(passes({ ...corner, marks: [...corner.marks, [3, "line"]] })).toBe(
      false,
    );
    expect(passes({ kind: "reveal", side: wrongLine, mark: "line" })).toBe(
      false,
    );
  });

  it("offers a mark for a side that has one, or that takes none", () => {
    expect(passes(corner, { lines: [top], crosses: [] })).toBe(false);
    expect(passes(corner, { lines: [], crosses: [left] })).toBe(false);
    // A side with a wall, and one between two black cells.
    for (const side of [puzzle.walls[0], grid.sideBetween(5, 6)!]) {
      expect(passes({ kind: "reveal", side, mark: "cross" })).toBe(false);
    }
  });

  it("offers nothing", () => {
    expect(passes({ ...corner, marks: [] })).toBe(false);
    expect(passes({ kind: "mistakes", sides: [] })).toBe(false);
  });

  it("has the reason of another technique", () => {
    expect(passes({ ...corner, technique: "full-cell" })).toBe(false);
    expect(passes({ ...corner, technique: "deep-what-if" })).toBe(false);
  });

  it("joins a part to the rest by more than two sides, or by one", () => {
    const joined = (...sides: number[]) =>
      passes(
        step(
          {
            kind: "two-ways-in",
            sides: sides as unknown as [number, number],
            part: [0],
          },
          corner.marks,
        ),
      );
    expect(joined(top, left)).toBe(true);
    expect(joined(top)).toBe(false);
    expect(joined(top, left, wrongLine)).toBe(false);
  });

  it("is about a black cell", () => {
    expect(
      passes({ ...corner, reason: { ...corner.reason, cell: 5 } } as Hint),
    ).toBe(false);
  });

  it("has another number at a grid line than the puzzle, or one where that has none", () => {
    const count = (index: number, count: number) =>
      step(
        {
          kind: "line-count",
          line: vertical(index),
          count,
          drawn: 0,
          open: 2,
          case: "needs-all",
        },
        [[top, "line"]],
      );
    expect(passes(count(1, 2))).toBe(true);
    expect(passes(count(1, 4))).toBe(false);
    expect(passes(count(2, 2))).toBe(false);
  });

  it("has the frame beside a row that is not there, or a number at the frame", () => {
    const row = (
      index: number,
      before: number | "frame",
      after: number | "frame",
    ) =>
      step(
        {
          kind: "row-count",
          column: false,
          index,
          cells: 4,
          before,
          after,
          joins: 3,
          drawn: 0,
          open: 3,
          case: "needs-all",
        },
        [[top, "line"]],
      );
    expect(passes(row(0, "frame", 2))).toBe(true);
    expect(passes(row(3, 2, "frame"))).toBe(true);
    expect(passes(row(1, 2, 2))).toBe(true);
    // The grid line under the first row has no number, so any will do there:
    // it is then that of the lines across it. The one under the second has a 2.
    expect(passes(row(1, 4, 2))).toBe(true);
    for (const [index, before, after] of [
      [0, 0, 2],
      [0, "frame", "frame"],
      [1, "frame", 2],
      [2, 2, "frame"],
      [3, 2, 0],
      [1, 2, 4],
      [2, 4, 2],
    ] as const) {
      expect(passes(row(index, before, after)), `row ${index}`).toBe(false);
    }
  });

  it("has an area of two forms, or one whose edges are the wrong way round", () => {
    const at = { need: 1, drawn: 0, open: 1, case: null };
    const area = (area: object) =>
      step(
        {
          kind: "area-colours",
          area,
          dark: 1,
          light: 1,
          at_dark: { ...at, case: "needs-all" },
          at_light: at,
        } as unknown as Reason,
        [[top, "line"]],
      );
    const rectangle = { top: 0, left: 0, bottom: 1, right: 1 };
    // The black cell 5 is in the rectangle.
    expect(passes(area({ rectangle }))).toBe(true);
    expect(passes(area({ cells: [0, 1, 4] }))).toBe(true);
    expect(passes(area({ cells: [0, 1, 5] }))).toBe(false);
    expect(passes(area({ rectangle, cells: [0, 1] }))).toBe(false);
    expect(passes(area({ rectangle: { ...rectangle, top: 2 } }))).toBe(false);
    expect(passes(area({ rectangle: { ...rectangle, left: 2 } }))).toBe(false);
  });

  it("has colours that decide nothing, or a side where none is open", () => {
    const colours = (dark: object, light: object) =>
      passes(
        step(
          {
            kind: "area-colours",
            area: { cells: [0, 1, 4] },
            dark: 1,
            light: 2,
            at_dark: { need: 1, drawn: 0, open: 1, case: null, ...dark },
            at_light: { need: 1, drawn: 1, open: 1, case: null, ...light },
          } as unknown as Reason,
          [[top, "line"]],
        ),
      );
    expect(colours({ case: "needs-all" }, {})).toBe(true);
    expect(colours({}, { case: "reached" })).toBe(true);
    expect(colours({}, {})).toBe(false);
    expect(colours({ case: "needs-all", open: 0 }, {})).toBe(false);
    expect(colours({ case: "needs-all" }, { case: "reached", open: 0 })).toBe(
      false,
    );
  });

  it("offers a mark twice, or on another side than its reason decides", () => {
    expect(
      passes({ ...corner, marks: [...corner.marks, corner.marks[0]] }),
    ).toBe(false);
    const whatIf = (marks: Extract<Hint, { kind: "step" }>["marks"]) =>
      passes(
        step(
          {
            kind: "what-if",
            side: top,
            assumed: "cross",
            rounds: [],
            conflict: { kind: "too-few-sides", cell: 0, left: 1 },
          },
          marks,
        ),
      );
    expect(whatIf([[top, "line"]])).toBe(true);
    expect(whatIf([[left, "line"]])).toBe(false);
    expect(
      whatIf([
        [top, "line"],
        [left, "line"],
      ]),
    ).toBe(false);
    // The golden file has one of each kind that names its side.
    for (const kind of ["no-early-loop", "ways-through", "what-if"]) {
      const given = GIVEN.find(({ name }) => name === kind)!;
      const { hint, puzzle, solution, board } = given;
      if (hint.kind !== "step" || !("side" in hint.reason)) throw hint;
      expect(hint.marks.map(([side]) => side)).toEqual([hint.reason.side]);
      const other = new Grid(puzzle.n).nSides - 1 - hint.reason.side;
      const moved = { ...hint, reason: { ...hint.reason, side: other } };
      expect(isHint(moved, puzzle, solution, board), kind).toBe(false);
    }
  });

  it("refutes the mark of the solution", () => {
    const whatIf = (assumed: "line" | "cross") =>
      step(
        {
          kind: "what-if",
          side: top,
          assumed,
          rounds: [],
          conflict: { kind: "too-few-sides", cell: 0, left: 1 },
        },
        [[top, "line"]],
      );
    expect(passes(whatIf("cross"))).toBe(true);
    expect(passes(whatIf("line"))).toBe(false);
  });

  it("has a round without a side", () => {
    const given = GIVEN.find(({ name }) => name === "what-if")!;
    const { hint, puzzle, solution, board } = given;
    if (hint.kind !== "step" || hint.reason.kind !== "what-if") throw hint;
    const rounds = [...hint.reason.rounds, []];
    const longer = { ...hint, reason: { ...hint.reason, rounds } };
    expect(isHint(longer, puzzle, solution, board)).toBe(false);
  });

  it("calls a mark a mistake that is none, or a side without a mark", () => {
    const board = { lines: [top, wrongLine], crosses: [left, 1000] };
    const mistakes = (...sides: number[]) =>
      passes({ kind: "mistakes", sides }, board);
    expect(mistakes(left, wrongLine)).toBe(true);
    expect(mistakes(left, top)).toBe(false);
    expect(mistakes(left, 3)).toBe(false);
    expect(mistakes(left, left + 1)).toBe(false);
  });

  it("calls a board solved that is not", () => {
    const { lines } = solution;
    expect(passes({ kind: "solved" }, { lines, crosses: [] })).toBe(true);
    for (const some of [[], lines.slice(1), [...lines, wrongLine]]) {
      expect(passes({ kind: "solved" }, { lines: some, crosses: [] })).toBe(
        false,
      );
    }
  });
});
