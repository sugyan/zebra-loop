// A page of its own for the checks that need a hint with a long note that
// counts: one board, as wide on a phone as the boards of a samples file.

import { writeFileSync } from "node:fs";
import { join } from "node:path";
import { buildPage } from "../build.mjs";
import { verifySample } from "./check-data.mjs";
import { snake } from "./fixtures.mjs";
import * as M from "./model.mjs";

const text = (en, ja) => ({ en, ja });

// The note of a count of colours, as long as the longest of a samples file,
// and true of the board of its step.
export const LONG_NOTE = text(
  "The area coloured like a checkerboard has 1 dark and 2 light cells. The loop alternates between dark and light cells, so 2 more lines leave the area from light cells than from dark cells. Look at the boundary of the area: so far 1 line leaves it from dark cells and 1 from light cells, so 2 more of the lines still to come have to leave from light cells than from dark cells. Exactly 2 boundary sides are still open at light cells: both are lines, and every boundary side still open at a dark cell gets an ×.",
  "市松模様に塗り分けた範囲には、濃いマスが1個、薄いマスが2個あります。輪は濃いマスと薄いマスを交互に通るので、この範囲から外へ出る線は、薄いマスからのほうが濃いマスからより2本多くなります。この範囲の境目を見ると、いまは濃いマスから1本、薄いマスから1本出ています。これから出る線は、薄いマスからのほうが2本多くなければなりません。薄いマスの側でまだ決まっていない辺はちょうど2本なので、その2本は線になり、濃いマスの側でまだ決まっていない辺はすべて×になります。",
);

// The notes of two counts on a grid line: one that quotes no number, and
// one that quotes the numbers of the board of its step.
export const NOUGHT_NOTE = text("The loop crosses none of these sides, so each of them gets an ×.", "輪はこれらの辺をひとつも横切らないので、どれも×になります。");
export const PLACES_NOTE = text(
  "This grid line still needs 2 crossings and exactly 2 places on it are still open, so the loop crosses at every one of them.",
  "この格子線はあと2回横切る必要があり、まだ横切れる場所もちょうど2か所です。輪はその全部で横切ります。",
);

/**
 * Builds counting.html and returns its sample: a board of eight by eight
 * with numbers above and beside it and a count of nought down its first
 * grid line. Its trace has five steps: two that draw three lines; a count
 * of the colours of three cells, in a long note; the x marks of the count
 * of nought; and the two crossings that the first grid line then has to
 * take, in a note that quotes how many are needed and how many places are
 * left.
 */
export function countingPage(env) {
  const art = M.fromAscii(snake(8));
  const g = new M.Grid(8);
  const [v, h, cell] = [(r, c) => g.vSide(r, c), (r, c) => g.hSide(r, c), (r, c) => g.cell(r, c)];
  const count = (sides) => sides.filter((side) => art.lines[side]).length;
  // The loop runs down the first column: it crosses none of these.
  const nought = [1, 2, 3, 4, 5, 6].map((r) => v(r, 0));
  const sample = {
    id: "counting-8",
    variant: "counting",
    label: text("8×8 counting", "8×8 counting"),
    puzzle: {
      n: 8,
      blocked: art.blocked,
      clues: [
        { kind: "line-count", vertical: true, index: 1, n: count(g.lineSides(true, 1)) },
        { kind: "line-count", vertical: true, index: 4, n: count(g.lineSides(true, 4)) },
        { kind: "line-count", vertical: false, index: 1, n: count(g.lineSides(false, 1)) },
        { kind: "count", sides: nought, n: 0 },
      ],
    },
    solution: art.lines,
    steps: [
      { technique: text("Corner", "かど"), marks: [[v(0, 6), "line"], [h(0, 7), "line"]] },
      { technique: text("Next", "つぎ"), marks: [[v(1, 6), "line"]] },
      // The three cells at the top of the last column: one dark, two light.
      // Two lines leave them on the board of this step, and two more will.
      {
        id: "colour-count",
        kind: "rectangle",
        technique: text("Colour count", "市松の数え上げ"),
        note: LONG_NOTE,
        marks: [[v(2, 6), "line"], [h(2, 7), "line"]],
        focus: { cells: [cell(0, 7), cell(1, 7), cell(2, 7)], points: [], sides: [v(0, 6), v(1, 6), v(2, 6), h(2, 7)], clues: [] },
      },
      {
        id: "count",
        technique: text("Exact count", "数がちょうど合う"),
        note: NOUGHT_NOTE,
        marks: nought.map((side) => [side, "cross"]),
        focus: { cells: [], points: [], sides: nought, clues: [3] },
      },
      {
        id: "count",
        kind: "line-count",
        technique: text("Exact count", "数がちょうど合う"),
        note: PLACES_NOTE,
        marks: [[v(0, 0), "line"], [v(7, 0), "line"]],
        focus: { cells: [], points: [], sides: g.lineSides(true, 1), clues: [0] },
      },
    ],
  };
  const doc = { version: 2, variants: [{ id: "counting", name: text("Counting", "数える"), rules: [text("A loop.", "輪。")] }], samples: [sample] };
  verifySample(sample);
  writeFileSync(join(env.outDir, "counting.html"), buildPage(env.template, doc));
  return sample;
}
