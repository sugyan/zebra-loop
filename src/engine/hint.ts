import type { Line } from "../grid";
import type { Difficulty } from "../types";

/*
 * What the engine answers when it is asked for a hint: the types of the wire
 * format of the Rust crates. They are written by hand, and the type check holds
 * them to the golden file of the Rust side, see `scripts/wire.mjs`.
 *
 * Cells, sides, rows and columns are counted from 0, grid lines from 1. The
 * chains and the loops are in the order of their lines, all other lists are
 * ascending.
 */

/**
 * The techniques of the logic solver from the cheapest to the most costly, each
 * with the lowest difficulty that may need it.
 */
export const LADDER = [
  { technique: "full-cell", difficulty: "easy" },
  { technique: "two-open-sides", difficulty: "easy" },
  { technique: "no-early-loop", difficulty: "easy" },
  { technique: "line-count", difficulty: "easy" },
  { technique: "row-count", difficulty: "medium" },
  { technique: "ways-through", difficulty: "medium" },
  { technique: "two-ways-in", difficulty: "medium" },
  { technique: "line-colours", difficulty: "hard" },
  { technique: "area-colours", difficulty: "expert" },
  { technique: "what-if", difficulty: "expert" },
  { technique: "deep-what-if", difficulty: "master" },
] as const satisfies readonly { technique: string; difficulty: Difficulty }[];

export type Technique = (typeof LADDER)[number]["technique"];

/** The techniques that a what-if follows its assumption with. */
export type EasyTechnique = Extract<
  (typeof LADDER)[number],
  { difficulty: "easy" }
>["technique"];

/** What a step puts on a side. */
export type StepMark = "line" | "cross";

/**
 * Why a number of lines decides the open sides: they are all drawn
 * (`reached`), or it takes every open side to get there (`needs-all`).
 */
export type Case = "reached" | "needs-all";

/**
 * How often the loop crosses the grid line beside a row; `frame` where the
 * frame is beside it.
 */
export type Boundary = number | "frame";

/** One side of a grid line: above it or left of it, or below or right. */
export type Half = "before" | "after";

export type Colour = "dark" | "light";

/**
 * A part of the board: a rectangle, black cells included, or open cells. It has
 * one of the two fields and never both.
 */
export type Area =
  | {
      readonly rectangle: {
        readonly top: number;
        readonly left: number;
        readonly bottom: number;
        readonly right: number;
      };
      readonly cells?: never;
    }
  | { readonly cells: readonly number[]; readonly rectangle?: never };

/** The sides on the outline of an area at its cells of one colour. */
export interface Crossings {
  /** How many of them are lines in the end. */
  readonly need: number;
  readonly drawn: number;
  readonly open: number;
  /** `null` if they are not decided, or none is open. */
  readonly case: Case | null;
}

/** A mark that follows from an assumption, with what derives it. */
export interface Consequence {
  readonly side: number;
  readonly mark: StepMark;
  readonly technique: EasyTechnique;
}

/**
 * The rule that is broken in the end if an assumption is made. Its numbers count
 * the marks that the picture shows: those on the board, the assumed one, and the
 * consequences in the rounds.
 */
export type Conflict =
  | {
      readonly kind: "too-many-lines";
      readonly cell: number;
      /** Its lines, more than two. */
      readonly lines: number;
    }
  | {
      readonly kind: "too-few-sides";
      readonly cell: number;
      /** Its sides that are lines or open, fewer than two. */
      readonly left: number;
    }
  | {
      readonly kind: "count-exceeded";
      readonly line: Line;
      readonly count: number;
      /** The lines across it, more than `count`. */
      readonly drawn: number;
    }
  | {
      readonly kind: "count-out-of-reach";
      readonly line: Line;
      readonly count: number;
      /** The lines across it and the open sides on it, together below `count`. */
      readonly drawn: number;
      readonly open: number;
    }
  /** The lines close a loop through these cells, which are not all. */
  | { readonly kind: "early-loop"; readonly cells: readonly number[] };

/** What a step rests on: the places and the numbers of the deduction. */
export type Reason =
  | { readonly kind: "full-cell"; readonly cell: number }
  | { readonly kind: "two-open-sides"; readonly cell: number }
  | {
      readonly kind: "no-early-loop";
      readonly side: number;
      readonly ends: readonly [number, number];
      readonly chain: readonly number[];
    }
  | {
      readonly kind: "line-count";
      readonly line: Line;
      readonly count: number;
      readonly drawn: number;
      readonly open: number;
      readonly case: Case;
    }
  | {
      readonly kind: "row-count";
      /** Whether it is a column. */
      readonly column: boolean;
      readonly index: number;
      /** The open cells of the row. */
      readonly cells: number;
      /** What is above the row, or left of the column, and what is behind it. */
      readonly before: Boundary;
      readonly after: Boundary;
      /** How many lines join two cells of the row. */
      readonly joins: number;
      readonly drawn: number;
      readonly open: number;
      readonly case: Case;
    }
  | {
      readonly kind: "ways-through";
      readonly cell: number;
      /** The third side, which becomes a line. */
      readonly side: number;
      readonly ends: readonly [number, number];
      readonly chain: readonly number[];
    }
  | {
      readonly kind: "two-ways-in";
      readonly sides: readonly [number, number];
      /** The cells of the smaller part. */
      readonly part: readonly number[];
    }
  | {
      readonly kind: "line-colours";
      readonly line: Line;
      readonly count: number;
      readonly half: Half;
      /** The dark and the light open cells of that half. */
      readonly dark: number;
      readonly light: number;
      /** The colour that the numbers below are about. */
      readonly colour: Colour;
      readonly need: number;
      readonly drawn: number;
      readonly open: number;
      readonly case: Case;
    }
  | {
      readonly kind: "area-colours";
      readonly area: Area;
      readonly dark: number;
      readonly light: number;
      readonly at_dark: Crossings;
      readonly at_light: Crossings;
    }
  | {
      /** The reason of `what-if` and of `deep-what-if`. */
      readonly kind: "what-if";
      readonly side: number;
      /** The mark that is refuted. */
      readonly assumed: StepMark;
      /** What follows from it, round by round, as far as the conflict needs it. */
      readonly rounds: readonly (readonly Consequence[])[];
      readonly conflict: Conflict;
    };

/** One application of one technique at one place. */
export interface Step {
  readonly technique: Technique;
  /** The marks that it proves. */
  readonly marks: readonly (readonly [side: number, mark: StepMark])[];
  readonly reason: Reason;
}

/** What helps a player with the marks on a board. */
export type Hint =
  /** The lines are the solution. */
  | { readonly kind: "solved" }
  /** These sides have a mark that the solution does not have. */
  | { readonly kind: "mistakes"; readonly sides: readonly number[] }
  /** The cheapest next step. */
  | ({ readonly kind: "step" } & Step)
  /** No technique has a step: one mark of the solution. */
  | {
      readonly kind: "reveal";
      readonly side: number;
      readonly mark: StepMark;
    };
