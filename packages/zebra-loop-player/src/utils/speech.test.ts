import { describe, expect, it } from "vitest";
import { tutorial6 } from "../fixtures";
import { Grid, type Dir } from "../grid";
import { MESSAGES } from "../messages";
import { puzzleOf, walled4 } from "../test-boards";
import type { Board } from "../types";
import { marksOf } from "./marks";
import { cellText, countsText, spokenText, type KeyOutcome } from "./speech";

const { en, ja } = MESSAGES;
const open6 = puzzleOf(6);
const six = new Grid(6);
const four = new Grid(4);

/** What both languages say about a cell. */
function both(puzzle = open6, cell: number, board: Partial<Board> = {}) {
  const marks = marksOf(puzzle, { lines: [], crosses: [], ...board });
  return [en, ja].map((texts) => cellText(puzzle, marks, cell, texts));
}

describe("what a cell holds", () => {
  const cell = six.cell(2, 4);
  const side = (d: Dir) => six.cellSide(cell, d)!;

  it("is its lines and crosses by their directions", () => {
    expect(
      both(open6, cell, {
        lines: [side("N"), side("E")],
        crosses: [side("W")],
      }),
    ).toEqual([
      "Row 3, column 5. Lines up and right. Cross left.",
      "3行5列。線：上・右。×：左。",
    ]);
    expect(
      both(open6, cell, {
        lines: [side("S")],
        crosses: [side("N"), side("W")],
      }),
    ).toEqual([
      "Row 3, column 5. Line down. Crosses up and left.",
      "3行5列。線：下。×：上・左。",
    ]);
    expect(
      both(open6, cell, { lines: [side("W"), side("S"), side("N")] }),
    ).toEqual([
      "Row 3, column 5. Lines up, down and left.",
      "3行5列。線：上・下・左。",
    ]);
    expect(both(open6, cell)).toEqual(["Row 3, column 5.", "3行5列。"]);
  });

  it("has the edge of the board where it ends", () => {
    expect(both(open6, 0)).toEqual([
      "Row 1, column 1. Edge of the board up and left.",
      "1行1列。盤面の端：上・左。",
    ]);
    expect(both(open6, six.cell(5, 3))).toEqual([
      "Row 6, column 4. Edge of the board down.",
      "6行4列。盤面の端：下。",
    ]);
  });

  it("has the walls and the black cells beside it, and is one itself", () => {
    const { puzzle } = walled4;
    expect(both(puzzle, four.cell(2, 1))).toEqual([
      "Row 3, column 2. Wall left. Black cell up.",
      "3行2列。壁：左。黒マス：上。",
    ]);
    expect(both(puzzle, four.cell(1, 1))).toEqual([
      "Row 2, column 2. Black cell.",
      "2行2列。黒マス。",
    ]);
    // A wall that a black cell makes needless is still seen, and said once.
    const walls = [four.vSide(1, 0), four.hSide(0, 0)];
    expect(both(puzzleOf(4, { black: [5, 8], walls }), 4)).toEqual([
      "Row 2, column 1. Walls up and right. Black cell down. Edge of the board left.",
      "2行1列。壁：上・右。黒マス：下。盤面の端：左。",
    ]);
    expect(both(puzzleOf(4, { black: [1, 4] }), 0)[0]).toBe(
      "Row 1, column 1. Black cells right and down. Edge of the board up and left.",
    );
  });
});

describe("what is said after a key", () => {
  it.each<[KeyOutcome, string, string]>([
    [{ kind: "none" }, "", ""],
    [
      { kind: "lineDrawn", d: "E" },
      "Line drawn right. ",
      "右に線を引きました。",
    ],
    [
      { kind: "lineErased", d: "N" },
      "Line erased up. ",
      "上の線を消しました。",
    ],
    [{ kind: "crossSet", d: "W" }, "Cross set left. ", "左に×をつけました。"],
    [
      { kind: "crossErased", d: "S" },
      "Cross erased down. ",
      "下の×を消しました。",
    ],
    [{ kind: "noCell", d: "N" }, "No cell up. ", "上にマスはありません。"],
    [
      { kind: "wallInTheWay", d: "E" },
      "Not possible: wall right. ",
      "できません。右は壁です。",
    ],
    [
      { kind: "blackInTheWay", d: "S" },
      "Not possible: black cell down. ",
      "できません。下は黒マスです。",
    ],
    [
      { kind: "inBlackCell" },
      "Not possible: this is a black cell. ",
      "できません。ここは黒マスです。",
    ],
    [
      { kind: "crossWaits" },
      "Cross: choose a side with an arrow key. ",
      "×をつける辺を矢印キーで選んでください。",
    ],
    [
      { kind: "crossCancelled" },
      "Cross cancelled. ",
      "×をつけるのをやめました。",
    ],
    [
      { kind: "splitWaits" },
      "Split: choose a grid line with an arrow key. ",
      "内訳を見る格子線を矢印キーで選んでください。",
    ],
    [
      { kind: "splitCancelled" },
      "Split cancelled. ",
      "内訳を見るのをやめました。",
    ],
    [
      { kind: "noSplit" },
      "The grid line there has no number that can be split. ",
      "その方向の格子線には、内訳に分けられる数字がありません。",
    ],
    [{ kind: "splitEnded" }, "Split closed. ", "内訳を閉じました。"],
    [{ kind: "undone" }, "Undone. ", "元に戻しました。"],
    [{ kind: "redone" }, "Redone. ", "やり直しました。"],
    [{ kind: "solved" }, "Solved! ", "クリア！"],
  ])("leads with what the key did: %j", (outcome, inEnglish, inJapanese) => {
    const marks = marksOf(open6, { lines: [], crosses: [] });
    const cell = six.cell(1, 2);
    expect(spokenText(open6, marks, cell, outcome, en)).toBe(
      `${inEnglish}Row 2, column 3.`,
    );
    expect(spokenText(open6, marks, cell, outcome, ja)).toBe(
      `${inJapanese}2行3列。`,
    );
  });
});

describe("the numbers outside the grid", () => {
  it("are said with the columns or rows that they stand between", () => {
    expect(countsText(tutorial6.puzzle, en)).toBe(
      "Numbers outside the grid: Between columns 5 and 6: 2. Between rows 1 and 2: 2. Between rows 3 and 4: 4. Between rows 4 and 5: 6. Between rows 5 and 6: 2.",
    );
    expect(countsText(tutorial6.puzzle, ja)).toBe(
      "盤面の外の数字：5列と6列の間は2。1行と2行の間は2。3行と4行の間は4。4行と5行の間は6。5行と6行の間は2。",
    );
    expect(countsText(puzzleOf(4, { vertical: [0, null, null] }), en)).toBe(
      "Numbers outside the grid: Between columns 1 and 2: 0.",
    );
  });

  it("are nothing where there are none", () => {
    expect(countsText(open6, en)).toBeNull();
  });
});
