import { describe, expect, it } from "vitest";
import { MAX_SEED } from "../utils/seed";
import { defaultMessages } from "./en";
import type { Messages } from "./types";

type Text = string | readonly string[];

/**
 * What every function among some texts is called with, one list of facts for
 * each call. A function that is missing here does not pass the type check.
 */
type Calls<T> = {
  [
    K in keyof T as T[K] extends Text | Readonly<Record<string, Text>>
      ? never
      : K
  ]: T[K] extends (...facts: infer Facts) => string
    ? readonly Facts[]
    : Calls<T[K]>;
};

const ONE_OR_TWO: [number][] = [[1], [2]];
const NAME: [string][] = [["NAME"]];
const BOTH: [number, number][] = [
  [1, 2],
  [2, 1],
];
const NEEDS = { drawn: 0, open: 2, case: "needs-all" } as const;
const REACHED = { drawn: 1, open: 1, case: "reached" } as const;

const CALLS: Calls<Messages> = {
  board: ONE_OR_TWO,
  seedOf: NAME,
  lastSeed: NAME,
  notExact: [["NAME", "OTHER"]],
  used: ONE_OR_TWO,
  checkSome: [[1, 0], [0, 1], ...BOTH],
  splitLead: NAME,
  splitKind: [
    [true, true],
    [true, false],
    [false, true],
    [false, false],
  ],
  ruleCrowded: ONE_OR_TWO,
  ruleNumberOver: ONE_OR_TWO,
  ruleNumberShort: ONE_OR_TWO,
  aboutTechnique: NAME,
  speech: {
    countBetweenColumns: BOTH,
    countBetweenRows: BOTH,
    cell: BOTH,
    lines: [
      [1, "NAME"],
      [2, "NAME"],
    ],
    crosses: [
      [1, "NAME"],
      [2, "NAME"],
    ],
    walls: [
      [1, "NAME"],
      [2, "NAME"],
    ],
    blackCells: [
      [1, "NAME"],
      [2, "NAME"],
    ],
    edges: [
      [1, "NAME"],
      [2, "NAME"],
    ],
    lineDrawn: NAME,
    lineErased: NAME,
    crossSet: NAME,
    crossErased: NAME,
    noCell: NAME,
    wallInTheWay: NAME,
    blackInTheWay: NAME,
  },
  hints: {
    cell: BOTH,
    sideInRow: BOTH,
    sideInColumn: BOTH,
    lineBetweenColumns: ONE_OR_TWO,
    lineBetweenRows: ONE_OR_TWO,
    lineWithCountAt: [
      [true, 4, 1],
      [false, 4, 1],
    ],
    row: [
      [true, 1],
      [false, 1],
    ],
    rectangle: [
      [1, 2, 3, 4],
      [1, 1, 3, 3],
    ],
    part: ONE_OR_TWO,
    pointers: {
      cell: NAME,
      chain: [["NAME", "OTHER"]],
      line: NAME,
      row: [
        ["NAME", false, ["above", "below"]],
        ["NAME", true, ["left"]],
      ],
      waysThrough: NAME,
      part: ONE_OR_TWO,
      half: [
        ["NAME", "above"],
        ["NAME", "below"],
        ["NAME", "left"],
        ["NAME", "right"],
      ],
      area: NAME,
      side: [
        ["NAME", "line", true],
        ["NAME", "cross", false],
      ],
    },
    fullCell: [
      ["NAME", 1],
      ["NAME", 2],
    ],
    twoOpenSides: [
      ["NAME", [], 2],
      ["NAME", ["frame", "wall", "black", "cross"], 1],
    ],
    noEarlyLoop: [["NAME", 4, 20]],
    lineCount: [
      ["NAME", 2, NEEDS],
      ["NAME", 1, REACHED],
    ],
    rowCount: [
      [
        {
          row: "NAME",
          column: false,
          cells: 6,
          black: true,
          crossed: [
            ["above", null],
            ["below", 2],
          ],
          joins: 5,
          ...NEEDS,
        },
      ],
      [
        {
          row: "NAME",
          column: true,
          cells: 6,
          black: false,
          crossed: [
            ["left", 4],
            ["right", 0],
          ],
          joins: 4,
          ...REACHED,
        },
      ],
    ],
    waysThrough: [["NAME", 4, 20]],
    twoWaysIn: [
      [6, 18, 2],
      [6, 18, 1],
    ],
    lineColours: [
      [
        {
          line: "NAME",
          count: 2,
          half: "left",
          dark: 4,
          light: 5,
          black: true,
          colour: "light",
          need: 2,
          ...NEEDS,
        },
      ],
      [
        {
          line: "NAME",
          count: 2,
          half: "above",
          dark: 4,
          light: 4,
          black: false,
          colour: "dark",
          need: 1,
          ...REACHED,
        },
      ],
    ],
    areaColours: [
      [
        "NAME",
        { dark: 4, light: 4, black: true },
        {
          dark: { need: 2, drawn: 1, open: 1, case: "needs-all" },
          light: { need: 2, drawn: 2, open: 0, case: null },
        },
      ],
    ],
    whatIf: [
      [
        "NAME",
        "line",
        [
          [{ technique: "full-cell", lines: 0, crosses: 2 }],
          [
            {
              technique: "line-count",
              lines: 1,
              crosses: 0,
              line: "LINE",
              place: "PLACE",
            },
          ],
        ],
        { kind: "too-many-lines", cell: "CELL", lines: 3 },
      ],
      ["NAME", "cross", [], { kind: "too-few-sides", cell: "CELL", left: 0 }],
      ["NAME", "cross", [], { kind: "too-few-sides", cell: "CELL", left: 1 }],
      [
        "NAME",
        "line",
        [],
        { kind: "count-exceeded", line: "LINE", drawn: 3, before: 1 },
      ],
      [
        "NAME",
        "cross",
        [],
        { kind: "count-out-of-reach", line: "LINE", drawn: 1, open: 0 },
      ],
      ["NAME", "line", [], { kind: "early-loop", cells: 4, missed: 20 }],
    ],
    mistakes: [[1, 0], [0, 1], ...BOTH],
    reveal: [
      ["NAME", "line"],
      ["NAME", "cross"],
    ],
  },
};

/** Every text by the path of its key, those of the functions for each call. */
function textsOf(value: unknown, calls: unknown, path: string[]): unknown[][] {
  const key = path.join(".");
  if (typeof value === "function") {
    return (calls as unknown[][]).map((facts) => [
      `${key}(${JSON.stringify(facts)})`,
      value(...facts),
    ]);
  }
  if (typeof value !== "object" || value === null) return [[key, value]];
  return Object.entries(value).flatMap(([name, inner]) =>
    textsOf(inner, (calls as Record<string, unknown>)?.[name], [...path, name]),
  );
}

describe("the texts", () => {
  const texts = textsOf(defaultMessages, CALLS, []);

  it("are all there, and every function gives one for its facts", () => {
    expect(texts.length).toBeGreaterThan(200);
    for (const [key, text] of texts) {
      expect(text, `${key}`).toBeTypeOf("string");
      expect(text, `${key}`).not.toBe("");
      expect(text, `${key}`).not.toMatch(/undefined|null|NaN|\[object/);
    }
  });

  it("have the names that a function gets", () => {
    for (const [key, text] of texts) {
      for (const name of `${key}`.match(/\b[A-Z]{4,}\b/g) ?? []) {
        // One text writes a name small.
        expect(`${text}`.toUpperCase(), `${key}`).toContain(name);
      }
    }
  });

  it("name the largest seed that the form takes", () => {
    expect(defaultMessages.seedInvalid).toContain(` ${MAX_SEED}`);
  });
});
