import {
  LADDER,
  type Area,
  type Boundary,
  type Conflict,
  type Crossings,
  type Hint,
  type Reason,
  type StepMark,
} from "../engine/hint";
import { Grid, type Line } from "../grid";
import {
  countOf,
  isBlack,
  type Board,
  type Puzzle,
  type Solution,
} from "../types";
import { isComplete } from "../utils/derive";
import { closedSides, marksOf } from "../utils/marks";

/**
 * Whether an answer of the engine is a hint that the player can show for this
 * board. An engine may have none, or be of a later version with a technique that
 * the player does not know, so an answer is taken for a hint only if
 *
 * - it has every field of its kind, with places that are on this board and
 *   whole numbers, and with the counts that the puzzle gives at its grid lines;
 * - its technique is the one that its reason belongs to;
 * - the marks that it offers are those of the solution, each on a side of its
 *   own that takes a mark and has none;
 * - a reason that names the one side that it decides offers the mark for that
 *   side and no other;
 * - the mark that a what-if refutes is not that of the solution;
 * - a count of colours decides something, and only where a side is open;
 * - the marks that it calls mistakes contradict the solution;
 * - the board is solved, if it says so.
 *
 * It does not count again what a reason says of the board, nor follow the
 * deduction.
 */
export function isHint(
  answer: unknown,
  puzzle: Puzzle,
  solution: Solution,
  board: Board,
): answer is Hint {
  const { n, nCells, nSides } = new Grid(puzzle.n);
  const loop = new Set(solution.lines);
  const closed = closedSides(puzzle);
  const marks = marksOf(puzzle, board);

  const isWhole = (x: number, below: number, from = 0) =>
    Number.isInteger(x) && x >= from && x < below;
  /** A number of cells, lines or sides, all of which are fewer than the sides. */
  const isNumber = (x: number) => isWhole(x, nSides);
  const areNumbers = (...numbers: number[]) => numbers.every(isNumber);
  const isSide = (side: number) => isWhole(side, nSides);
  const isOpenCell = (cell: number) =>
    isWhole(cell, nCells) && !isBlack(puzzle, cell);
  /** Whether a list has something in it, and nothing that fails the test. */
  const all = <T>(list: readonly T[], test: (item: T) => boolean) =>
    Array.isArray(list) && list.length > 0 && list.every(test);
  const pair = (list: readonly number[], test: (item: number) => boolean) =>
    all(list, test) && list.length === 2;
  const isOneOf = <T>(value: T, ...values: T[]) => values.includes(value);

  const isMark = (mark: StepMark) => isOneOf(mark, "line", "cross");
  const isTrue = (side: number, mark: StepMark) =>
    isSide(side) && isMark(mark) && (mark === "line") === loop.has(side);
  const isOffer = ([side, mark]: readonly [number, StepMark]) =>
    isTrue(side, mark) && !closed[side] && marks[side] === "unknown";
  const isMistake = (side: number) =>
    isSide(side) &&
    marks[side] !== "unknown" &&
    (marks[side] === "line") !== loop.has(side);

  const isCounted = (line: Line, count: number) =>
    isOneOf(line.vertical, true, false) &&
    isWhole(line.index, n, 1) &&
    isNumber(count) &&
    count === countOf(puzzle, line);
  /**
   * What is beside a row or a column, at the grid line `index` of those that go
   * along it: the frame at the edge of the board, else a number, which is that
   * of the puzzle where the grid line has one.
   */
  const isBoundary = (boundary: Boundary, column: boolean, index: number) => {
    if (index === 0 || index === n) return boundary === "frame";
    if (boundary === "frame" || !isNumber(boundary)) return false;
    const count = countOf(puzzle, { vertical: column, index });
    return count === null || count === boundary;
  };
  const isArea = (area: Area) => {
    if (area.rectangle === undefined) return all(area.cells, isOpenCell);
    const { top, left, bottom, right } = area.rectangle;
    return (
      area.cells === undefined &&
      isWhole(top, n) &&
      isWhole(left, n) &&
      isWhole(bottom, n, top) &&
      isWhole(right, n, left)
    );
  };
  const isCrossings = ({ need, drawn, open, case: end }: Crossings) =>
    areNumbers(need, drawn, open) && isOneOf(end, "reached", "needs-all", null);

  const isConflict = (conflict: Conflict) => {
    switch (conflict.kind) {
      case "too-many-lines":
        return isOpenCell(conflict.cell) && isNumber(conflict.lines);
      case "too-few-sides":
        return isOpenCell(conflict.cell) && isNumber(conflict.left);
      case "count-exceeded":
        return (
          isCounted(conflict.line, conflict.count) && isNumber(conflict.drawn)
        );
      case "count-out-of-reach":
        return (
          isCounted(conflict.line, conflict.count) &&
          areNumbers(conflict.drawn, conflict.open)
        );
      case "early-loop":
        return all(conflict.cells, isOpenCell);
      default:
        return false;
    }
  };

  const isReason = (reason: Reason) => {
    switch (reason.kind) {
      case "full-cell":
      case "two-open-sides":
        return isOpenCell(reason.cell);
      case "no-early-loop":
        return (
          isSide(reason.side) &&
          pair(reason.ends, isOpenCell) &&
          all(reason.chain, isOpenCell)
        );
      case "line-count":
        return (
          isCounted(reason.line, reason.count) &&
          areNumbers(reason.drawn, reason.open) &&
          isOneOf(reason.case, "reached", "needs-all")
        );
      case "row-count": {
        const { column, index, cells, before, after } = reason;
        return (
          isOneOf(column, true, false) &&
          isWhole(index, n) &&
          isBoundary(before, column, index) &&
          isBoundary(after, column, index + 1) &&
          areNumbers(cells, reason.joins, reason.drawn, reason.open) &&
          isOneOf(reason.case, "reached", "needs-all")
        );
      }
      case "ways-through":
        return (
          isOpenCell(reason.cell) &&
          isSide(reason.side) &&
          pair(reason.ends, isOpenCell) &&
          all(reason.chain, isOpenCell)
        );
      case "two-ways-in":
        return pair(reason.sides, isSide) && all(reason.part, isOpenCell);
      case "line-colours": {
        const { dark, light, need, drawn, open } = reason;
        return (
          isCounted(reason.line, reason.count) &&
          isOneOf(reason.half, "before", "after") &&
          isOneOf(reason.colour, "dark", "light") &&
          areNumbers(dark, light, need, drawn, open) &&
          isOneOf(reason.case, "reached", "needs-all")
        );
      }
      case "area-colours": {
        const colours = [reason.at_dark, reason.at_light];
        return (
          isArea(reason.area) &&
          areNumbers(reason.dark, reason.light) &&
          colours.every(isCrossings) &&
          colours.some(({ case: end }) => end !== null) &&
          colours.every(({ case: end, open }) => end === null || open > 0)
        );
      }
      case "what-if":
        return (
          isSide(reason.side) &&
          isMark(reason.assumed) &&
          !isTrue(reason.side, reason.assumed) &&
          reason.rounds.every((round) =>
            all(
              round,
              ({ side, mark, technique }) =>
                isSide(side) &&
                isMark(mark) &&
                LADDER.some((rung) => rung.technique === technique),
            ),
          ) &&
          isConflict(reason.conflict)
        );
      default:
        return false;
    }
  };

  /**
   * Whether the marks are where the sentence of the reason says. Three kinds of
   * reason name the one side that they decide, and the mark that it gets.
   */
  const isPlaced = (
    reason: Reason,
    offered: readonly (readonly [number, StepMark])[],
  ) => {
    const only = (side: number, mark: StepMark) =>
      offered.length === 1 && offered[0][0] === side && offered[0][1] === mark;
    switch (reason.kind) {
      case "no-early-loop":
        return only(reason.side, "cross");
      case "ways-through":
        return only(reason.side, "line");
      case "what-if":
        return only(reason.side, reason.assumed === "line" ? "cross" : "line");
      default:
        return true;
    }
  };

  const check = (hint: Hint) => {
    switch (hint.kind) {
      case "step": {
        const { technique, reason, marks: offered } = hint;
        const kind = technique === "deep-what-if" ? "what-if" : technique;
        return (
          kind === reason.kind &&
          isReason(reason) &&
          all(offered, isOffer) &&
          new Set(offered.map(([side]) => side)).size === offered.length &&
          isPlaced(reason, offered)
        );
      }
      case "reveal":
        return isOffer([hint.side, hint.mark]);
      case "mistakes":
        return all(hint.sides, isMistake);
      case "solved":
        return isComplete(marks, solution);
      default:
        return false;
    }
  };
  try {
    return check(answer as Hint);
  } catch {
    // A part that holds others is missing.
    return false;
  }
}
