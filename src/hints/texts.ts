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

/** What one technique gives in one round of a what-if. */
export interface Gain {
  technique: Technique;
  lines: number;
  crosses: number;
  /** The grid line that an exact count is about, named. */
  line?: string;
  /** Where its one mark is, where a round has more to tell apart. */
  place?: string;
}

/** How a what-if ends. The places are named already. */
export type Broken =
  | { kind: "too-many-lines"; cell: string; lines: number }
  | { kind: "too-few-sides"; cell: string; left: 0 | 1 }
  /** `before` of the `drawn` lines are on the board already. */
  | { kind: "count-exceeded"; line: string; drawn: number; before: number }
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
   * A grid line by where it is, and with its number if it has one. The number
   * alone would not do: the same one can stand at both edges of the board.
   */
  lineBetweenColumns: (left: number) => string;
  lineBetweenRows: (upper: number) => string;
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
    /**
     * The side of a what-if, which has a "?" in the picture. `deep` tells
     * whether it takes more than two rounds to break a rule.
     */
    side: (side: string, assumed: StepMark, deep: boolean) => string;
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
      /** Whether the row has black cells, which `cells` leaves out. */
      black: boolean;
      crossed: readonly (readonly [Beside, number | null])[];
      joins: number;
    } & Tally,
  ) => string;
  /** `cells` are those of the loop that would be closed. */
  waysThrough: (cell: string, cells: number, missed: number) => string;
  twoWaysIn: (cells: number, others: number, open: number) => string;
  /** `black` tells whether black cells are among those that are counted over. */
  lineColours: (
    facts: {
      line: string;
      count: number;
      half: Beside;
      dark: number;
      light: number;
      black: boolean;
      colour: Colour;
      need: number;
    } & Tally,
  ) => string;
  areaColours: (
    area: string,
    cells: Record<Colour, number> & { black: boolean },
    leaving: Record<Colour, Leaving>,
  ) => string;
  /**
   * `rounds` has what each round gives, technique by technique. The text has a
   * line for each round: its paragraphs are parted by line breaks.
   */
  whatIf: (
    side: string,
    assumed: StepMark,
    rounds: readonly (readonly Gain[])[],
    broken: Broken,
  ) => string;

  /** The hints that are no steps: what they are called, and what they say. */
  mistakesName: string;
  /** How many wrong lines and wrong crosses are on the board. */
  mistakes: (lines: number, crosses: number) => string;
  revealName: string;
  reveal: (side: string, mark: StepMark) => string;
  solvedName: string;
  solved: string;

  /**
   * How to play: the section on the techniques, the accessible name of the
   * list of their names, how to read the pictures of the lessons, and what it
   * says of each technique, paragraph by paragraph. `splitLesson` is what the
   * lesson of `line-colours` ends with where the player can split a number.
   */
  techniquesTitle: string;
  techniquesIntro: string;
  techniquesList: string;
  techniquesPictures: string;
  lessons: Record<Technique, readonly string[]>;
  splitLesson: string;
}

// ----- English -----

/** "1 line", "2 lines". */
const many = (count: number, one: string, more = `${one}s`) =>
  `${count} ${count === 1 ? one : more}`;

const capital = (text: string) => text[0].toUpperCase() + text.slice(1);

/** The number of a round of a what-if, as it stands on the marks in the picture. */
const round = (index: number) => "①②③④⑤⑥⑦⑧⑨"[index] ?? `${index + 1}.`;

/** "2 lines", or "no line". */
const orNo = (count: number, one: string) =>
  count === 0 ? `no ${one}` : many(count, one);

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
  frame: ["the edge of the board", "the edge of the board"],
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

/** "a line", "2 lines and an ×", "3 × marks". */
const marksEn = (lines: number, crosses: number) =>
  [
    ...(lines === 0 ? [] : [lines === 1 ? "a line" : `${lines} lines`]),
    ...(crosses === 0 ? [] : [crosses === 1 ? "an ×" : `${crosses} × marks`]),
  ].join(" and ");

/** "1 line and 2 × marks on the board are wrong." and where to find them. */
const wrongEn = (lines: number, crosses: number) => {
  const what = [
    ...(lines === 0 ? [] : [many(lines, "line")]),
    ...(crosses === 0 ? [] : [many(crosses, "×", "× marks")]),
  ].join(" and ");
  const one = lines + crosses === 1;
  return (
    `${what} on the board ${one ? "is" : "are"} wrong. ` +
    (one ? "A dashed ring marks it." : "Dashed rings mark them.")
  );
};

/** "2 dark cells and 1 light one". */
const coloursEn = (dark: number, light: number) =>
  `${many(dark, "dark cell")} and ${light} light ${light === 1 ? "one" : "ones"}`;

/**
 * How the crossings of a grid line are shared between the two colours, after
 * a sentence that has named the crossings.
 */
const splitEn = (count: number, dark: number, light: number) => {
  const all = count === 2 ? "both" : `all ${count}`;
  if (light === 0) {
    return `${all} are at dark cells of this side and none at light ones`;
  }
  if (dark === 0) {
    return `${all} are at light cells of this side and none at dark ones`;
  }
  return (
    `${dark} of the ${count} ${dark === 1 ? "is at a dark cell" : "are at dark cells"} of this side ` +
    `and ${light} ${light === 1 ? "is at a light one" : "are at light ones"}`
  );
};

const brokenEn = (broken: Broken): string => {
  switch (broken.kind) {
    case "too-many-lines":
      return `the framed cell in ${broken.cell} would have ${broken.lines} lines`;
    case "too-few-sides":
      return broken.left === 0
        ? `the loop would have no way into the framed cell in ${broken.cell}`
        : `the loop would have only one way into the framed cell in ${broken.cell}, and could not leave it again`;
    case "count-exceeded":
      return (
        `${broken.line} would be crossed ${times(broken.drawn)}` +
        (broken.before === 0
          ? ""
          : `, ${broken.before} of them drawn already (${broken.before === 1 ? "it glows" : "they glow"} in the picture)`) +
        ", which is too often"
      );
    case "count-out-of-reach": {
      const { line, drawn, open } = broken;
      const lines = drawn === 0 ? "no line" : `only ${many(drawn, "line")}`;
      const places =
        open === 0
          ? "no open place left"
          : `${drawn === 0 ? "only " : ""}${many(open, "open place")}`;
      return `${line} would have ${lines} across it and ${places}, which is not enough`;
    }
    case "early-loop":
      return `the loop through ${broken.cells} cells would be closed and miss the other ${broken.missed}`;
  }
};

const NAMES_EN: Record<Technique, string> = {
  "full-cell": "Full cell",
  "two-open-sides": "Two open sides",
  "no-early-loop": "No early loop",
  "line-count": "Exact count",
  "row-count": "Row or column count",
  "ways-through": "Ways through a cell",
  "two-ways-in": "Two ways in",
  "line-colours": "Colour count at a grid line",
  "area-colours": "Colour count of an area",
  "what-if": "What if?",
  "deep-what-if": "What if? (deep)",
};

const en: HintTexts = {
  names: NAMES_EN,

  cell: (row, column) => `row ${row}, column ${column}`,
  sideInRow: (row, left) =>
    `in row ${row} between columns ${left} and ${left + 1}`,
  sideInColumn: (column, upper) =>
    `in column ${column} between rows ${upper} and ${upper + 1}`,
  lineBetweenColumns: (left) =>
    `the grid line between columns ${left} and ${left + 1}`,
  lineBetweenRows: (upper) =>
    `the grid line between rows ${upper} and ${upper + 1}`,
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
    cell: (cell) => `Look at the lit cell in ${cell}.`,
    chain: (from, to) =>
      `Look at the lit chain of lines and at its two ends, in ${from} and in ${to}.`,
    line: (line) => `Look at ${line}.`,
    row: (row, column, beside) =>
      `Look at ${row} and the grid ${beside.length === 1 ? "line" : "lines"} ${
        column ? `to the ${beside.join(" and ")} of` : beside.join(" and ")
      } it.`,
    waysThrough: (cell) =>
      `Look at the lit cell in ${cell}, and at where its open sides lead.`,
    part: (cells) =>
      `Look at the ${many(cells, "lit cell")}. How can the loop get in and out?`,
    half: (line, half) =>
      `Look at ${line}, and count the dark and the light cells ${BESIDE_EN[half]} it.`,
    area: (area) =>
      `Look at the framed area (${area}), and count its dark and its light cells.`,
    side: (side, assumed, deep) =>
      `Look at the side marked “?”, ${side}. Suppose ${assumed === "line" ? "there were a line across it" : "it had an ×"}, and fill in what follows` +
      (deep
        ? ", step by step: in the end a rule is broken."
        : ": a rule is soon broken."),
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
        : `${head} is crossed ${times(drawn)} so far and needs ${many(count - drawn, "more crossing")}. `) +
      `Exactly ${open} ${places} on it ${open === 1 ? "is" : "are"} still open, so the loop crosses ${at}.`
    );
  },

  rowCount: ({
    row,
    column,
    cells,
    black,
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
      const what = count === null ? "edge of the board" : "grid line";
      return {
        short: `the one ${at} ${times(count ?? 0)}`,
        whole: count
          ? `has to cross the ${what} ${at} ${times(count)}`
          : `never crosses the ${what} ${at}`,
      };
    });
    // Of two grid lines that are crossed, the second one is just "the one".
    const both = crossed.every(([, count]) => count);
    const places = open === 1 ? "place" : "places";
    return (
      `Two lines meet in each of the ${cells} cells of ${row}${black ? " (black cells do not count)" : ""}, which makes ${2 * cells} line ends. ` +
      `The loop ${over.whole} and ${both ? under.short : under.whole}, which takes ${outside} of these ends. ` +
      (joins === 0
        ? `None is left for a line inside the ${name}, so `
        : `The other ${2 * cells - outside} belong to lines inside the ${name}. Each of those has two ends, so there ${joins === 1 ? "is" : "are"} ${many(joins, "line")}. `) +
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
    black,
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
    // The picture has a halo on the crossings of the colour that are drawn.
    const glow = `(${drawn === 1 ? "it glows" : "they glow"} in the picture)`;
    return (
      `The side ${BESIDE_EN[half]} ${line} has ${coloursEn(dark, light)}${black ? " (black cells do not count)" : ""}. ` +
      "Every cell has two lines, and a line between two of these cells joins a dark cell and a light one. " +
      (surplus === 0
        ? "So with as many dark cells as light ones, the crossings are shared evenly"
        : `So ${surplus} more ${more} ${surplus === 1 ? "cell means" : "cells mean"} ${2 * surplus} more crossings at ${more} cells than at ${fewer} ones`) +
      `: ${splitEn(count, at.dark, at.light)}. ` +
      (end === "reached"
        ? (need === 0
            ? "So "
            : `${drawn === 1 ? `The one at a ${colour} cell is` : `The ${drawn} at ${colour} cells are`} drawn already ${glow}, so `) +
          `the ${open === 1 ? "" : `${open} `}${places} still open at ${open === 1 ? `a ${colour} cell gets` : `${colour} cells get`} an ×.`
        : `At ${colour} cells ` +
          (drawn === 0
            ? ""
            : `${drawn} ${drawn === 1 ? "is" : "are"} drawn ${glow} and ${need - drawn} ${need - drawn === 1 ? "is" : "are"} missing, and `) +
          `exactly ${open} ${places} ${open === 1 ? "is" : "are"} still open, so ${allOf(open)}.`)
    );
  },

  areaColours: (area, { dark, light, black }, leaving) => {
    const surplus = Math.abs(dark - light);
    const [more, fewer] = dark > light ? ["dark", "light"] : ["light", "dark"];
    const { dark: atDark, light: atLight } = leaving;
    // Without a line yet, no line at all would keep the numbers equal too.
    const once = surplus === 0 && atDark.drawn === 0 && atLight.drawn === 0;
    /** What crosses the frame at the cells of one colour, and what that can become. */
    const soFar = ({ drawn, open }: Leaving, frame: string) =>
      (drawn === 0
        ? `no line crosses ${frame}${open > 0 ? " yet" : ""}`
        : drawn === 1
          ? `1 line crosses ${frame}`
          : `${drawn} lines cross ${frame}`) +
      ` and ${open === 0 ? "no side is" : open === 1 ? "1 side is" : `${open} sides are`} open` +
      // How many lines that can still become.
      (open === 0
        ? ""
        : drawn === 0
          ? `, so at most ${many(open, "line")}`
          : open === 1
            ? `, so ${drawn} or ${drawn + 1} lines`
            : `, so ${drawn} to ${drawn + open} lines`);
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
    // The picture has a halo on every line that crosses the frame.
    const crossing = atDark.drawn + atLight.drawn;
    const glow =
      crossing === 0
        ? ""
        : crossing === 1
          ? " The line that crosses its frame glows in the picture."
          : " The lines that cross its frame glow in the picture.";
    return (
      `The framed area (${area}) has ${coloursEn(dark, light)}${black ? " (black cells do not count)" : ""}. ` +
      "Lines inside it join a dark cell and a light one, so " +
      (surplus === 0
        ? "as many lines leave it at dark cells as at light ones"
        : `${2 * surplus} more lines leave it at ${more} cells than at ${fewer} ones`) +
      (once
        ? ", and at least 1 of each, since the loop has to get in and out"
        : "") +
      `.${glow} At dark cells ${soFar(atDark, "the frame")}; at light cells ${soFar(atLight, "it")}. ` +
      (surplus === 0
        ? `These numbers have to be equal, so each is ${atDark.need}. `
        : `With ${2 * surplus} more at ${more} cells, that leaves only one way: ${orNo(atDark.need, "line")} at dark cells and ${orNone(atLight.need)} at light ones. `) +
      `So ${decided.join(", and ")}.`
    );
  },

  whatIf: (side, assumed, rounds, broken) => {
    const gain = ({ technique, lines, crosses, line, place }: Gain) =>
      marksEn(lines, crosses) +
      (place === undefined ? "" : ` ${place}`) +
      ` by “${NAMES_EN[technique]}”` +
      (line === undefined ? "" : ` on ${line}`);
    return [
      `Suppose there were ${assumed === "line" ? "a line across" : "an × on"} the side marked “?”, ${side}.` +
        (rounds.length === 0 ? "" : " Then the numbered marks would follow:"),
      ...rounds.map((gains, i) => `${round(i)} ${gains.map(gain).join("; ")}.`),
      `${rounds.length === 0 ? "At once" : "In the end"} a rule is broken, where the picture is red: ${brokenEn(broken)}.`,
      `So the side marked “?” ${assumed === "line" ? "gets an ×" : "is a line"}.`,
    ].join("\n");
  },

  mistakesName: "Mistakes",
  mistakes: (lines, crosses) =>
    `${wrongEn(lines, crosses)} Remove ${lines + crosses === 1 ? "it" : "them"} before you go on.`,
  revealName: "No technique helps here",
  reveal: (side, mark) =>
    `None of the techniques leads on from here. This is one mark of the solution: ${markEn(mark)} ${side}.`,
  solvedName: "Solved",
  solved: "The loop is complete.",

  techniquesTitle: "Techniques",
  techniquesIntro:
    "These are the steps that the hints name. A puzzle can be solved with the techniques of its difficulty and of those before it: the easiest ones need only the first four.",
  techniquesList: "The techniques by difficulty",
  techniquesPictures:
    "In the pictures, yellow tints, bands and glows show where a hint makes you look, and the yellow lines and yellow × marks are what follows.",
  lessons: {
    "full-cell": [
      "The loop passes through every cell just once. So a cell that has two lines is finished, and each of its other sides gets an ×. The switch “Auto ×” does this for you.",
    ],
    "two-open-sides": [
      "The edge of the board, a wall, a black cell or an × blocks the way. A cell from which the loop can only go two ways must use both of them, so both are lines. The corners are a good place to start.",
    ],
    "no-early-loop": [
      "Never close a loop early: when the two ends of one chain of lines are neighbours, the side between them gets an ×, unless that line completes the whole loop.",
    ],
    "line-count": [
      "A grid line that has been crossed as often as its number says is crossed nowhere else: every other place on it gets an ×.",
      "And the other way round: when the places still open on it are exactly as many as the crossings it still needs, the loop crosses at every one of them.",
      "A place with a wall on it, or beside a black cell, is not open.",
    ],
    "row-count": [
      "Count the loop in pieces: one line joins two neighbouring cells. Two such lines meet in every cell, so a row (or a column) has twice as many line ends as it has cells, black cells not counted.",
      "Every crossing of the two grid lines beside the row takes one of these ends. The rest belong to the lines inside the row, two ends to each line, and that tells how many lines lie inside it.",
      "Both grid lines need a number for this; the edge of the board counts as 0. Then count the places in the row as you do on a grid line: once all its lines are drawn, the other places get an ×, and when only as many places are open as lines are missing, all of them are lines.",
    ],
    "ways-through": [
      "Look for a cell without a line that has three open sides. If two of them lead to the two ends of one chain of lines, the loop cannot take both, since that would close it early. So the third side is a line.",
    ],
    "two-ways-in": [
      "When only two sides join a part of the board to the rest, the loop has to go in through one and come out through the other, so both are lines. Look for parts that walls, black cells and × marks have almost cut off.",
    ],
    "line-colours": [
      "The cells are tinted like a checkerboard, and every line joins a dark cell and a light one.",
      "Take a grid line with a number, and look only at the cells on one side of it. Every one of them has two line ends. A line between two of these cells uses one end at a dark cell and one at a light cell. The ends that are left over belong to the lines that cross the grid line, one end for each crossing. So every crossing is at a dark cell or at a light cell of this side.",
      "If this side has the same number of dark and light cells, the same number of ends is left over at each colour: half of the crossings are at dark cells and half at light ones. If one colour has one cell more, there are two more crossings at that colour than at the other.",
      "Then count the places on the grid line colour by colour. Once the crossings at one colour are all drawn, every other place at a cell of that colour gets an ×. And when the places still open at that colour are exactly as many as the crossings that are missing there, the loop crosses at every one of them.",
    ],
    "area-colours": [
      "The same count works for any part of the board. If a part has the same number of dark and light cells, as many lines leave it at dark cells as at light ones. One dark cell more means two more lines at dark cells, two more mean four, and so on.",
      "It is most useful for a part where nearly every side of the outline is a line or an × already, and only one or two are still open: try a small block, or a row between two grid lines with numbers.",
    ],
    "what-if": [
      "Suppose that a side is a line, or that it has an ×, and fill in what follows from it with the easy techniques. If that soon breaks a rule, the opposite is true. Try it on a side that decides much around it.",
      "In the picture of such a hint, the marks with a number, dashed lines and thin × marks, are only a trial. The numbers give the order in which they follow, and only the marks that lead to the broken rule are shown. Red shows where the rule is broken in the end. “Apply” sets none of these marks: it sets the opposite of the mark with the “?”.",
    ],
    "deep-what-if": [
      "The same as “What if?”, but a rule is broken only after three or four rounds of filling in what follows. It is the last resort where nothing else helps, and only the hardest puzzles need it.",
    ],
  },
  splitLesson:
    "A click or tap on the number does this counting for you, for the side to the left of the grid line, or above it: it shows how many crossings there are at dark cells and how many at light ones, how many of them are drawn, and marks the places of each colour.",
};

// ----- Japanese -----

const BESIDE_JA: Record<Beside, string> = {
  above: "上",
  below: "下",
  left: "左",
  right: "右",
};

const BLOCKERS_JA: Record<Blocker, string> = {
  frame: "盤面の端",
  wall: "壁",
  black: "黒マス",
  cross: "×",
};

const COLOUR_JA: Record<Colour, string> = { dark: "濃い", light: "薄い" };

const markJa = (mark: StepMark) => (mark === "line" ? "線" : "×");

/** 「線が2本」「線が1本と×が2か所」 */
const marksJa = (lines: number, crosses: number) =>
  [
    ...(lines === 0 ? [] : [`線が${lines}本`]),
    ...(crosses === 0 ? [] : [`×が${crosses}か所`]),
  ].join("と");

/** 「まちがっている線が1本、×が2か所あります」 */
const wrongJa = (lines: number, crosses: number) =>
  `まちがっている${[
    ...(lines === 0 ? [] : [`線が${lines}本`]),
    ...(crosses === 0 ? [] : [`×が${crosses}か所`]),
  ].join("、")}あります`;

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
        ? `枠で囲んだ${broken.cell}のマスは、通れる辺がなくなります`
        : `枠で囲んだ${broken.cell}のマスは、通れる辺が1本だけになり、輪が通り抜けられません`;
    case "count-exceeded":
      return (
        `${broken.line}を、` +
        (broken.before === 0
          ? ""
          : `もう引いてある${broken.before}回（図で光っている線）と合わせて`) +
        `${broken.drawn}回横切ることになり、数字より多くなってしまいます`
      );
    case "count-out-of-reach": {
      const { line, drawn, open } = broken;
      const left =
        open === 0
          ? `線が${drawn === 0 ? "ないまま" : `${drawn}本だけで`}、横切れる場所がもう残っておらず`
          : drawn === 0
            ? `線がまだなく、横切れる場所も${open}か所だけになり`
            : `線が${drawn}本、まだ横切れる場所が${open}か所だけになり`;
      return `${line}は、${left}、数字に足りません`;
    }
    case "early-loop":
      return `赤で示した${broken.cells}マスだけで輪が閉じてしまい、残りの${broken.missed}マスを通れません`;
  }
};

const NAMES_JA: Record<Technique, string> = {
  "full-cell": "線が2本のマス",
  "two-open-sides": "通れる辺が2本だけ",
  "no-early-loop": "早すぎる輪",
  "line-count": "数がちょうど合う",
  "row-count": "行・列の数え上げ",
  "ways-through": "マスの通り方",
  "two-ways-in": "出入口は2つ",
  "line-colours": "市松の数え上げ（格子線）",
  "area-colours": "市松の数え上げ（範囲）",
  "what-if": "仮定",
  "deep-what-if": "仮定（深読み）",
};

const ja: HintTexts = {
  names: NAMES_JA,

  cell: (row, column) => `${row}行${column}列`,
  sideInRow: (row, left) => `${row}行目の${left}列目と${left + 1}列目の間`,
  sideInColumn: (column, upper) =>
    `${column}列目の${upper}行目と${upper + 1}行目の間`,
  lineBetweenColumns: (left) => `${left}列目と${left + 1}列目の間の格子線`,
  lineBetweenRows: (upper) => `${upper}行目と${upper + 1}行目の間の格子線`,
  lineWithCountAt: (vertical, count, index) => {
    const unit = vertical ? "列" : "行";
    return `数字${count}の格子線（${index}${unit}目と${index + 1}${unit}目の間）`;
  },
  row: (column, number) => `${number}${column ? "列" : "行"}目`,
  rectangle: (top, bottom, left, right) => {
    const span = (what: string, from: number, to: number) =>
      from === to ? `${from}${what}目` : `${from}〜${to}${what}目`;
    return `${span("行", top, bottom)}の${span("列", left, right)}`;
  },
  part: (cells) => `${cells}マス`,

  pointers: {
    cell: (cell) => `光っているマス（${cell}）を見てください。`,
    chain: (from, to) =>
      `光っているひとつながりの線と、その両端（${from}と${to}のマス）を見てください。`,
    line: (line) => `${line}を見てください。`,
    row: (row, _, beside) =>
      `${row}と、その${beside.map((side) => BESIDE_JA[side]).join("")}の格子線を見てください。`,
    waysThrough: (cell) =>
      `光っているマス（${cell}）を見てください。まだ通れる辺は、どこへつながっているでしょうか。`,
    part: (cells) =>
      `光っている${cells}マスを見てください。輪はどこから出入りできるでしょうか。`,
    half: (line, half) =>
      `${line}を見てください。その${BESIDE_JA[half]}側にある濃いマスと薄いマスを数えてみましょう。`,
    area: (area) =>
      `枠で囲んだ範囲（${area}）を見てください。濃いマスと薄いマスを数えてみましょう。`,
    side: (side, assumed, deep) =>
      `「?」の辺（${side}）を見てください。ここが${markJa(assumed)}だと仮定して、決まるところを順にうめていきます。` +
      (deep
        ? "何段階か進むと、ルールに反するところが出ます。"
        : "すると、すぐにルールに反するところが出ます。"),
  },

  fullCell: (cell, open) =>
    `${cell}のマスには、もう線が2本入っています。輪はどのマスも1回しか通らないので、残りの辺（${open}本）は×です。`,

  twoOpenSides: (cell, blockers, open) => {
    const because = blockersIn(BLOCKERS_JA, blockers)
      .map(([name]) => name)
      .join("と");
    return (
      `${cell}のマスには、通れる辺が2本しかありません` +
      (because === "" ? "。" : `（${because}がある方向へは進めません）。`) +
      "輪はその両方を通るので、" +
      (open === 1 ? "まだ決まっていないほうの辺も線です。" : "2本とも線です。")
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
    black,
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
          count === null
            ? `盤面の${BESIDE_JA[beside]}の端`
            : `${BESIDE_JA[beside]}の格子線`,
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
      `${row}の${cells}マス${black ? "（黒マスは数えません）" : ""}には線が2本ずつ入るので、線の端が全部で${2 * cells}個あります。` +
      `輪は${over}ので、そのうち${outside}個は外へ出る線の端です。` +
      (joins === 0
        ? `これで全部なので、${name}の中には線がありません。`
        : `残りの${2 * cells - outside}個は${name}の中の線の端で、1本に2個ずつなので、線は${joins}本です。`) +
      (end === "reached"
        ? (joins === 0 ? "だから、" : `その${joins}本はもう引いてあるので、`) +
          `${name}の中の残りの場所（${open}か所）は×です。`
        : (drawn === 0
            ? "引ける場所も"
            : `いま${drawn}本あり、あと${joins - drawn}本必要で、引ける場所も`) +
          `ちょうど${open}か所なので、${placesJa(open)}。`)
    );
  },

  waysThrough: (cell, cells, missed) =>
    `${cell}のマスで、まだ通れる辺は3本です。そのうち2本は、光っているひとつながりの線の両端につながっています。その両方を通ると、${cells}マスだけで輪が閉じてしまい、残りの${missed}マスを通れません。残りの1本は必ず通るので、線です。`,

  twoWaysIn: (cells, others, open) =>
    `光っている${cells}マスと残りの${others}マスをつなぐ辺は、2本しかありません。輪は片方から入って、もう片方から出るしかないので、` +
    (open === 1 ? "まだ決まっていないほうの辺も線です。" : "2本とも線です。"),

  lineColours: ({
    line,
    count,
    half,
    dark,
    light,
    black,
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
    // The picture has a halo on the crossings of the colour that are drawn.
    const glow = "（図で光っている線）";
    return (
      `${line}の${BESIDE_JA[half]}側には、濃いマスが${dark}個、薄いマスが${light}個あります${black ? "（黒マスは数えません）" : ""}。` +
      "どのマスにも線は2本入り、この中のマスどうしを結ぶ線は、濃いマスと薄いマスを1個ずつつなぎます。" +
      (surplus === 0
        ? "濃いマスと薄いマスが同じ数なので、濃いマスから横切る回数と、薄いマスから横切る回数も同じです。"
        : `${more}マスが${surplus}個多いので、${more}マスから横切る回数のほうが${2 * surplus}回多くなります。`) +
      `つまり、${count}回のうち、濃いマスからが${at[0]}回、薄いマスからが${at[1]}回です。` +
      (end === "reached"
        ? (need === 0
            ? "だから、"
            : `${name}マスからの${drawn}回${glow}はもう引いてあるので、`) +
          `${name}マスから横切る残りの場所（${open}か所）は×です。`
        : (drawn === 0
            ? `${name}マスからまだ横切れる場所も`
            : `${name}マスからは、いま${drawn}回横切っていて${glow}、あと${need - drawn}回必要です。${name}マスからまだ横切れる場所も`) +
          `ちょうど${open}か所なので、${placesJa(open)}。`)
    );
  },

  areaColours: (area, { dark, light, black }, leaving) => {
    const surplus = Math.abs(dark - light);
    const more = COLOUR_JA[dark > light ? "dark" : "light"];
    const { dark: atDark, light: atLight } = leaving;
    const once = surplus === 0 && atDark.drawn === 0 && atLight.drawn === 0;
    /** What crosses the frame at the cells of one colour, and what that can become. */
    const soFar = (colour: Colour) => {
      const { drawn, open } = leaving[colour];
      const from = `${COLOUR_JA[colour]}マスからは、`;
      if (open === 0) {
        return drawn === 0
          ? `${from}枠を越える線も未定の辺もありません。`
          : `${from}${drawn}本が枠を越えていて、未定の辺はありません。`;
      }
      return drawn === 0
        ? `${from}枠を越える線がまだなく、未定の辺が${open}本なので、多くても${open}本です。`
        : `${from}いま${drawn}本が枠を越えていて、未定の辺が${open}本なので、` +
            (open === 1
              ? `${drawn}本か${drawn + 1}本です。`
              : `${drawn}〜${drawn + open}本です。`);
    };
    const decided = (["dark", "light"] as const).flatMap((colour) => {
      const { case: end } = leaving[colour];
      return end === null
        ? []
        : [
            `${COLOUR_JA[colour]}マスの未定の辺は${end === "reached" ? "×" : "線"}`,
          ];
    });
    // The picture has a halo on every line that crosses the frame.
    const glow =
      atDark.drawn + atLight.drawn === 0
        ? ""
        : "枠を越えている線は、図で光っています。";
    return (
      `枠で囲んだ範囲（${area}）には、濃いマスが${dark}個、薄いマスが${light}個あります${black ? "（黒マスは数えません）" : ""}。` +
      "中の線は濃いマスと薄いマスをつなぐので、" +
      (surplus === 0
        ? "濃いマスから外へ出る線と薄いマスから外へ出る線は同じ本数です。"
        : `外へ出る線は、${more}マスからのほうが${2 * surplus}本多くなります。`) +
      (once ? "輪は必ず出入りするので、どちらも1本以上です。" : "") +
      `${glow}${soFar("dark")}${soFar("light")}` +
      (surplus === 0
        ? `同じ本数になるのは、どちらも${atDark.need}本のときだけです。`
        : `${more}マスからのほうが${2 * surplus}本多くなるのは、濃いマスからが${atDark.need}本、薄いマスからが${atLight.need}本のときだけです。`) +
      `だから、${decided.join("、")}です。`
    );
  },

  whatIf: (side, assumed, rounds, broken) => {
    const gain = ({ technique, lines, crosses, line, place }: Gain) =>
      (line === undefined ? "" : `${line}の`) +
      `「${NAMES_JA[technique]}」で${marksJa(lines, crosses)}` +
      (place === undefined ? "" : `（${place}）`);
    return [
      `「?」の辺（${side}）が${markJa(assumed)}だと仮定します。` +
        (rounds.length === 0 ? "" : "すると、番号の順に次のように決まります。"),
      ...rounds.map(
        (gains, i) => `${round(i)} ${gains.map(gain).join("、")}。`,
      ),
      `${rounds.length === 0 ? "すると、それだけで" : "その結果、"}赤いところでルールに反します。${brokenJa(broken)}。`,
      `だから、「?」の辺は${markJa(assumed === "line" ? "cross" : "line")}です。`,
    ].join("\n");
  },

  mistakesName: "まちがいがあります",
  mistakes: (lines, crosses) =>
    `${wrongJa(lines, crosses)}（点線の丸で囲んであります）。先に消しておきましょう。`,
  revealName: "使える手筋がありません",
  reveal: (side, mark) =>
    `ここからは、どの手筋を使っても先へ進めません。代わりに、解答の${markJa(mark)}を1つだけお見せします（${side}）。`,
  solvedName: "完成",
  solved: "輪は完成しています。",

  techniquesTitle: "手筋",
  techniquesIntro:
    "ヒントに出てくる手筋です。どの問題も、その難易度までの手筋だけで解けます。いちばんやさしい問題なら、はじめの4つで足ります。",
  techniquesList: "難易度ごとの手筋",
  techniquesPictures:
    "図の黄色く光っているところがヒントで見る場所で、黄色い線や×が、そこから決まるものです。",
  lessons: {
    "full-cell": [
      "輪はどのマスも1回しか通りません。線が2本入ったマスはもう完成なので、残りの辺はすべて×になります。「×を自動でつける」をオンにしておくと、この×は自動でつきます。",
    ],
    "two-open-sides": [
      "盤面の端・壁・黒マス・×がある方向へは進めません。通れる辺が2本しか残っていないマスは、その2本とも線になります。まずは四隅を見てみましょう。",
    ],
    "no-early-loop": [
      "輪を早く閉じすぎてはいけません。ひとつながりの線の両端がとなり合っているとき、そのあいだの辺は×です（その1本で輪全体が完成する場合を除きます）。",
    ],
    "line-count": [
      "数字と同じ回数だけ横切った格子線は、もうほかの場所では横切れません。残りの場所はすべて×です。",
      "逆に、まだ横切れる場所の数が、足りない回数とちょうど同じなら、輪はその全部で横切ります。",
      "壁のある場所や、黒マスに接する場所は横切れないので、場所の数には入れません。",
    ],
    "row-count": [
      "ここでは、となり合う2マスを結ぶ線を「1本」と数えます。どのマスにも線は2本入るので、行（または列）にある線の端の数は、黒マス以外のマスの数の2倍です。",
      "両側の格子線を1回横切るたびに、この端を1個使います。残った端は行の中の線のもので、線1本に2個ずつあるので、行の中に線が何本あるかがわかります。",
      "両側の格子線に数字があるときに使えます（盤面の端は0回と数えます）。本数がわかれば、格子線の数字と同じように数えます。その本数がもう引いてあれば残りの場所は×で、足りない本数と引ける場所の数が同じなら、その全部が線です。",
    ],
    "ways-through": [
      "まだ線がなく、通れる辺が3本あるマスを探します。そのうち2本がひとつながりの線の両端につながっていたら、その両方を通ることはできません。輪が早く閉じてしまうからです。だから、残りの1本は必ず線になります。",
    ],
    "two-ways-in": [
      "盤面のある部分が残りの部分と2本の辺でしかつながっていないとき、輪は片方から入ってもう片方から出るしかないので、その2本は線になります。壁・黒マス・×でほとんど囲まれた部分を探してみましょう。",
    ],
    "line-colours": [
      "マスは市松模様に色分けされていて、どの線も濃いマスと薄いマスをつなぎます。",
      "数字のある格子線を1本選び、その片側にあるマスだけを見ます。どのマスにも線の端は2個あります。片側のマスどうしを結ぶ線は、濃いマスの端と薄いマスの端を1個ずつ使います。残った端は、格子線を横切る線のものです。つまり、横切る線はどれも、片側の濃いマスか薄いマスのどちらかから出ています。",
      "片側の濃いマスと薄いマスが同じ数なら、残る端の数も同じなので、濃いマスから横切る回数と、薄いマスから横切る回数は同じです。どちらかの色のマスが1個多ければ、その色のマスから横切る回数が、もう一方より2回多くなります。",
      "あとは、格子線の上の場所を色ごとに数えます。片方の色のマスからの回数がもう引いてあれば、その色のマスから横切れる残りの場所は×です。足りない回数と残りの場所の数が同じなら、その全部が線です。",
    ],
    "area-colours": [
      "同じ数え方は、盤面のどんな範囲にも使えます。範囲の中の濃いマスと薄いマスが同数なら、濃いマスから外へ出る線と、薄いマスから外へ出る線は同じ本数です。濃いマスが1個多ければ、濃いマスからのほうが2本多く、2個多ければ4本多くなります。",
      "輪郭のほとんどがもう線か×で決まっていて、未定の辺が1〜2本だけ残っている範囲で役に立ちます。小さなブロックや、数字のある2本の格子線にはさまれた行で試してみましょう。",
    ],
    "what-if": [
      "ある辺を線（または×）だと仮定して、やさしい手筋で決まるところをうめていきます。すぐにルールに反するところが出たら、その辺は仮定の逆です。まわりがたくさん決まりそうな辺で試してみましょう。",
      "このヒントの図では、番号のついた点線と×は、仮に置いてみたものです。番号は決まっていく順番で、ルールに反するところへたどり着くのに必要なものだけを出しています。赤いところが、最後にルールに反する場所です。「書き込む」を押しても、これらは盤面に入りません。入るのは、「?」の辺の仮定の逆（線なら×、×なら線）だけです。",
    ],
    "deep-what-if": [
      "考え方は「仮定」と同じですが、決まるところをうめる作業を3〜4回くり返して、ようやくルールに反するところが出ます。ほかの手筋では進めないときの最後の手段で、必要になるのは、いちばんむずかしい問題だけです。",
    ],
  },
  splitLesson:
    "数字をクリック（タップ）すると、この数え上げを代わりにしてくれます。格子線の左側（横の線なら上側）のマスについて、濃いマスから何回、薄いマスから何回横切るか、そのうち何回がもう引いてあるかを表示し、それぞれの場所に印をつけます。",
};

/** The texts of the hints by language. */
export const HINT_TEXTS: Record<Lang, HintTexts> = { en, ja };
