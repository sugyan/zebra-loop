// Small boards for targeted checks. Each is given as a drawing of its solution;
// the checks verify every fixture against the model before they use it.

import { Grid, fromAscii } from "./model.mjs";

// The loop of most fixtures, travelled clockwise:
// (0,0) east, down column 1, east, up column 2, east, down column 3, west along
// the bottom row, up column 0.
const COMB = `
  ┌┐┌┐
  ││││
  │└┘│
  └──┘`;

/**
 * A loop for any even size: east along the top row, back and forth through the
 * rows below without touching column 0, home up column 0.
 */
function snake(n) {
  const rows = ["┌" + "─".repeat(n - 2) + "┐"];
  for (let r = 1; r < n - 1; r++) {
    rows.push("│" + (r % 2 === 1 ? "┌" + "─".repeat(n - 3) + "┘" : "└" + "─".repeat(n - 3) + "┐"));
  }
  rows.push("└" + "─".repeat(n - 2) + "┘");
  return rows.join("\n");
}

// The size of the crowded fixture.
const WIDE = 16;

const g = new Grid(4);
const v = (r, c) => g.vSide(r, c);
const h = (r, c) => g.hSide(r, c);

const rules = (en, ja) => ({ en: ["Draw one closed loop through every open cell.", en], ja: ["すべての白マスを通る輪を1つ作ります。", ja] });

function sample(id, variant, art, clues, extra = {}) {
  const { n, blocked, lines } = fromAscii(art);
  return { id, variant, label: `${n}×${n} ${id}`, puzzle: { n, blocked, clues }, solution: lines, ...extra };
}

/** The fixtures as a samples document. */
export function fixtures() {
  const variants = [
    { id: "fx-plain", name: { en: "Fixture: plain", ja: "フィクスチャ：なし" }, rules: rules("No clues.", "ヒントはありません。") },
    { id: "fx-walls", name: { en: "Fixture: walls", ja: "フィクスチャ：壁" }, rules: rules("Walls.", "壁。") },
    { id: "fx-one-way", name: { en: "Fixture: one-way", ja: "フィクスチャ：段差" }, rules: rules("Ledges.", "段差。") },
    { id: "fx-arrows", name: { en: "Fixture: arrows", ja: "フィクスチャ：矢印" }, rules: rules("Arrows.", "矢印。") },
    { id: "fx-counting", name: { en: "Fixture: counting", ja: "フィクスチャ：数" }, rules: rules("Numbers.", "数字。") },
    // Deliberately loose: a plain name and rules in one language only.
    { id: "fx-loose", name: "Loose", rules: { en: ["Only an English sentence."] } },
  ];

  const samples = [
    // Two loops fit this board; the stored one is COMB.
    sample("fx-plain", "fx-plain", COMB, []),

    // The same board with a short hand-made trace.
    sample("fx-traced", "fx-plain", COMB, [], {
      steps: [
        { technique: "corner", marks: [[v(0, 0), "line"], [h(0, 0), "line"]], note: "A corner cell has only two sides." },
        { technique: "corner", marks: [[v(3, 0), "line"], [h(2, 0), "line"], [h(2, 1), "cross"]] },
        { marks: [[v(0, 1), "cross"], [h(0, 1), "line"]] },
      ],
    }),

    // A trace that says what to look at; one of its ids is off the board.
    sample("fx-focus", "fx-plain", COMB, [], {
      steps: [
        {
          technique: "corner",
          marks: [[v(0, 0), "line"], [h(0, 0), "line"]],
          focus: { cells: [0, 16], points: [0, 6], sides: [v(0, 0), v(0, 1), 999] },
        },
        { technique: "corner", marks: [[v(3, 0), "line"]], focus: "nothing" },
      ],
    }),

    // A trace whose texts come in both languages, or in one of them only.
    sample("fx-bilingual", "fx-plain", COMB, [], {
      steps: [
        {
          technique: { en: "corner", ja: "かど" },
          marks: [[v(0, 0), "line"], [h(0, 0), "line"]],
          note: { en: "A corner cell has only two sides.", ja: "かどのマスには辺が2つしかありません。" },
        },
        { technique: { en: "english only" }, marks: [[v(3, 0), "line"]], note: { ja: "日本語だけ" } },
      ],
    }),

    // Two blocked cells, a wall on the left of (2,1) and one on the right of (3,1).
    sample(
      "fx-walls",
      "fx-walls",
      `
      ┌──┐
      │##│
      │┌┐│
      └┘└┘`,
      [
        { kind: "wall", side: v(2, 0) },
        { kind: "wall", side: v(3, 1) },
      ],
    ),

    // One-way sides in all four orientations. The loop crosses v(0,0), v(2,1)
    // and h(0,3) forward and h(0,0) backward; it does not cross v(0,1).
    sample("fx-one-way", "fx-one-way", COMB, [
      { kind: "one-way", side: v(0, 0), forward: true },
      { kind: "one-way", side: v(0, 1), forward: false },
      { kind: "one-way", side: v(2, 1), forward: true },
      { kind: "one-way", side: h(0, 0), forward: false },
      { kind: "one-way", side: h(0, 3), forward: true },
    ]),

    sample("fx-arrows", "fx-arrows", COMB, [
      { kind: "arrow", cell: g.cell(0, 1), dir: "S" },
      { kind: "arrow", cell: g.cell(3, 3), dir: "W" },
      { kind: "arrow", cell: g.cell(1, 2), dir: "N" },
      { kind: "arrow", cell: g.cell(2, 1), dir: "E" },
    ]),

    sample("fx-counting", "fx-counting", COMB, [
      { kind: "post", point: g.point(1, 2), n: 2 },
      { kind: "line-count", vertical: true, index: 2, n: 2 },
      { kind: "line-count", vertical: false, index: 1, n: 4 },
      { kind: "count", sides: [v(2, 1), h(2, 1)], n: 1 },
      { kind: "count", sides: [v(1, 0), v(1, 1), v(1, 2)], n: 0 },
      { kind: "lake", cells: [g.cell(1, 3), g.cell(2, 3), g.cell(3, 3)] },
    ]),

    // A large board with a number on every grid line: the snake crosses the
    // first vertical line twice, every other vertical line in each row, and
    // every horizontal line twice.
    sample("fx-wide", "fx-counting", snake(WIDE), [
      ...Array.from({ length: WIDE - 1 }, (_, k) => ({ kind: "line-count", vertical: true, index: k + 1, n: k === 0 ? 2 : WIDE })),
      ...Array.from({ length: WIDE - 1 }, (_, k) => ({ kind: "line-count", vertical: false, index: k + 1, n: 2 })),
    ]),

    // Optional fields left out: no label, no steps, no meta, no clue list.
    (() => {
      const { n, blocked, lines } = fromAscii(COMB);
      return { id: "fx-loose", variant: "fx-loose", puzzle: { n, blocked }, solution: lines };
    })(),

    // A variant that is not declared at all.
    sample("fx-stray", "fx-undeclared", COMB, []),
  ];

  return { version: 1, variants, samples };
}

/** The other loop of the plain board (COMB turned upside down). */
export const OTHER_LOOP = `
  ┌──┐
  │┌┐│
  ││││
  └┘└┘`;
