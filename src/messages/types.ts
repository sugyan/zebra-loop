import type { Case, Colour, StepMark, Technique } from "../engine/hint";
import type { Dir } from "../grid";
import type { Difficulty } from "../types";

/*
 * The shape of the messages: everything that the player says in one language.
 * What depends on something is a function, which gets the facts as they are
 * said, with rows and columns counted from 1.
 */

/** What keeps the loop from leaving a cell on one of its sides. */
export type Blocker = "frame" | "wall" | "black" | "cross";

/** The sides of a grid line, or of a row or a column. */
export type Beside = "above" | "below" | "left" | "right";

/** How many of some sides have a line or are open, and what that decides. */
export interface SideCount {
  drawn: number;
  open: number;
  case: Case;
}

/** The lines that leave an area at the cells of one colour. */
export interface Leaving extends Omit<SideCount, "case"> {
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

/** Everything the player says but for the hints. */
export interface Texts {
  title: string;
  howToPlay: string;
  newPuzzle: string;
  /** The button beside "Solved!". */
  nextPuzzle: string;
  /** The accessible name of the board. */
  board: (n: number) => string;
  /** How to read the tally of a count. */
  tallyNote: string;

  size: string;
  difficulty: string;
  difficulties: Record<Difficulty, string>;
  seed: string;
  /** What stands in the field for the seed while it is empty. */
  seedRandom: string;
  generate: string;
  generating: string;
  /** The seed of the puzzle on the board, and that of the one before. */
  seedOf: (seed: string) => string;
  lastSeed: (seed: string) => string;
  /** A text for the field for the seed. It names the largest seed. */
  seedInvalid: string;
  generateFailed: string;
  /**
   * The puzzle has another difficulty than the one asked for. The names of both
   * come as `difficulties` has them.
   */
  notExact: (asked: string, has: string) => string;

  autoCrosses: string;
  autoCrossesNote: string;

  undo: string;
  redo: string;
  reset: string;
  check: string;
  hint: string;
  /** How many times Check or Hint was used. */
  used: (times: number) => string;

  /** How to draw, with a mouse and with a finger. */
  help: string;
  helpTouch: string;
  solved: string;
  resetDone: string;
  /** The questions before Reset and before the puzzle is left. */
  resetTitle: string;
  resetMessage: string;
  leaveTitle: string;
  leaveMessage: string;
  leaveConfirm: string;
  cancel: string;
  checkNone: string;
  /** How many lines and how many crosses on the board are wrong. */
  checkSome: (lines: number, crosses: number) => string;
  /** The engine has no hint, or fails. */
  noHint: string;
  /** The buttons of a hint: on to its reason, set its marks, erase mistakes. */
  showWhy: string;
  apply: string;
  takeOff: string;
  /** The loop is closed, and is not the solution. */
  loopBroken: string;

  /**
   * How the count of a grid line is shared between its places after a dark cell
   * and those after a light one. `splitLead` names the grid line for whoever
   * does not see the board, where the band shows it; it gets the name as a
   * hint has it, which begins with a small letter in English. `splitKind` is
   * what stands between the mark of a kind, which is drawn, and its tally, which
   * is written like the one beside the board, `1/3`: the cell before a place is
   * left of a vertical grid line and above a horizontal one.
   */
  splitLead: (line: string) => string;
  splitKind: (vertical: boolean, dark: boolean) => string;

  /**
   * What is red, and which rule it breaks: how many cells have more than two
   * lines, and how many grid lines are crossed too often (`Over`) or can no
   * longer be crossed often enough (`Short`).
   */
  ruleBroken: string;
  ruleCrowded: (cells: number) => string;
  ruleEarly: string;
  ruleNumberOver: (lines: number) => string;
  ruleNumberShort: (lines: number) => string;
  /** What stands between two sentences, and between a name and its text. */
  sentenceGap: string;
  nameGap: string;

  /** The accessible name of the button on the name of a technique. */
  aboutTechnique: (name: string) => string;

  close: string;
  gotIt: string;
  /** The accessible name of the links to the sections of How to play. */
  contents: string;
  /** The rules in How to play. */
  rules: {
    title: string;
    loop: string;
    wall: string;
    count: string;
    noCount: string;
    unique: string;
    checkerboard: string;
    /** Under the picture of the fixture `tutorial6`, and under its solution. */
    example: string;
    exampleSolved: string;
    black: string;
    /** Under the picture of the solution of the fixture `black8`. */
    blackExample: string;
  };
  /** The controls in How to play: the name of each, and what it does. */
  controls: {
    title: string;
    line: string;
    lineText: string;
    erase: string;
    eraseText: string;
    cross: string;
    crossText: string;
    autoCross: string;
    autoCrossText: string;
    tally: string;
    tallyText: string;
    split: string;
    splitText: string;
    red: string;
    redText: string;
    undoText: string;
    resetText: string;
    checkText: string;
    hintText: string;
    keys: string;
    keysText: string;
    moveKeys: string;
    moveKeysText: string;
    lineKeys: string;
    lineKeysText: string;
    crossKeys: string;
    crossKeysText: string;
    splitKeys: string;
    splitKeysText: string;
    escapeKeys: string;
    escapeKeysText: string;
    undoKeys: string;
    undoKeysText: string;
  };
  /**
   * What a screen reader says for somebody at the keys, put together by
   * `utils/speech.ts`. Rows and columns are counted from 1.
   */
  speech: {
    /** How the board is played by key, and what more while a count can be split. */
    help: string;
    helpSplit: string;
    /** The numbers outside the grid: what leads them, and one of them. */
    counts: string;
    countBetweenColumns: (left: number, count: number) => string;
    countBetweenRows: (upper: number, count: number) => string;

    cell: (row: number, column: number) => string;
    blackCell: string;
    /** The directions, and what stands between them and before the last. */
    dirs: Record<Dir, string>;
    comma: string;
    and: string;
    /** What the cell has, and in how many directions `where` it has it. */
    lines: (many: number, where: string) => string;
    crosses: (many: number, where: string) => string;
    walls: (many: number, where: string) => string;
    blackCells: (many: number, where: string) => string;
    edges: (many: number, where: string) => string;

    /** What a key has done. */
    lineDrawn: (where: string) => string;
    lineErased: (where: string) => string;
    crossSet: (where: string) => string;
    crossErased: (where: string) => string;
    undone: string;
    redone: string;
    splitEnded: string;
    /** X or C waits for a direction, or no longer. */
    crossWaits: string;
    crossCancelled: string;
    splitWaits: string;
    splitCancelled: string;
    /** Why a key has done nothing. */
    noCell: (where: string) => string;
    wallInTheWay: (where: string) => string;
    blackInTheWay: (where: string) => string;
    inBlackCell: string;
    noSplit: string;
  };
}

/**
 * What a hint says. `hints/words.ts` reads the facts off a step and a board.
 *
 * A sentence says what is counted and then what follows from it, in the words
 * of the rules. What it calls lit, framed or numbered is so in the picture that
 * `hints/picture.ts` makes of the same step.
 */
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
  lineCount: (line: string, count: number, tally: SideCount) => string;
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
    } & SideCount,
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
    } & SideCount,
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

/** Everything the player says, hints included. */
export interface Messages extends Texts {
  hints: HintTexts;
}
