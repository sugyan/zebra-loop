import type { StepMark, Technique } from "../engine/hint";
import type { Beside, Blocker, Broken, Gain, Leaving, Messages } from "./types";

/* The texts in English. This file stands alone: all that it imports is types. */

/** "1 line", "2 lines". */
const counted = (count: number, one: string, more = `${one}s`) =>
  `${count} ${count === 1 ? one : more}`;

const capital = (text: string) => text[0].toUpperCase() + text.slice(1);

/** The number of a round of a what-if, as it stands on the marks in the picture. */
const round = (index: number) => "①②③④⑤⑥⑦⑧⑨"[index] ?? `${index + 1}.`;

/** "2 lines", or "no line". */
const orNo = (count: number, one: string) =>
  count === 0 ? `no ${one}` : counted(count, one);

/** "2", or "none". */
const orNone = (count: number) => (count === 0 ? "none" : `${count}`);

const often = (count: number) =>
  ["never", "once", "twice"][count] ?? `${count} times`;

/** What `count` things all are, after a sentence that has counted them. */
const allOf = (count: number) =>
  count === 1
    ? "it is a line"
    : count === 2
      ? "both are lines"
      : "all are lines";

const BESIDE: Record<Beside, string> = {
  above: "above",
  below: "below",
  left: "to the left of",
  right: "to the right of",
};

const BLOCKERS: Record<Blocker, [one: string, more: string]> = {
  frame: ["the edge of the board", "the edge of the board"],
  wall: ["a wall", "walls"],
  black: ["a black cell", "black cells"],
  cross: ["an ×", "× marks"],
};

/** "a wall and an ×", "× marks"; the order is that of `BLOCKERS`. */
const blockersText = (blockers: readonly Blocker[]) =>
  (Object.keys(BLOCKERS) as Blocker[])
    .flatMap((kind) => {
      const count = blockers.filter((blocker) => blocker === kind).length;
      const [one, more] = BLOCKERS[kind];
      return count === 0 ? [] : [count === 1 ? one : more];
    })
    .join(" and ");

const markText = (mark: StepMark) => (mark === "line" ? "a line" : "an ×");

/** "a line", "2 lines and an ×", "3 × marks". */
const marksText = (lines: number, crosses: number) =>
  [
    ...(lines === 0 ? [] : [lines === 1 ? "a line" : `${lines} lines`]),
    ...(crosses === 0 ? [] : [crosses === 1 ? "an ×" : `${crosses} × marks`]),
  ].join(" and ");

/** "1 line and 2 × marks on the board are wrong." and where to find them. */
const wrongText = (lines: number, crosses: number) => {
  const what = [
    ...(lines === 0 ? [] : [counted(lines, "line")]),
    ...(crosses === 0 ? [] : [counted(crosses, "×", "× marks")]),
  ].join(" and ");
  const one = lines + crosses === 1;
  return (
    `${what} on the board ${one ? "is" : "are"} wrong. ` +
    (one ? "A dashed ring marks it." : "Dashed rings mark them.")
  );
};

/** "2 dark cells and 1 light one". */
const coloursText = (dark: number, light: number) =>
  `${counted(dark, "dark cell")} and ${light} light ${light === 1 ? "one" : "ones"}`;

/**
 * How the crossings of a grid line are shared between the two colours, after
 * a sentence that has named the crossings.
 */
const splitText = (count: number, dark: number, light: number) => {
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

const brokenText = (broken: Broken): string => {
  switch (broken.kind) {
    case "too-many-lines":
      return `the framed cell in ${broken.cell} would have ${broken.lines} lines`;
    case "too-few-sides":
      return broken.left === 0
        ? `the loop would have no way into the framed cell in ${broken.cell}`
        : `the loop would have only one way into the framed cell in ${broken.cell}, and could not leave it again`;
    case "count-exceeded":
      return (
        `${broken.line} would be crossed ${often(broken.drawn)}` +
        (broken.before === 0
          ? ""
          : `, ${broken.before} of them drawn already (${broken.before === 1 ? "it glows" : "they glow"} in the picture)`) +
        ", which is too often"
      );
    case "count-out-of-reach": {
      const { line, drawn, open } = broken;
      const lines = drawn === 0 ? "no line" : `only ${counted(drawn, "line")}`;
      const places =
        open === 0
          ? "no open place left"
          : `${drawn === 0 ? "only " : ""}${counted(open, "open place")}`;
      return `${line} would have ${lines} across it and ${places}, which is not enough`;
    }
    case "early-loop":
      return `the loop through ${broken.cells} cells would be closed and miss the other ${broken.missed}`;
  }
};

const NAMES: Record<Technique, string> = {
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

/**
 * The texts of the player, in English. A host that shows another language, or
 * other words, passes its own as `messages`, and can start from these.
 */
export const defaultMessages: Messages = {
  title: "Zebra Loop",
  howToPlay: "How to play",
  newPuzzle: "New puzzle",
  nextPuzzle: "Next puzzle",
  board: (n) => `Board, ${n}×${n}`,
  tallyNote: "A number like 2/4 means: 2 of its 4 crossings are drawn.",

  size: "Size",
  difficulty: "Difficulty",
  difficulties: {
    easy: "Easy",
    medium: "Medium",
    hard: "Hard",
    expert: "Expert",
    master: "Master",
  },
  seed: "Seed",
  seedRandom: "random",
  generate: "Generate",
  generating: "Generating…",
  seedOf: (seed) => `Seed: ${seed}`,
  lastSeed: (seed) => `Last seed: ${seed}`,
  seedInvalid:
    "A seed is a whole number from 0 to 18446744073709551615. Leave the field empty for a random one.",
  generateFailed:
    "The puzzle could not be generated. Try again, or reload the page.",
  notExact: (asked, has) =>
    `No ${asked.toLowerCase()} puzzle was found for this seed; this one is ${has.toLowerCase()}.`,

  autoCrosses: "Auto ×",
  autoCrossesNote:
    "The faint × marks are automatic: they go on the remaining sides of a cell that has two lines.",

  undo: "Undo",
  redo: "Redo",
  reset: "Reset",
  check: "Check",
  hint: "Hint",
  used: (times) => `Used ${times} ${times === 1 ? "time" : "times"}`,

  help: "Drag to draw, drag back to shorten. Click (tap) between two cells for an ×. Click a line or an × to erase it, or drag along the line again.",
  helpTouch:
    "Drag to draw, drag back to shorten. Tap between two cells for an ×. Tap a line or an × to erase it, or drag along the line again.",
  solved: "Solved!",
  resetDone: "Board reset. Undo brings the lines and × marks back.",
  resetTitle: "Reset the board?",
  resetMessage: "All lines and × marks go away. Undo brings them back.",
  leaveTitle: "Start a new puzzle?",
  leaveMessage: "The lines and × marks on this board will be lost.",
  leaveConfirm: "New puzzle",
  cancel: "Cancel",
  checkNone: "Nothing on the board is wrong so far.",
  checkSome: (lines, crosses) => {
    const count = (many: number, one: string, more: string) =>
      many === 0 ? [] : [`${many} ${many === 1 ? one : more}`];
    const what = [
      ...count(lines, "line", "lines"),
      ...count(crosses, "×", "× marks"),
    ].join(" and ");
    return lines + crosses === 1
      ? `${what} on the board is wrong. A dashed ring marks it.`
      : `${what} on the board are wrong. Dashed rings mark them.`;
  },
  noHint: "There is no hint for this board.",
  showWhy: "Show why",
  apply: "Apply",
  takeOff: "Remove",
  loopBroken: "The loop is closed, but it breaks a rule (shown in red).",

  splitLead: (line) => `${line[0].toUpperCase()}${line.slice(1)}, by colour:`,
  splitKind: (vertical, dark) =>
    `${dark ? "dark" : "light"} cell ${vertical ? "on the left" : "above"}: `,

  ruleBroken: "Red shows a broken rule.",
  ruleCrowded: (cells) =>
    cells === 1
      ? "The cell tinted red has too many lines."
      : "The cells tinted red have too many lines.",
  ruleEarly: "A loop closes before every cell is visited.",
  ruleNumberOver: (lines) =>
    lines === 1
      ? "A red grid line is crossed too often."
      : `${lines} red grid lines are crossed too often.`,
  ruleNumberShort: (lines) =>
    lines === 1
      ? "A red grid line has too few places left for its number."
      : `${lines} red grid lines have too few places left for their numbers.`,
  sentenceGap: " ",
  nameGap: ": ",

  aboutTechnique: (name) => `About “${name}”`,

  close: "Close",
  gotIt: "Got it",
  contents: "Contents",
  rules: {
    title: "Rules",
    loop: "Draw one closed loop that passes through every cell exactly once; black cells, where a board has them, are left out. The line runs from the centre of a cell to the centre of a neighbouring cell: up, down, left or right.",
    wall: "The loop cannot cross a wall (thick line).",
    count:
      "A number outside the grid tells how many times the loop crosses that grid line, counted along the whole line from one edge of the board to the other.",
    noCount: "Grid lines without a number can have any count.",
    unique:
      "Every puzzle has exactly one solution, and it can be found by reasoning alone.",
    checkerboard:
      "The cells are tinted like a checkerboard. That is no rule, only a help for counting, which the techniques for the harder puzzles use.",
    example: "A puzzle with one wall and five numbers",
    exampleSolved:
      "The same puzzle solved: the loop crosses the grid line with the 4 at four places, and the one with the 6 at all six",
    black:
      "Some boards have black cells. There the loop passes through every cell except the black ones exactly once and never enters a black cell.",
    blackExample: "A solved puzzle with two black cells",
  },
  controls: {
    title: "Controls",
    line: "Draw a line",
    lineText:
      "Drag through the cells, with a finger or the mouse. Going back the way you came takes back the last steps of the drag. A line also takes the place of an ×.",
    erase: "Erase a line",
    eraseText:
      "Let go and drag along the line again, or click (tap) a side, the border between two cells, to erase the line just there. A drag erases only where there is a line already all the way along it: otherwise it draws the pieces that are missing and keeps the others. Here too, going back takes back the last steps.",
    cross: "Set an ×",
    crossText:
      "Click (tap) a side to note that the loop does not cross it. Click again to take the × away. With a mouse, a right-click puts an × in place of a line too.",
    autoCross: "Automatic ×",
    autoCrossText:
      "Once a cell has two lines, its remaining sides get a faint ×. The switch “Auto ×” turns this off and on.",
    tally: "2/4 beside the board",
    tallyText:
      "Two of the four crossings are drawn. The number turns grey when all of them are drawn.",
    split: "A number",
    splitText:
      "Click (tap) a number outside the grid to see how its crossings split by the colour of the cells: ● where the cell left of the grid line is dark (the cell above it, for a line between rows), ○ where it is light. Click it again to close it.",
    red: "Red",
    redText:
      "Red shows a broken rule: a cell that has more than two lines (the cell is tinted, and its lines are red), a loop that closes before every cell is visited, or a number that can no longer be met. A wall or a black cell that is in the way of your line flashes red.",
    undoText: "One step back or forward. A whole drag is one step.",
    resetText: "Takes all lines and × marks away. Undo brings them back.",
    checkText:
      "Compares your lines and × marks with the solution. A dashed ring marks what is wrong: a line that is not in the solution, or an × where the loop runs. What you have not marked yet is not judged.",
    hintText:
      "Shows the easiest step that can be worked out from the board as it is. First it only shows where to look. “Show why”, or “Hint” once more, gives the reason with the marks that follow, and “Apply” sets them. If a line or an × on the board is wrong, the hint says so instead. The name of the technique at the top of a hint opens its explanation under “Techniques”. The small number on “Check” and on “Hint” counts how often you have used them in this puzzle.",
    keys: "Keyboard",
    keysText:
      "The board can be played by key too. Click it first, or go to it with Tab. While you use the keys, four corners mark the cell you are in.",
    moveKeys: "Arrow key",
    moveKeysText:
      "Goes to the next cell. Walls and black cells do not stop you.",
    lineKeys: "Shift + arrow key",
    lineKeysText:
      "Draws a line into the next cell and goes there, or erases the line that is there already.",
    crossKeys: "X, then an arrow key",
    crossKeysText:
      "Sets an × on the side in that direction. An × or a line that is there goes away. After X, arrows in the cell show that a direction is awaited. Esc ends that.",
    splitKeys: "C, then an arrow key",
    splitKeysText:
      "Splits the number of the grid line on that side of the cell by colour, as a click on the number does, or ends that. After C, arrows in the cell show that a direction is awaited. Esc ends that.",
    escapeKeys: "Esc",
    escapeKeysText: "Closes a hint that is open.",
    undoKeys: "Undo and Redo by key",
    undoKeysText:
      "Ctrl+Z is Undo, and Ctrl+Y or Shift+Ctrl+Z is Redo (on a Mac Cmd+Z and Shift+Cmd+Z).",
  },
  speech: {
    help: "Arrow keys move from cell to cell. Shift with an arrow key draws a line into the next cell, or erases the one that is there. X and then an arrow key sets a cross on the side in that direction, or takes it away. Ctrl+Z is Undo.",
    helpSplit:
      "C and then an arrow key splits the number of the grid line on that side by colour, or ends that.",
    counts: "Numbers outside the grid:",
    countBetweenColumns: (left, count) =>
      `Between columns ${left} and ${left + 1}: ${count}.`,
    countBetweenRows: (upper, count) =>
      `Between rows ${upper} and ${upper + 1}: ${count}.`,

    cell: (row, column) => `Row ${row}, column ${column}.`,
    blackCell: "Black cell.",
    dirs: { N: "up", E: "right", S: "down", W: "left" },
    comma: ", ",
    and: " and ",
    lines: (many, where) => `${many === 1 ? "Line" : "Lines"} ${where}.`,
    crosses: (many, where) => `${many === 1 ? "Cross" : "Crosses"} ${where}.`,
    walls: (many, where) => `${many === 1 ? "Wall" : "Walls"} ${where}.`,
    blackCells: (many, where) =>
      `${many === 1 ? "Black cell" : "Black cells"} ${where}.`,
    edges: (_, where) => `Edge of the board ${where}.`,

    lineDrawn: (where) => `Line drawn ${where}.`,
    lineErased: (where) => `Line erased ${where}.`,
    crossSet: (where) => `Cross set ${where}.`,
    crossErased: (where) => `Cross erased ${where}.`,
    undone: "Undone.",
    redone: "Redone.",
    splitEnded: "Split closed.",
    crossWaits: "Cross: choose a side with an arrow key.",
    crossCancelled: "Cross cancelled.",
    splitWaits: "Split: choose a grid line with an arrow key.",
    splitCancelled: "Split cancelled.",
    noCell: (where) => `No cell ${where}.`,
    wallInTheWay: (where) => `Not possible: wall ${where}.`,
    blackInTheWay: (where) => `Not possible: black cell ${where}.`,
    inBlackCell: "Not possible: this is a black cell.",
    noSplit: "The grid line there has no number that can be split.",
  },

  hints: {
    names: NAMES,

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
    part: (cells) => counted(cells, "cell"),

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
        `Look at the ${counted(cells, "lit cell")}. How can the loop get in and out?`,
      half: (line, half) =>
        `Look at ${line}, and count the dark and the light cells ${BESIDE[half]} it.`,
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
      const because = blockersText(blockers);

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
      `The lit chain of lines joins ${cells} cells, and its two ends are neighbours. A line between them, ${side}, would close a loop that misses the other ${counted(missed, "cell")}. So this side gets an ×.`,

    lineCount: (line, count, { drawn, open, case: end }) => {
      const places = open === 1 ? "place" : "places";
      const head = capital(line);
      if (end === "reached") {
        return (
          (count === 0
            ? `${head} is never crossed. `
            : `${head} is crossed ${often(drawn)} already, as often as its number says. `) +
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
          ? `${head} has to be crossed ${often(count)}. `
          : `${head} is crossed ${often(drawn)} so far and needs ${counted(count - drawn, "more crossing")}. `) +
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
          short: `the one ${at} ${often(count ?? 0)}`,
          whole: count
            ? `has to cross the ${what} ${at} ${often(count)}`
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
          : `The other ${2 * cells - outside} belong to lines inside the ${name}. Each of those has two ends, so there ${joins === 1 ? "is" : "are"} ${counted(joins, "line")}. `) +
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
      `Only two sides join the ${counted(cells, "lit cell")} to the other ${others}. The loop has to go in through one and come out through the other, ` +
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
      const [more, fewer] =
        dark > light ? ["dark", "light"] : ["light", "dark"];
      const at = {
        [colour]: need,
        [colour === "dark" ? "light" : "dark"]: count - need,
      };
      const places = open === 1 ? "place" : "places";
      // The picture has a halo on the crossings of the colour that are drawn.
      const glow = `(${drawn === 1 ? "it glows" : "they glow"} in the picture)`;
      return (
        `The side ${BESIDE[half]} ${line} has ${coloursText(dark, light)}${black ? " (black cells do not count)" : ""}. ` +
        "Every cell has two lines, and a line between two of these cells joins a dark cell and a light one. " +
        (surplus === 0
          ? "So with as many dark cells as light ones, the crossings are shared evenly"
          : `So ${surplus} more ${more} ${surplus === 1 ? "cell means" : "cells mean"} ${2 * surplus} more crossings at ${more} cells than at ${fewer} ones`) +
        `: ${splitText(count, at.dark, at.light)}. ` +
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
      const [more, fewer] =
        dark > light ? ["dark", "light"] : ["light", "dark"];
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
            ? `, so at most ${counted(open, "line")}`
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
        `The framed area (${area}) has ${coloursText(dark, light)}${black ? " (black cells do not count)" : ""}. ` +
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
        marksText(lines, crosses) +
        (place === undefined ? "" : ` ${place}`) +
        ` by “${NAMES[technique]}”` +
        (line === undefined ? "" : ` on ${line}`);
      return [
        `Suppose there were ${assumed === "line" ? "a line across" : "an × on"} the side marked “?”, ${side}.` +
          (rounds.length === 0 ? "" : " Then the numbered marks would follow:"),
        ...rounds.map(
          (gains, i) => `${round(i)} ${gains.map(gain).join("; ")}.`,
        ),
        `${rounds.length === 0 ? "At once" : "In the end"} a rule is broken, where the picture is red: ${brokenText(broken)}.`,
        `So the side marked “?” ${assumed === "line" ? "gets an ×" : "is a line"}.`,
      ].join("\n");
    },

    mistakesName: "Mistakes",
    mistakes: (lines, crosses) =>
      `${wrongText(lines, crosses)} Remove ${lines + crosses === 1 ? "it" : "them"} before you go on.`,
    revealName: "No technique helps here",
    reveal: (side, mark) =>
      `None of the techniques leads on from here. This is one mark of the solution: ${markText(mark)} ${side}.`,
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
  },
};
