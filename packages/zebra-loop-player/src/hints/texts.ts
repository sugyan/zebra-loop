import type { Case, Colour, StepMark, Technique } from "../engine/hint";
import type { Lang } from "../i18n";

/*
 * What a hint says, in both languages. The functions here take the facts of a
 * step as they are said, with rows and columns counted from 1; `words.ts` reads
 * the facts off a step and a board.
 *
 * A sentence says what is counted and then what follows from it, in the words
 * of the rules. What it calls lit, framed or numbered is so in the picture that
 * `picture.ts` makes of the same step.
 */

/** What keeps the loop from leaving a cell on one of its sides. */
export type Blocker = "frame" | "wall" | "black" | "cross";

/** The sides of a grid line, or of a row or a column. */
export type Beside = "above" | "below" | "left" | "right";

/** A number of lines among some sides, and what it decides. */
export interface Tally {
  drawn: number;
  open: number;
  case: Case;
}

/** The lines that leave an area at the cells of one colour. */
export interface Leaving extends Omit<Tally, "case"> {
  need: number;
  case: Case | null;
}

/** How a what-if ends. The places are named already. */
export type Broken =
  | { kind: "too-many-lines"; cell: string; lines: number }
  | { kind: "too-few-sides"; cell: string; left: number }
  | { kind: "count-exceeded"; line: string; drawn: number }
  | {
      kind: "count-out-of-reach";
      line: string;
      drawn: number;
      open: number;
    }
  | { kind: "early-loop"; cells: number; missed: number };

export interface HintTexts {
  names: Record<Technique, string>;

  /** The names of places. */
  cell: (row: number, column: number) => string;
  /** The side in a row between two columns, and one in a column. */
  sideInRow: (row: number, left: number) => string;
  sideInColumn: (column: number, upper: number) => string;
  /**
   * A grid line by where it is, by its number, and by both if there is another
   * number of the same value at the same edge of the board.
   */
  lineBetweenColumns: (left: number) => string;
  lineBetweenRows: (upper: number) => string;
  lineWithCount: (vertical: boolean, count: number) => string;
  lineWithCountAt: (vertical: boolean, count: number, index: number) => string;
  row: (column: boolean, number: number) => string;
  rectangle: (
    top: number,
    bottom: number,
    left: number,
    right: number,
  ) => string;
  /** An area that is no rectangle, by the number of its cells. */
  part: (cells: number) => string;

  /** Where to look, without what is to be found there. */
  pointers: {
    cell: (cell: string) => string;
    chain: (from: string, to: string) => string;
    line: (line: string) => string;
    /** `beside` are the grid lines at the row; the frame is none. */
    row: (row: string, column: boolean, beside: readonly Beside[]) => string;
    waysThrough: (cell: string) => string;
    part: (cells: number) => string;
    half: (line: string, half: Beside) => string;
    area: (area: string) => string;
    side: (side: string) => string;
  };

  fullCell: (cell: string, open: number) => string;
  /** `open` tells whether one or both of the two sides are still open. */
  twoOpenSides: (
    cell: string,
    blockers: readonly Blocker[],
    open: number,
  ) => string;
  noEarlyLoop: (side: string, cells: number, missed: number) => string;
  lineCount: (line: string, count: number, tally: Tally) => string;
  /**
   * `crossed` has what is beside the row, first above it or on its left, and how
   * often the loop crosses it; `null` for the frame.
   */
  rowCount: (
    facts: {
      row: string;
      column: boolean;
      cells: number;
      crossed: readonly (readonly [Beside, number | null])[];
      joins: number;
    } & Tally,
  ) => string;
  /** `cells` are those of the loop that would be closed. */
  waysThrough: (cell: string, cells: number, missed: number) => string;
  twoWaysIn: (cells: number, others: number, open: number) => string;
  lineColours: (
    facts: {
      line: string;
      count: number;
      half: Beside;
      dark: number;
      light: number;
      colour: Colour;
      need: number;
    } & Tally,
  ) => string;
  areaColours: (
    area: string,
    cells: Record<Colour, number>,
    leaving: Record<Colour, Leaving>,
  ) => string;
  whatIf: (
    side: string,
    assumed: StepMark,
    rounds: number,
    broken: Broken,
  ) => string;

  /** The hints that are no steps: what they are called, and what they say. */
  mistakesName: string;
  mistakes: (marks: number) => string;
  revealName: string;
  reveal: (side: string, mark: StepMark) => string;
  solvedName: string;
  solved: string;
}

// ----- English -----

/** "1 line", "2 lines". */
const many = (count: number, one: string, more = `${one}s`) =>
  `${count} ${count === 1 ? one : more}`;

const capital = (text: string) => text[0].toUpperCase() + text.slice(1);

/** "2", or "none". */
const orNone = (count: number) => (count === 0 ? "none" : `${count}`);

const times = (count: number) =>
  ["never", "once", "twice"][count] ?? `${count} times`;

/** What `count` things all are, after a sentence that has counted them. */
const allOf = (count: number) =>
  count === 1
    ? "it is a line"
    : count === 2
      ? "both are lines"
      : "all are lines";

const BESIDE_EN: Record<Beside, string> = {
  above: "above",
  below: "below",
  left: "to the left of",
  right: "to the right of",
};

const BLOCKERS_EN: Record<Blocker, [one: string, more: string]> = {
  frame: ["the frame", "the frame"],
  wall: ["a wall", "walls"],
  black: ["a black cell", "black cells"],
  cross: ["an ×", "× marks"],
};

/** "a wall and an ×", "× marks"; the order is that of `BLOCKERS_EN`. */
const blockersIn = <T>(
  names: Record<Blocker, T>,
  blockers: readonly Blocker[],
): [name: T, count: number][] =>
  (Object.keys(names) as Blocker[]).flatMap((kind) => {
    const count = blockers.filter((blocker) => blocker === kind).length;
    return count === 0 ? [] : [[names[kind], count]];
  });

const markEn = (mark: StepMark) => (mark === "line" ? "a line" : "an ×");

const brokenEn = (broken: Broken): string => {
  switch (broken.kind) {
    case "too-many-lines":
      return `the framed cell in ${broken.cell} would have ${broken.lines} lines`;
    case "too-few-sides":
      return broken.left === 0
        ? `the framed cell in ${broken.cell} would have no side left for its two lines`
        : `the framed cell in ${broken.cell} would have only ${many(broken.left, "side")} left for its two lines`;
    case "count-exceeded":
      return `${broken.line} would be crossed ${times(broken.drawn)}, which is too often`;
    case "count-out-of-reach":
      return `${broken.line} would have only ${many(broken.drawn, "line")} across it and ${many(broken.open, "open place")}, which is not enough`;
    case "early-loop":
      return `the lit loop of ${broken.cells} cells would be closed and miss the other ${broken.missed}`;
  }
};

const en: HintTexts = {
  names: {
    "full-cell": "Full cell",
    "two-open-sides": "Two open sides",
    "no-early-loop": "No early loop",
    "line-count": "Exact count",
    "row-count": "Row count",
    "ways-through": "Ways through a cell",
    "two-ways-in": "Two ways in",
    "line-colours": "Colour count along a line",
    "area-colours": "Colour count of an area",
    "what-if": "What if?",
    "deep-what-if": "What if? (deep)",
  },

  cell: (row, column) => `row ${row}, column ${column}`,
  sideInRow: (row, left) =>
    `in row ${row} between columns ${left} and ${left + 1}`,
  sideInColumn: (column, upper) =>
    `in column ${column} between rows ${upper} and ${upper + 1}`,
  lineBetweenColumns: (left) =>
    `the grid line between columns ${left} and ${left + 1}`,
  lineBetweenRows: (upper) =>
    `the grid line between rows ${upper} and ${upper + 1}`,
  lineWithCount: (vertical, count) =>
    `the grid line with the ${count} ${vertical ? "at the top" : "on the left"}`,
  lineWithCountAt: (vertical, count, index) =>
    `the grid line with the ${count} between ${vertical ? "columns" : "rows"} ${index} and ${index + 1}`,
  row: (column, number) => `${column ? "column" : "row"} ${number}`,
  rectangle: (top, bottom, left, right) => {
    const span = (what: string, from: number, to: number) =>
      from === to ? `${what} ${from}` : `${what}s ${from} to ${to}`;
    return `${span("row", top, bottom)}, ${span("column", left, right)}`;
  },
  part: (cells) => many(cells, "cell"),

  pointers: {
    cell: (cell) => `Look at the cell in ${cell}.`,
    chain: (from, to) =>
      `Look at the chain of lines from ${from} to ${to}, and at its two ends.`,
    line: (line) => `Look at ${line}.`,
    row: (row, column, beside) =>
      `Look at ${row} and the grid ${beside.length === 1 ? "line" : "lines"} ${
        column ? `to the ${beside.join(" and ")} of` : beside.join(" and ")
      } it.`,
    waysThrough: (cell) =>
      `Look at the cell in ${cell}, and at where its open sides lead.`,
    part: (cells) =>
      `Look at the ${many(cells, "lit cell")}. How can the loop get in and out?`,
    half: (line, half) =>
      `Look at ${line}, and count the dark and the light cells ${BESIDE_EN[half]} it.`,
    area: (area) =>
      `Look at the framed area (${area}), and count its dark and its light cells.`,
    side: (side) =>
      `Look at the lit side ${side}. A line or an ×: one of the two leads to a broken rule.`,
  },

  fullCell: (cell, open) =>
    `The cell in ${cell} has its two lines already, and the loop passes through it only once. So its ${
      open === 1 ? "open side gets" : `${open} open sides get`
    } an ×.`,

  twoOpenSides: (cell, blockers, open) => {
    const because = blockersIn(BLOCKERS_EN, blockers)
      .map(([[one, more], count]) => (count === 1 ? one : more))
      .join(" and ");
    return (
      `From the cell in ${cell} the loop can only go two ways` +
      (because === "" ? ". " : `, because of ${because}. `) +
      "It has to take both, " +
      (open === 1
        ? "and one is a line already, so the other is a line too."
        : "so both are lines.")
    );
  },

  noEarlyLoop: (side, cells, missed) =>
    `The lit chain of lines joins ${cells} cells, and its two ends are neighbours. A line between them, ${side}, would close a loop that misses the other ${many(missed, "cell")}. So this side gets an ×.`,

  lineCount: (line, count, { drawn, open, case: end }) => {
    const places = open === 1 ? "place" : "places";
    const head = capital(line);
    if (end === "reached") {
      return (
        (count === 0
          ? `${head} is never crossed. `
          : `${head} is crossed ${times(drawn)} already, as often as its number says. `) +
        `So the ${open === 1 ? "" : `${open} `}${places} still open on it ${open === 1 ? "gets" : "get"} an ×.`
      );
    }
    const at =
      open === 1
        ? "there"
        : open === 2
          ? "at both of them"
          : "at every one of them";
    return (
      (drawn === 0
        ? `${head} has to be crossed ${times(count)}. `
        : `${head} is crossed ${times(drawn)} so far and needs ${many(count - drawn, "crossing")} more. `) +
      `Exactly ${open} ${places} on it ${open === 1 ? "is" : "are"} still open, so the loop crosses ${at}.`
    );
  },

  rowCount: ({
    row,
    column,
    cells,
    crossed,
    joins,
    drawn,
    open,
    case: end,
  }) => {
    const name = column ? "column" : "row";
    const outside = crossed.reduce((sum, [, count]) => sum + (count ?? 0), 0);
    const [over, under] = crossed.map(([beside, count]) => {
      const at = column ? `on the ${beside}` : beside;
      const what = count === null ? "frame" : "grid line";
      return {
        short: `the one ${at} ${times(count ?? 0)}`,
        whole: count
          ? `crosses the ${what} ${at} ${times(count)}`
          : `never crosses the ${what} ${at}`,
      };
    });
    // Of two grid lines that are crossed, the second one is just "the one".
    const both = crossed.every(([, count]) => count);
    const places = open === 1 ? "place" : "places";
    return (
      `Two lines meet in each of the ${cells} cells of ${row}, which makes ${2 * cells} line ends. ` +
      `The loop ${over.whole} and ${both ? under.short : under.whole}, which takes ${outside} of these ends. ` +
      (joins === 0
        ? `None is left for a line inside the ${name}, so `
        : `The other ${2 * cells - outside} belong to lines inside the ${name}, two to each: ${many(joins, "line")}. `) +
      (end === "reached"
        ? (joins === 0
            ? ""
            : `${joins === 1 ? "It is" : joins === 2 ? "Both are" : "All are"} drawn already, so `) +
          `the ${open === 1 ? "" : `${open} `}${places} still open there ${open === 1 ? "gets" : "get"} an ×.`
        : (drawn === 0
            ? ""
            : `So far ${drawn} ${drawn === 1 ? "is" : "are"} drawn, and ${joins - drawn} ${joins - drawn === 1 ? "is" : "are"} missing. `) +
          `Exactly ${open} ${places} ${open === 1 ? "is" : "are"} still open there, so ${allOf(open)}.`)
    );
  },

  waysThrough: (cell, cells, missed) =>
    `The cell in ${cell} has three open sides. Two of them lead to the two ends of the lit chain of lines. Taking both would close a loop of ${cells} cells that misses the other ${missed}. So the loop has to take the third side, which is a line.`,

  twoWaysIn: (cells, others, open) =>
    `Only two sides join the ${many(cells, "lit cell")} to the other ${others}. The loop has to go in through one and come out through the other, ` +
    (open === 1
      ? "and one is a line already, so the other is a line too."
      : "so both are lines."),

  lineColours: ({
    line,
    count,
    half,
    dark,
    light,
    colour,
    need,
    drawn,
    open,
    case: end,
  }) => {
    const surplus = Math.abs(dark - light);
    const [more, fewer] = dark > light ? ["dark", "light"] : ["light", "dark"];
    const at = {
      [colour]: need,
      [colour === "dark" ? "light" : "dark"]: count - need,
    };
    const places = open === 1 ? "place" : "places";
    return (
      `There are ${dark} dark and ${light} light cells ${BESIDE_EN[half]} ${line}. ` +
      "Every line between two of them joins a dark one and a light one. " +
      (surplus === 0
        ? `As there are as many of each, the ${count} crossings are shared equally: ${orNone(at.dark)} at dark cells and ${orNone(at.light)} at light ones. `
        : `Each cell has two lines, so ${surplus} more ${more} ${surplus === 1 ? "cell means" : "cells mean"} ${2 * surplus} more crossings at ${more} cells than at ${fewer} ones: ${orNone(at.dark)} at dark cells and ${orNone(at.light)} at light ones. `) +
      (end === "reached"
        ? (need === 0
            ? "So "
            : `${drawn === 1 ? `The one at a ${colour} cell is` : `The ${drawn} at ${colour} cells are`} drawn already, so `) +
          `the ${open === 1 ? "" : `${open} `}${places} still open at ${open === 1 ? `a ${colour} cell gets` : `${colour} cells get`} an ×.`
        : `At ${colour} cells ` +
          (drawn === 0
            ? ""
            : `${drawn} ${drawn === 1 ? "is" : "are"} drawn and ${need - drawn} ${need - drawn === 1 ? "is" : "are"} missing, and `) +
          `exactly ${open} ${places} ${open === 1 ? "is" : "are"} still open, so ${allOf(open)}.`)
    );
  },

  areaColours: (area, { dark, light }, leaving) => {
    const surplus = Math.abs(dark - light);
    const [more, fewer] = dark > light ? ["dark", "light"] : ["light", "dark"];
    const { dark: atDark, light: atLight } = leaving;
    // Without a line yet, no line at all would keep the numbers equal too.
    const once = surplus === 0 && atDark.drawn === 0 && atLight.drawn === 0;
    const soFar = ({ drawn, open }: Leaving) =>
      `${many(drawn, "line")} and ${many(open, "open side")}`;
    const decided = (["dark", "light"] as const).flatMap((colour) => {
      const { open, case: end } = leaving[colour];
      if (end === null) return [];
      const which =
        open === 1
          ? `the open side at a ${colour} cell`
          : `the ${open} open sides at ${colour} cells`;
      const what =
        end === "reached"
          ? `${open === 1 ? "gets" : "get"} an ×`
          : open === 1
            ? "is a line"
            : "are lines";
      return [`${which} ${what}`];
    });
    return (
      `The framed area (${area}) has ${dark} dark and ${light} light cells. ` +
      "Lines inside it join a dark cell and a light one, so " +
      (surplus === 0
        ? "as many lines leave it at dark cells as at light ones"
        : `${2 * surplus} more lines leave it at ${more} cells than at ${fewer} ones`) +
      (once
        ? ", and at least 1 of each, since the loop has to get in and out"
        : "") +
      `. At its edge there are ${soFar(atDark)} at dark cells, and ${soFar(atLight)} at light ones. ` +
      `The only numbers that fit are ${many(atDark.need, "line")} at dark cells and ${orNone(atLight.need)} at light ones. ` +
      `So ${decided.join(", and ")}.`
    );
  },

  whatIf: (side, assumed, rounds, broken) => {
    const numbers = Array.from({ length: rounds }, (_, i) => `${i + 1}`);
    const last = numbers.pop();
    return (
      `Suppose the side marked “?”, ${side}, ${assumed === "line" ? "were a line" : "had an ×"}. ` +
      (last === undefined
        ? "At once "
        : numbers.length === 0
          ? "The marks numbered 1 would follow. Then "
          : `The marks numbered ${numbers.join(", ")} and ${last} would follow, in this order. Then `) +
      `${brokenEn(broken)}. So the side marked “?” ${assumed === "line" ? "gets an ×" : "is a line"}.`
    );
  },

  mistakesName: "Mistakes",
  mistakes: (marks) =>
    marks === 1
      ? "1 mark on the board contradicts the solution (shown dashed). Take it off before you go on."
      : `${marks} marks on the board contradict the solution (shown dashed). Take them off before you go on.`,
  revealName: "No technique helps here",
  reveal: (side, mark) =>
    `None of the techniques leads any further on this board. Here is one mark of the solution instead: ${markEn(mark)} ${side}.`,
  solvedName: "Solved",
  solved: "The loop is complete.",
};

// ----- Japanese -----

const BESIDE_JA: Record<Beside, string> = {
  above: "上",
  below: "下",
  left: "左",
  right: "右",
};

const BLOCKERS_JA: Record<Blocker, string> = {
  frame: "外枠",
  wall: "壁",
  black: "黒マス",
  cross: "×",
};

const COLOUR_JA: Record<Colour, string> = { dark: "濃い", light: "薄い" };

const markJa = (mark: StepMark) => (mark === "line" ? "線" : "×");

/** What `count` places all are. */
const placesJa = (count: number) =>
  count === 1
    ? "そこが線です"
    : count === 2
      ? "その両方が線です"
      : "その全部が線です";

const brokenJa = (broken: Broken): string => {
  switch (broken.kind) {
    case "too-many-lines":
      return `枠で囲んだ${broken.cell}のマスに、線が${broken.lines}本入ってしまいます`;
    case "too-few-sides":
      return broken.left === 0
        ? `枠で囲んだ${broken.cell}のマスに、通れる辺が残りません`
        : `枠で囲んだ${broken.cell}のマスに、通れる辺が${broken.left}本しか残らず、線を2本入れられません`;
    case "count-exceeded":
      return `${broken.line}を${broken.drawn}回横切ることになり、数字より多くなってしまいます`;
    case "count-out-of-reach":
      return `${broken.line}は、線が${broken.drawn}本、まだ横切れる場所が${broken.open}か所だけになり、数字に足りません`;
    case "early-loop":
      return `光っている${broken.cells}マスだけで輪が閉じてしまい、残りの${broken.missed}マスを通れません`;
  }
};

const ja: HintTexts = {
  names: {
    "full-cell": "線が2本のマス",
    "two-open-sides": "通れる辺が2つだけ",
    "no-early-loop": "早すぎる輪",
    "line-count": "数がちょうど合う",
    "row-count": "行の数え上げ",
    "ways-through": "マスの通り方",
    "two-ways-in": "出入口は2つ",
    "line-colours": "市松の数え上げ（格子線）",
    "area-colours": "市松の数え上げ（範囲）",
    "what-if": "仮定",
    "deep-what-if": "仮定（深読み）",
  },

  cell: (row, column) => `${row}行${column}列`,
  sideInRow: (row, left) => `${row}行目の${left}列と${left + 1}列の間`,
  sideInColumn: (column, upper) =>
    `${column}列目の${upper}行と${upper + 1}行の間`,
  lineBetweenColumns: (left) => `${left}列と${left + 1}列の間の格子線`,
  lineBetweenRows: (upper) => `${upper}行と${upper + 1}行の間の格子線`,
  lineWithCount: (vertical, count) =>
    `${vertical ? "上" : "左"}の数字${count}の格子線`,
  lineWithCountAt: (vertical, count, index) => {
    const unit = vertical ? "列" : "行";
    return `数字${count}の格子線（${index}${unit}と${index + 1}${unit}の間）`;
  },
  row: (column, number) => `${number}${column ? "列" : "行"}目`,
  rectangle: (top, bottom, left, right) => {
    const span = (what: string, from: number, to: number) =>
      from === to ? `${from}${what}目` : `${from}〜${to}${what}目`;
    return `${span("行", top, bottom)}の${span("列", left, right)}`;
  },
  part: (cells) => `${cells}マス`,

  pointers: {
    cell: (cell) => `${cell}のマスを見てください。`,
    chain: (from, to) =>
      `${from}から${to}までつながっている線と、その両端を見てください。`,
    line: (line) => `${line}を見てください。`,
    row: (row, _, beside) =>
      `${row}と、その${beside.map((side) => BESIDE_JA[side]).join("")}の格子線を見てください。`,
    waysThrough: (cell) =>
      `${cell}のマスを見てください。まだ通れる辺は、どこへつながっているでしょうか。`,
    part: (cells) =>
      `光っている${cells}マスを見てください。輪はどこから出入りできるでしょうか。`,
    half: (line, half) =>
      `${line}を見てください。その${BESIDE_JA[half]}側にある濃いマスと薄いマスを数えてみましょう。`,
    area: (area) =>
      `枠で囲んだ範囲（${area}）を見てください。濃いマスと薄いマスを数えてみましょう。`,
    side: (side) =>
      `光っている辺（${side}）を見てください。線か×か、どちらかを仮定して進めると、ルールに反するところが出ます。`,
  },

  fullCell: (cell, open) =>
    `${cell}のマスには、もう線が2本入っています。輪はどのマスも1回しか通らないので、残りの辺（${open}本）は×です。`,

  twoOpenSides: (cell, blockers, open) => {
    const because = blockersIn(BLOCKERS_JA, blockers)
      .map(([name]) => name)
      .join("と");
    return (
      `${cell}のマスから進める方向は2つだけです` +
      (because === "" ? "。" : `（${because}のある方向へは進めません）。`) +
      "輪はその両方を通るので、" +
      (open === 1 ? "まだ決まっていないほうの辺も線です。" : "2つとも線です。")
    );
  },

  noEarlyLoop: (side, cells, missed) =>
    `光っている線は${cells}マスをつないでいて、その両端がとなり合っています。その間（${side}）に線を引くと、残りの${missed}マスを通らないまま輪が閉じてしまいます。だから、この辺は×です。`,

  lineCount: (line, count, { drawn, open, case: end }) => {
    if (end === "reached") {
      return (
        (count === 0
          ? `輪は${line}を一度も横切りません。`
          : `輪は${line}を、もう数字のとおり${drawn}回横切っています。`) +
        `だから、この格子線の残りの場所（${open}か所）は×です。`
      );
    }
    return (
      (drawn === 0
        ? `輪は${line}を${count}回横切ります。`
        : `輪は${line}を、いま${drawn}回横切っていて、あと${count - drawn}回必要です。`) +
      `まだ横切れる場所もちょうど${open}か所なので、${placesJa(open)}。`
    );
  },

  rowCount: ({
    row,
    column,
    cells,
    crossed,
    joins,
    drawn,
    open,
    case: end,
  }) => {
    const name = column ? "列" : "行";
    const crossings = crossed.map(([, count]) => count ?? 0);
    const outside = crossings[0] + crossings[1];
    const [[first, before], [second, after]] = crossed.map(
      ([beside, count]) =>
        [
          `${BESIDE_JA[beside]}の${count === null ? "外枠" : "格子線"}`,
          count ?? 0,
        ] as const,
    );
    const over =
      before === 0
        ? `${first}を横切らず、${second}を${after}回横切る`
        : after === 0
          ? `${first}を${before}回横切り、${second}は横切らない`
          : `${first}を${before}回、${second}を${after}回横切る`;
    return (
      `${row}の${cells}マスには線が2本ずつ入るので、線の端が全部で${2 * cells}個あります。` +
      `輪は${over}ので、そのうち${outside}個は外へ出る線の端です。` +
      (joins === 0
        ? `これで全部なので、${name}の中のマスどうしをつなぐ線はありません。`
        : `残りの${2 * cells - outside}個は${name}の中のマスどうしをつなぐ線の端で、1本に2個ずつなので、線は${joins}本です。`) +
      (end === "reached"
        ? (joins === 0 ? "だから、" : "もう全部引いてあるので、") +
          `${name}の中の残りの場所（${open}か所）は×です。`
        : (drawn === 0
            ? "引ける場所も"
            : `いま${drawn}本あり、あと${joins - drawn}本必要で、引ける場所も`) +
          `ちょうど${open}か所なので、${placesJa(open)}。`)
    );
  },

  waysThrough: (cell, cells, missed) =>
    `${cell}のマスで、まだ通れる辺は3本です。そのうち2本は、光っているひとつながりの線の両端につながっています。その両方を通ると、${cells}マスだけで輪が閉じてしまい、残りの${missed}マスを通れません。だから、3本目の辺は必ず通ることになり、線です。`,

  twoWaysIn: (cells, others, open) =>
    `光っている${cells}マスと残りの${others}マスをつなぐ辺は、2本しかありません。輪は片方から入って、もう片方から出るしかないので、` +
    (open === 1 ? "まだ決まっていないほうの辺も線です。" : "2本とも線です。"),

  lineColours: ({
    line,
    count,
    half,
    dark,
    light,
    colour,
    need,
    drawn,
    open,
    case: end,
  }) => {
    const surplus = Math.abs(dark - light);
    const more = COLOUR_JA[dark > light ? "dark" : "light"];
    const name = COLOUR_JA[colour];
    const at = colour === "dark" ? [need, count - need] : [count - need, need];
    return (
      `${line}の${BESIDE_JA[half]}側には、濃いマスが${dark}個、薄いマスが${light}個あります。` +
      "その中の線は、どれも濃いマスと薄いマスをつなぎます。" +
      (surplus === 0
        ? `同じ数なので、格子線を横切る${count}回は、`
        : `どのマスにも線は2本で、${more}マスが${surplus}個多いので、格子線を横切る回数は${more}マスからのほうが${2 * surplus}回多くなり、`) +
      `濃いマスから${at[0]}回、薄いマスから${at[1]}回です。` +
      (end === "reached"
        ? (need === 0
            ? "だから、"
            : `${name}マスからの${drawn}回はもう引いてあるので、`) +
          `${name}マスから横切る残りの場所（${open}か所）は×です。`
        : (drawn === 0
            ? `${name}マスからまだ横切れる場所も`
            : `${name}マスからはいま${drawn}回で、あと${need - drawn}回必要です。まだ横切れる場所も`) +
          `ちょうど${open}か所なので、${placesJa(open)}。`)
    );
  },

  areaColours: (area, { dark, light }, leaving) => {
    const surplus = Math.abs(dark - light);
    const more = COLOUR_JA[dark > light ? "dark" : "light"];
    const { dark: atDark, light: atLight } = leaving;
    const once = surplus === 0 && atDark.drawn === 0 && atLight.drawn === 0;
    const soFar = ({ drawn, open }: Leaving) =>
      `線${drawn}本・残りの辺${open}本`;
    const decided = (["dark", "light"] as const).flatMap((colour) => {
      const { open, case: end } = leaving[colour];
      return end === null
        ? []
        : [
            `${COLOUR_JA[colour]}マス側の残りの辺（${open}本）は${end === "reached" ? "×" : "線"}`,
          ];
    });
    return (
      `枠で囲んだ範囲（${area}）には、濃いマスが${dark}個、薄いマスが${light}個あります。` +
      "中の線はどれも濃いマスと薄いマスをつなぐので、外へ出る線は、" +
      (surplus === 0
        ? "濃いマスからと薄いマスからで同じ本数になります。"
        : `${more}マスからのほうが${2 * surplus}本多くなります。`) +
      (once ? "輪は必ず出入りするので、どちらも1本以上です。" : "") +
      `範囲のふちにあるのは、濃いマス側が${soFar(atDark)}、薄いマス側が${soFar(atLight)}です。` +
      `これに合うのは、濃いマスから${atDark.need}本、薄いマスから${atLight.need}本のときだけです。` +
      `だから、${decided.join("、")}です。`
    );
  },

  whatIf: (side, assumed, rounds, broken) => {
    const numbers = Array.from({ length: rounds }, (_, i) => `${i + 1}`);
    return (
      `「?」の辺（${side}）が${markJa(assumed)}だと仮定します。` +
      (rounds === 0
        ? "すると、それだけで"
        : rounds === 1
          ? "すると、番号1の線や×が決まります。その結果、"
          : `すると、番号${numbers.join("、")}の順に線や×が決まっていきます。その結果、`) +
      `${brokenJa(broken)}。だから、「?」の辺は${markJa(assumed === "line" ? "cross" : "line")}です。`
    );
  },

  mistakesName: "食い違い",
  mistakes: (marks) =>
    `解答と食い違う線・×が${marks}か所あります（点線で表示）。先に消しておきましょう。`,
  revealName: "使える手筋がありません",
  reveal: (side, mark) =>
    `この盤面では、どの手筋を使っても先へ進めません。代わりに、解答の${markJa(mark)}を1つだけお見せします（${side}）。`,
  solvedName: "完成",
  solved: "輪は完成しています。",
};

/** The texts of the hints by language. */
export const HINT_TEXTS: Record<Lang, HintTexts> = { en, ja };
