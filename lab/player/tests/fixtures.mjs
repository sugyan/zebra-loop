// Small boards for targeted checks. Each is given as a drawing of its solution;
// the checks verify every fixture against the model before they use it.

import { Grid, fromAscii } from "./model.mjs";

// The loop of most fixtures, travelled clockwise:
// (0,0) east, down column 1, east, up column 2, east, down column 3, west along
// the bottom row, up column 0.
export const COMB = `
  ┌┐┌┐
  ││││
  │└┘│
  └──┘`;

/**
 * A loop for any even size: east along the top row, back and forth through the
 * rows below without touching column 0, home up column 0.
 */
export function snake(n) {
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

const text = (en, ja) => ({ en, ja });

// What the rules of every declared variant start with, as in a file that
// `lab samples` writes: which of the three shows depends on the board.
const BASE = [
  { ...text("Draw one closed loop through every cell.", "すべてのマスを通る輪を1つ描きます。"), when: "open" },
  { ...text("Draw one closed loop through every cell except the black ones.", "黒マス以外のすべてのマスを通る輪を1つ描きます。"), when: "blocked" },
  { ...text("The loop cannot cross a wall.", "壁は越えられません。"), when: "walls" },
];

function sample(id, variant, art, clues, extra = {}) {
  const { n, blocked, lines } = fromAscii(art);
  const label = text(`${n}×${n} ${id}`, `${n}×${n} ${id}（試験用）`);
  return { id, variant, label, puzzle: { n, blocked, clues }, solution: lines, ...extra };
}

/**
 * The fixtures as a samples document of version 2: rules as entries with
 * conditions, tips, and labels in two languages. (The demo samples are a
 * document of version 1.)
 */
export function fixtures() {
  const variants = [
    { id: "fx-plain", name: text("Fixture: plain", "フィクスチャ：なし"), rules: [...BASE, text("No clues.", "手がかりはありません。")], tips: [] },
    { id: "fx-walls", name: text("Fixture: walls", "フィクスチャ：壁"), rules: BASE },
    {
      id: "fx-one-way",
      name: text("Fixture: one-way", "フィクスチャ：一方通行"),
      rules: [...BASE, text("Ledges.", "段差。"), { ...text("Arrows.", "矢印。"), when: "arrows" }],
      tips: [text("Parallel lines run in opposite directions.", "並んだ線は逆向きに進みます。")],
    },
    {
      id: "fx-counting",
      name: text("Fixture: counting", "フィクスチャ：数"),
      rules: [...BASE, text("Numbers.", "数字。")],
      tips: [text("A first tip.", "ひとつめのコツ。"), text("A second tip.", "ふたつめのコツ。")],
    },
    // Deliberately loose: a plain name, and rules in the older shape and in one language only.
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

    // A wall on an open board (the loop does not cross v(0,1)), and the blocked
    // cells without a wall.
    sample("fx-wall-only", "fx-walls", COMB, [{ kind: "wall", side: v(0, 1) }]),
    sample(
      "fx-blocked-only",
      "fx-walls",
      `
      ┌──┐
      │##│
      │┌┐│
      └┘└┘`,
      [],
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

    // Arrows instead of ledges, in the same variant.
    sample("fx-arrows", "fx-one-way", COMB, [
      { kind: "arrow", cell: g.cell(0, 1), dir: "S" },
      { kind: "arrow", cell: g.cell(3, 3), dir: "W" },
      { kind: "arrow", cell: g.cell(1, 2), dir: "N" },
      { kind: "arrow", cell: g.cell(2, 1), dir: "E" },
    ]),

    // An arrow, and a ledge on a side the loop does not cross. The arrow
    // says which way the lines round it run, so a line over that ledge runs
    // against it.
    sample("fx-arrow-ledge", "fx-one-way", COMB, [
      { kind: "arrow", cell: g.cell(2, 1), dir: "E" },
      { kind: "one-way", side: v(1, 1), forward: true },
    ]),

    // Arrows with a trace that names their sides as lines, in a step of
    // their own and beside another side.
    sample(
      "fx-arrows-traced",
      "fx-one-way",
      COMB,
      [
        { kind: "arrow", cell: g.cell(0, 1), dir: "S" },
        { kind: "arrow", cell: g.cell(2, 1), dir: "E" },
      ],
      {
        steps: [
          { technique: "arrow", marks: [[h(0, 1), "line"]] },
          { technique: "arrow", marks: [[h(0, 1), "line"], [v(0, 0), "line"]] },
          { technique: "arrow", marks: [[v(2, 1), "line"], [h(1, 1), "line"]] },
        ],
      },
    ),

    // An arrow whose side belongs to a number at a grid point, to a grid line
    // with a count, to a count that it fills alone, and to a lake as its one
    // inner side.
    sample("fx-arrow-counting", "fx-counting", COMB, [
      { kind: "arrow", cell: g.cell(2, 1), dir: "E" },
      { kind: "post", point: g.point(2, 2), n: 3 },
      { kind: "line-count", vertical: true, index: 2, n: 2 },
      { kind: "count", sides: [v(2, 1), h(2, 1)], n: 1 },
      { kind: "lake", cells: [g.cell(2, 1), g.cell(2, 2)] },
    ]),

    sample("fx-counting", "fx-counting", COMB, [
      { kind: "post", point: g.point(1, 2), n: 2 },
      { kind: "line-count", vertical: true, index: 2, n: 2 },
      { kind: "line-count", vertical: false, index: 1, n: 4 },
      { kind: "count", sides: [v(2, 1), h(2, 1)], n: 1 },
      { kind: "count", sides: [v(1, 0), v(1, 1), v(1, 2)], n: 0 },
      { kind: "lake", cells: [g.cell(1, 3), g.cell(2, 3), g.cell(3, 3)] },
    ]),

    // The same clues with a trace whose first and third step only cross out
    // what the count of nought and the full number at the grid point leave.
    sample(
      "fx-counting-traced",
      "fx-counting",
      COMB,
      [
        { kind: "post", point: g.point(1, 2), n: 2 },
        { kind: "line-count", vertical: true, index: 2, n: 2 },
        { kind: "line-count", vertical: false, index: 1, n: 4 },
        { kind: "count", sides: [v(2, 1), h(2, 1)], n: 1 },
        { kind: "count", sides: [v(1, 0), v(1, 1), v(1, 2)], n: 0 },
        { kind: "lake", cells: [g.cell(1, 3), g.cell(2, 3), g.cell(3, 3)] },
      ],
      {
        steps: [
          { technique: "nought", marks: [[v(1, 0), "cross"], [v(1, 1), "cross"], [v(1, 2), "cross"]] },
          { technique: "all four", marks: [[h(0, 0), "line"], [h(0, 1), "line"], [h(0, 2), "line"], [h(0, 3), "line"]] },
          { technique: "full", marks: [[v(0, 1), "cross"], [v(1, 1), "cross"]] },
          { technique: "corner", marks: [[v(0, 0), "line"], [v(0, 2), "line"]] },
        ],
      },
    ),

    // A lake of two by two cells, which the loop passes in one go: three of
    // its four inner sides are crossed.
    sample("fx-lake-square", "fx-counting", COMB, [{ kind: "lake", cells: [g.cell(1, 1), g.cell(1, 2), g.cell(2, 1), g.cell(2, 2)] }]),

    // A large board with a number on every grid line: the snake crosses the
    // first vertical line twice, every other vertical line in each row, and
    // every horizontal line twice.
    sample("fx-wide", "fx-counting", snake(WIDE), [
      ...Array.from({ length: WIDE - 1 }, (_, k) => ({ kind: "line-count", vertical: true, index: k + 1, n: k === 0 ? 2 : WIDE })),
      ...Array.from({ length: WIDE - 1 }, (_, k) => ({ kind: "line-count", vertical: false, index: k + 1, n: 2 })),
    ]),

    // More lakes than the page has looks for them, each of one cell, which
    // holds for any loop. The first twelve surround the cell (3,3): four touch
    // it at a corner, four along a side, four lie one cell further out. The
    // thirteenth lake is that cell, so only the looks of the last four keep
    // clear of it; four more lakes fill the corners of the block.
    (() => {
      const g8 = new Grid(8);
      const around = [
        [2, 2], [2, 4], [4, 2], [4, 4],
        [2, 3], [4, 3], [3, 2], [3, 4],
        [1, 3], [5, 3], [3, 1], [3, 5],
      ];
      const cells = [...around, [3, 3], [2, 1], [2, 5], [4, 1], [4, 5]];
      return sample("fx-lakes", "fx-counting", snake(8), cells.map(([r, c]) => ({ kind: "lake", cells: [g8.cell(r, c)] })));
    })(),

    // A large open board without a clue: room for more chains of lines than
    // the page has colours for them.
    sample("fx-open", "fx-plain", snake(10), []),

    // Optional fields left out: no label, no steps, no meta, no clue list.
    (() => {
      const { n, blocked, lines } = fromAscii(COMB);
      return { id: "fx-loose", variant: "fx-loose", puzzle: { n, blocked }, solution: lines };
    })(),

    // A variant that is not declared at all.
    sample("fx-stray", "fx-undeclared", COMB, []),
  ];

  return { version: 2, variants, samples };
}

/** The other loop of the plain board (COMB turned upside down). */
export const OTHER_LOOP = `
  ┌──┐
  │┌┐│
  ││││
  └┘└┘`;
