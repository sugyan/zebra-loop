import { describe, expect, it } from "vitest";
import { tutorial6 } from "../fixtures";
import { DIRS, Grid, type Dir } from "../grid";
import { defaultMessages } from "../messages/en";
import { puzzleOf, walled4 } from "../test-boards";
import {
  JOINED,
  fixedIn,
  keysIn,
  keysMissing,
  markedMessages,
} from "../test-messages";
import type { Board } from "../types";
import { marksOf } from "./marks";
import { cellText, countsText, spokenText, type KeyOutcome } from "./speech";

const open6 = puzzleOf(6);
const six = new Grid(6);
const four = new Grid(4);

/** What is said about a cell. */
function said(
  puzzle = open6,
  cell: number,
  board: Partial<Board> = {},
  messages = defaultMessages,
) {
  const marks = marksOf(puzzle, { lines: [], crosses: [], ...board });
  return cellText(puzzle, marks, cell, messages);
}

describe("what a cell holds", () => {
  const cell = six.cell(2, 4);
  const side = (d: Dir) => six.cellSide(cell, d)!;

  it("is its lines and crosses by their directions", () => {
    expect(
      said(open6, cell, {
        lines: [side("N"), side("E")],
        crosses: [side("W")],
      }),
    ).toBe("Row 3, column 5. Lines up and right. Cross left.");
    expect(
      said(open6, cell, {
        lines: [side("S")],
        crosses: [side("N"), side("W")],
      }),
    ).toBe("Row 3, column 5. Line down. Crosses up and left.");
    expect(
      said(open6, cell, { lines: [side("W"), side("S"), side("N")] }),
    ).toBe("Row 3, column 5. Lines up, down and left.");
    expect(said(open6, cell)).toBe("Row 3, column 5.");
  });

  it("has the edge of the board where it ends", () => {
    expect(said(open6, 0)).toBe(
      "Row 1, column 1. Edge of the board up and left.",
    );
    expect(said(open6, six.cell(5, 3))).toBe(
      "Row 6, column 4. Edge of the board down.",
    );
  });

  it("has the walls and the black cells beside it, and is one itself", () => {
    const { puzzle } = walled4;
    expect(said(puzzle, four.cell(2, 1))).toBe(
      "Row 3, column 2. Wall left. Black cell up.",
    );
    expect(said(puzzle, four.cell(1, 1))).toBe("Row 2, column 2. Black cell.");
    // A wall that a black cell makes needless is still seen, and said once.
    const walls = [four.vSide(1, 0), four.hSide(0, 0)];
    expect(said(puzzleOf(4, { black: [5, 8], walls }), 4)).toBe(
      "Row 2, column 1. Walls up and right. Black cell down. Edge of the board left.",
    );
    expect(said(puzzleOf(4, { black: [1, 4] }), 0)).toBe(
      "Row 1, column 1. Black cells right and down. Edge of the board up and left.",
    );
  });
});

describe("what is said after a key", () => {
  it.each<[KeyOutcome, string]>([
    [{ kind: "none" }, ""],
    [{ kind: "lineDrawn", d: "E" }, "Line drawn right. "],
    [{ kind: "lineErased", d: "N" }, "Line erased up. "],
    [{ kind: "crossSet", d: "W" }, "Cross set left. "],
    [{ kind: "crossErased", d: "S" }, "Cross erased down. "],
    [{ kind: "noCell", d: "N" }, "No cell up. "],
    [{ kind: "wallInTheWay", d: "E" }, "Not possible: wall right. "],
    [{ kind: "blackInTheWay", d: "S" }, "Not possible: black cell down. "],
    [{ kind: "inBlackCell" }, "Not possible: this is a black cell. "],
    [{ kind: "crossWaits" }, "Cross: choose a side with an arrow key. "],
    [{ kind: "crossCancelled" }, "Cross cancelled. "],
    [{ kind: "splitWaits" }, "Split: choose a grid line with an arrow key. "],
    [{ kind: "splitCancelled" }, "Split cancelled. "],
    [
      { kind: "noSplit" },
      "The grid line there has no number that can be split. ",
    ],
    [{ kind: "splitEnded" }, "Split closed. "],
    [{ kind: "undone" }, "Undone. "],
    [{ kind: "redone" }, "Redone. "],
    [{ kind: "solved" }, "Solved! "],
  ])("leads with what the key did: %j", (outcome, lead) => {
    const marks = marksOf(open6, { lines: [], crosses: [] });
    const cell = six.cell(1, 2);
    expect(spokenText(open6, marks, cell, outcome, defaultMessages)).toBe(
      `${lead}Row 2, column 3.`,
    );
  });
});

describe("the numbers outside the grid", () => {
  it("are said with the columns or rows that they stand between", () => {
    expect(countsText(tutorial6.puzzle, defaultMessages)).toBe(
      "Numbers outside the grid: Between columns 5 and 6: 2. Between rows 1 and 2: 2. Between rows 3 and 4: 4. Between rows 4 and 5: 6. Between rows 5 and 6: 2.",
    );
    expect(
      countsText(puzzleOf(4, { vertical: [0, null, null] }), defaultMessages),
    ).toBe("Numbers outside the grid: Between columns 1 and 2: 0.");
  });

  it("are nothing where there are none", () => {
    expect(countsText(open6, defaultMessages)).toBeNull();
  });
});

type Kind = KeyOutcome["kind"];
type Directed = Extract<KeyOutcome, { d: Dir }>["kind"];

/** Every kind of outcome, and whether it has the direction of the key. */
const DIRECTED: { [K in Kind]: K extends Directed ? true : false } = {
  none: false,
  lineDrawn: true,
  lineErased: true,
  crossSet: true,
  crossErased: true,
  noCell: true,
  wallInTheWay: true,
  blackInTheWay: true,
  inBlackCell: false,
  crossWaits: false,
  crossCancelled: false,
  splitWaits: false,
  splitCancelled: false,
  noSplit: false,
  splitEnded: false,
  undone: false,
  redone: false,
  solved: false,
};

describe("the messages of a host", () => {
  it("are all that is said, and all of those for the speech are", () => {
    const { puzzle } = walled4;
    const marks = marksOf(puzzle, { lines: [], crosses: [] });
    const middle = six.cell(2, 2);
    const side = (d: Dir) => six.cellSide(middle, d)!;
    const all = [
      ...Object.entries(DIRECTED).flatMap(([kind, directed]) =>
        (directed ? DIRS : [undefined]).map((d) =>
          spokenText(
            puzzle,
            marks,
            0,
            { kind, ...(d && { d }) } as KeyOutcome,
            markedMessages,
          ),
        ),
      ),
      // With walls, a black cell and the edge beside them, and a black cell.
      ...Array.from({ length: 16 }, (_, cell) =>
        said(puzzle, cell, {}, markedMessages),
      ),
      // With one direction, with two and with three.
      said(
        open6,
        middle,
        { lines: [side("W")], crosses: DIRS.slice(0, 3).map(side) },
        markedMessages,
      ),
      said(open6, middle, { lines: [side("N"), side("S")] }, markedMessages),
      // With two walls, and between two black cells.
      said(puzzleOf(4, { walls: [6, 7] }), four.cell(2, 1), {}, markedMessages),
      said(puzzleOf(4, { black: [4, 6] }), 5, {}, markedMessages),
      countsText(tutorial6.puzzle, markedMessages)!,
    ];
    for (const text of all) expect(fixedIn(text), text).toEqual([]);
    expect(keysMissing("speech", all.flatMap(keysIn))).toEqual([]);
  });
});

describe.each(JOINED)("the messages of a host with %s", (_, messages) => {
  const { sentenceGap: gap, speech } = messages;

  it("have what stands between two sentences", () => {
    const { puzzle } = walled4;
    const marks = marksOf(puzzle, { lines: [], crosses: [] });
    const outcome = { kind: "inBlackCell" } as const;
    expect(spokenText(puzzle, marks, four.cell(1, 1), outcome, messages)).toBe(
      `Not possible: this is a black cell.${gap}Row 2, column 2.${gap}Black cell.`,
    );
    expect(said(puzzle, four.cell(2, 1), {}, messages)).toBe(
      `Row 3, column 2.${gap}Wall left.${gap}Black cell up.`,
    );
    expect(
      countsText(
        puzzleOf(4, { vertical: [2, null, null], horizontal: [null, 4, null] }),
        messages,
      ),
    ).toBe(
      `Numbers outside the grid:${gap}Between columns 1 and 2: 2.${gap}Between rows 2 and 3: 4.`,
    );
  });

  it("have what stands between two directions, and before the last", () => {
    const cell = six.cell(2, 2);
    const lines = (...dirs: Dir[]) =>
      said(
        open6,
        cell,
        { lines: dirs.map((d) => six.cellSide(cell, d)!) },
        messages,
      );
    const place = `Row 3, column 3.${gap}`;
    const { comma, and } = speech;
    expect(lines("E")).toBe(`${place}Line right.`);
    expect(lines("N", "S")).toBe(`${place}Lines up${and}down.`);
    expect(lines("N", "E", "W")).toBe(
      `${place}Lines up${comma}right${and}left.`,
    );
    expect(lines(...DIRS)).toBe(
      `${place}Lines up${comma}right${comma}down${and}left.`,
    );
  });
});
