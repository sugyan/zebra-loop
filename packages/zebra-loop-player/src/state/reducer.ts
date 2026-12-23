import type { Board, Puzzle, Solution } from "../types";
import { isComplete } from "../utils/derive";
import { closedSides, marksOf } from "../utils/marks";
import { strokeMarks } from "../utils/stroke";
import type { GameAction, GameState, Mark, Marks } from "./types";

/**
 * The game before the first move: with nothing marked, or with the marks of
 * `board` as far as they fit the puzzle. There is nothing to undo either way.
 */
export function createInitialState(
  puzzle: Puzzle,
  solution: Solution,
  board: Board = { lines: [], crosses: [] },
): GameState {
  const marks = marksOf(puzzle, board);
  return {
    puzzle,
    solution,
    marks,
    history: [],
    undone: [],
    wrong: new Set(),
    completed: isComplete(marks, solution),
  };
}

/**
 * The game after an action. An action that changes nothing gives `state`
 * itself, also a Check that finds what the last one found. A completed board
 * takes no marks until the loop is opened again by Undo or Reset.
 */
export function gameReducer(state: GameState, action: GameAction): GameState {
  const { puzzle, solution, marks, history, undone } = state;

  switch (action.type) {
    case "STROKE":
      if (state.completed) return state;
      return step(state, strokeMarks(puzzle, marks, action.cells));

    case "TOGGLE_CROSS": {
      if (state.completed) return state;
      const { side, overLine = false } = action;
      const sets =
        marks[side] === "unknown" || (marks[side] === "line" && overLine);
      return step(
        state,
        withMarks(state, [[side, sets ? "cross" : "unknown"]]),
      );
    }

    case "APPLY_HINT":
      if (state.completed) return state;
      return step(
        state,
        withMarks(
          state,
          action.marks.map(({ side, mark }) => [side, mark]),
        ),
      );

    case "ERASE_MARKS":
      if (state.completed) return state;
      return step(
        state,
        withMarks(
          state,
          action.sides.map((side) => [side, "unknown"]),
        ),
      );

    case "RESET":
      return step(
        state,
        withMarks(
          state,
          marks.map((_, side) => [side, "unknown"]),
        ),
      );

    case "UNDO": {
      const before = history.at(-1);
      if (before === undefined) return state;
      return {
        ...onBoard(state, before),
        history: history.slice(0, -1),
        undone: [...undone, marks],
      };
    }

    case "REDO": {
      const after = undone.at(-1);
      if (after === undefined) return state;
      return {
        ...onBoard(state, after),
        history: [...history, marks],
        undone: undone.slice(0, -1),
      };
    }

    case "CHECK": {
      const found = contradictions(marks, solution);
      // What the last one found and is still there is among it.
      if (found.length === state.wrong.size) return state;
      return { ...state, wrong: new Set(found) };
    }

    default:
      return state;
  }
}

/**
 * The marks with some of them set anew, or the marks themselves if that
 * changes nothing. A side that the puzzle closes, or that the board does not
 * have, takes no mark.
 */
function withMarks(
  { puzzle, marks }: GameState,
  changes: readonly (readonly [side: number, mark: Mark])[],
): Marks {
  const closed = closedSides(puzzle);
  const real = changes.filter(
    ([side, mark]) => closed[side] === false && marks[side] !== mark,
  );
  if (real.length === 0) return marks;
  const after = [...marks];
  for (const [side, mark] of real) after[side] = mark;
  return after;
}

/** One step of the history, to other marks. */
function step(state: GameState, marks: Marks): GameState {
  if (marks === state.marks) return state;
  return {
    ...onBoard(state, marks),
    history: [...state.history, state.marks],
    undone: [],
  };
}

/** The game with other marks on the board, and what depends on them. */
function onBoard(state: GameState, marks: Marks): GameState {
  const { solution, wrong } = state;
  return {
    ...state,
    marks,
    wrong: new Set(contradictions(marks, solution).filter((s) => wrong.has(s))),
    completed: isComplete(marks, solution),
  };
}

/** The sides whose marks the solution does not have. */
function contradictions(marks: Marks, solution: Solution): number[] {
  const loop = new Set(solution.lines);
  return marks.flatMap((mark, side) =>
    mark === (loop.has(side) ? "cross" : "line") ? [side] : [],
  );
}
