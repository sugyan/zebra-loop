import {
  type Area,
  type Boundary,
  type Conflict,
  type Consequence,
  type Half,
  type Hint,
  type Reason,
  type Step,
  type Technique,
} from "../engine/hint";
import { DIRS, Grid, type Line } from "../grid";
import { TEXTS, type Lang } from "../i18n";
import { countOf, hasWall, isBlack, type Board, type Puzzle } from "../types";
import type { ColourSplit, Kind } from "../utils/colour-split";
import {
  HINT_TEXTS,
  type Beside,
  type Blocker,
  type Broken,
  type Gain,
  type HintTexts,
} from "./texts";

/** What a hint says. */
export interface HintWords {
  /** What it is called: the name of the technique, for a step. */
  name: string;
  /** Where to look, without what follows there. Only a step has one. */
  pointer: string | null;
  /** All of it: what is counted, and what follows. */
  sentence: string;
}

/**
 * Puts a hint into words. `board` holds the marks that the hint was given for,
 * and `puzzle` is the one that they are on.
 */
export function hintWords(
  hint: Hint,
  puzzle: Puzzle,
  board: Board,
  lang: Lang,
): HintWords {
  const texts = HINT_TEXTS[lang];
  switch (hint.kind) {
    case "step":
      return {
        name: techniqueName(hint.technique, lang),
        pointer: pointerText(hint.reason, puzzle, lang),
        sentence: sentenceText(hint, puzzle, board, lang),
      };
    case "mistakes": {
      const lines = hint.sides.filter((side) => board.lines.includes(side));
      return {
        name: texts.mistakesName,
        pointer: null,
        sentence: texts.mistakes(
          lines.length,
          hint.sides.length - lines.length,
        ),
      };
    }
    case "reveal":
      return {
        name: texts.revealName,
        pointer: null,
        sentence: texts.reveal(sideName(puzzle, hint.side, texts), hint.mark),
      };
    case "solved":
      return { name: texts.solvedName, pointer: null, sentence: texts.solved };
  }
}

/** What players call a technique. */
export function techniqueName(technique: Technique, lang: Lang): string {
  return HINT_TEXTS[lang].names[technique];
}

/** Where to look for a step. It says nothing of what follows there. */
export function pointerText(
  reason: Reason,
  puzzle: Puzzle,
  lang: Lang,
): string {
  const texts = HINT_TEXTS[lang];
  const { pointers } = texts;
  const cell = (id: number) => cellName(puzzle, id, texts);
  switch (reason.kind) {
    case "full-cell":
    case "two-open-sides":
      return pointers.cell(cell(reason.cell));
    case "no-early-loop":
      return pointers.chain(cell(reason.ends[0]), cell(reason.ends[1]));
    case "line-count":
      return pointers.line(lineName(puzzle, reason.line, texts));
    case "row-count": {
      const { column, index, before, after } = reason;
      const [first, second] = besideRow(column);
      const lines = [
        ...(before === "frame" ? [] : [first]),
        ...(after === "frame" ? [] : [second]),
      ];
      return pointers.row(texts.row(column, index + 1), column, lines);
    }
    case "ways-through":
      return pointers.waysThrough(cell(reason.cell));
    case "two-ways-in":
      return pointers.part(reason.part.length);
    case "line-colours": {
      const { line, half } = reason;
      return pointers.half(
        lineName(puzzle, line, texts),
        besideLine(line, half),
      );
    }
    case "area-colours":
      return pointers.area(areaName(reason.area, texts));
    case "what-if":
      return pointers.side(
        sideName(puzzle, reason.side, texts),
        reason.assumed,
        // "What if?" has two rounds at most.
        reason.rounds.length > 2,
      );
  }
}

/** Why a step holds and what it marks, with the numbers of its reason. */
export function sentenceText(
  { reason, marks }: Step,
  puzzle: Puzzle,
  board: Board,
  lang: Lang,
): string {
  const texts = HINT_TEXTS[lang];
  const cell = (id: number) => cellName(puzzle, id, texts);
  const nOpen = puzzle.n * puzzle.n - puzzle.black.length;
  switch (reason.kind) {
    case "full-cell":
      return texts.fullCell(cell(reason.cell), marks.length);
    case "two-open-sides":
      return texts.twoOpenSides(
        cell(reason.cell),
        blockersOf(puzzle, board, reason.cell),
        marks.length,
      );
    case "no-early-loop": {
      const { side, chain } = reason;
      return texts.noEarlyLoop(
        sideName(puzzle, side, texts),
        chain.length,
        nOpen - chain.length,
      );
    }
    case "line-count":
      return texts.lineCount(
        lineName(puzzle, reason.line, texts),
        reason.count,
        reason,
      );
    case "row-count": {
      const { column, index, before, after } = reason;
      const [first, second] = besideRow(column);
      const times = (boundary: Boundary) =>
        boundary === "frame" ? null : boundary;
      return texts.rowCount({
        ...reason,
        row: texts.row(column, index + 1),
        // The reason counts the open cells of the row.
        black: reason.cells < puzzle.n,
        crossed: [
          [first, times(before)],
          [second, times(after)],
        ],
      });
    }
    case "ways-through": {
      const cells = reason.chain.length + 1;
      return texts.waysThrough(cell(reason.cell), cells, nOpen - cells);
    }
    case "two-ways-in": {
      const cells = reason.part.length;
      return texts.twoWaysIn(cells, nOpen - cells, marks.length);
    }
    case "line-colours": {
      const { line, half } = reason;
      const grid = new Grid(puzzle.n);
      // The cells of that half: before the grid line, or after it.
      const isCounted = (cell: number) => {
        const [r, c] = grid.cellRC(cell);
        return (line.vertical ? c : r) < line.index === (half === "before");
      };
      return texts.lineColours({
        ...reason,
        line: lineName(puzzle, line, texts),
        half: besideLine(line, half),
        black: puzzle.black.some(isCounted),
      });
    }
    case "area-colours": {
      const { area, dark, light, at_dark, at_light } = reason;
      const grid = new Grid(puzzle.n);
      // Only a rectangle has black cells in it.
      const isIn = (cell: number) => {
        if (!area.rectangle) return false;
        const { top, left, bottom, right } = area.rectangle;
        const [r, c] = grid.cellRC(cell);
        return r >= top && r <= bottom && c >= left && c <= right;
      };
      return texts.areaColours(
        areaName(area, texts),
        { dark, light, black: puzzle.black.some(isIn) },
        { dark: at_dark, light: at_light },
      );
    }
    case "what-if":
      return texts.whatIf(
        sideName(puzzle, reason.side, texts),
        reason.assumed,
        reason.rounds.map((round) => gainsOf(round, puzzle, texts)),
        brokenBy(reason.conflict, puzzle, board, nOpen, texts),
      );
  }
}

/**
 * What a round gives, technique by technique. An exact count comes with its
 * grid line, the one that the side of a mark lies on, and so once for each grid
 * line. The order is that in which a reader meets the marks on the board, from
 * the top and from the left; where a round has more than one entry, an entry
 * with a single mark and no grid line says where that mark is.
 */
function gainsOf(
  round: readonly Consequence[],
  puzzle: Puzzle,
  texts: HintTexts,
): Gain[] {
  const grid = new Grid(puzzle.n);
  /** Where a side is, in half cells from the top and from the left. */
  const at = (side: number): [number, number] => {
    const [r, c] = grid.sideRC(side);
    return grid.isVSide(side) ? [2 * r + 1, 2 * c + 2] : [2 * r + 2, 2 * c + 1];
  };
  const inReadingOrder = (a: number, b: number) =>
    at(a)[0] - at(b)[0] || at(a)[1] - at(b)[1];
  const entries: (Gain & { sides: number[] })[] = [];
  for (const { side, mark, technique } of round) {
    const line =
      technique === "line-count"
        ? lineName(puzzle, lineOf(grid, side), texts)
        : undefined;
    let entry = entries.find(
      (other) => other.technique === technique && other.line === line,
    );
    if (!entry) {
      entry = { technique, lines: 0, crosses: 0, line, sides: [] };
      entries.push(entry);
    }
    if (mark === "line") entry.lines++;
    else entry.crosses++;
    entry.sides.push(side);
  }
  for (const entry of entries) entry.sides.sort(inReadingOrder);
  entries.sort((a, b) => inReadingOrder(a.sides[0], b.sides[0]));
  return entries.map(({ sides, ...gain }) =>
    entries.length > 1 && sides.length === 1 && gain.line === undefined
      ? { ...gain, place: sideName(puzzle, sides[0], texts) }
      : gain,
  );
}

/** The grid line that a side lies on. */
function lineOf(grid: Grid, side: number): Line {
  const [r, c] = grid.sideRC(side);
  return grid.isVSide(side)
    ? { vertical: true, index: c + 1 }
    : { vertical: false, index: r + 1 };
}

/** A conflict with its places by name. */
function brokenBy(
  conflict: Conflict,
  puzzle: Puzzle,
  board: Board,
  nOpen: number,
  texts: HintTexts,
): Broken {
  switch (conflict.kind) {
    case "too-many-lines":
      return { ...conflict, cell: cellName(puzzle, conflict.cell, texts) };
    case "too-few-sides":
      return {
        kind: conflict.kind,
        cell: cellName(puzzle, conflict.cell, texts),
        left: conflict.left === 0 ? 0 : 1,
      };
    case "count-exceeded": {
      // The lines across it that the player has drawn: the others are tried.
      const sides = new Grid(puzzle.n).lineSides(conflict.line);
      return {
        ...conflict,
        line: lineName(puzzle, conflict.line, texts),
        before: sides.filter((side) => board.lines.includes(side)).length,
      };
    }
    case "count-out-of-reach":
      return { ...conflict, line: lineName(puzzle, conflict.line, texts) };
    case "early-loop": {
      const cells = conflict.cells.length;
      return { kind: "early-loop", cells, missed: nOpen - cells };
    }
  }
}

// ----- the names of places -----

function cellName(puzzle: Puzzle, cell: number, texts: HintTexts): string {
  const [r, c] = new Grid(puzzle.n).cellRC(cell);
  return texts.cell(r + 1, c + 1);
}

function sideName(puzzle: Puzzle, side: number, texts: HintTexts): string {
  const grid = new Grid(puzzle.n);
  const [r, c] = grid.sideRC(side);
  return grid.isVSide(side)
    ? texts.sideInRow(r + 1, c + 1)
    : texts.sideInColumn(c + 1, r + 1);
}

/**
 * A grid line goes by its place, and by its number too if it has one: the same
 * number can stand at both edges of the board, and more than once at one.
 */
function lineName(puzzle: Puzzle, line: Line, texts: HintTexts): string {
  const { vertical, index } = line;
  const count = countOf(puzzle, line);
  if (count !== null) return texts.lineWithCountAt(vertical, count, index);
  return vertical
    ? texts.lineBetweenColumns(index)
    : texts.lineBetweenRows(index);
}

function areaName(area: Area, texts: HintTexts): string {
  if (area.cells) return texts.part(area.cells.length);
  const { top, left, bottom, right } = area.rectangle;
  return texts.rectangle(top + 1, bottom + 1, left + 1, right + 1);
}

/** How the crossings of a grid line split by colour, in words. */
export interface SplitWords {
  /** Names the grid line, with the name that a hint gives it. */
  lead: string;
  /**
   * The kind `dark` and then the kind `light`: what stands before its tally,
   * and the tally, the lines that are drawn of those that there are.
   */
  kinds: readonly { kind: Kind; label: string; tally: string }[];
}

/** How the crossings of a grid line split by colour, for the status line. */
export function splitWords(split: ColourSplit, lang: Lang): SplitWords {
  const { line, count } = split;
  const { vertical, index } = line;
  const name = HINT_TEXTS[lang].lineWithCountAt(vertical, count, index);
  const texts = TEXTS[lang];
  return {
    lead: texts.splitLead(name[0].toUpperCase() + name.slice(1)),
    kinds: (["dark", "light"] as const).map((kind) => ({
      kind,
      label: texts.splitKind(vertical, kind === "dark"),
      tally: `${split[kind].drawn}/${split[kind].need}`,
    })),
  };
}

const besideRow = (column: boolean): [Beside, Beside] =>
  column ? ["left", "right"] : ["above", "below"];

const besideLine = ({ vertical }: Line, half: Half): Beside =>
  besideRow(vertical)[half === "before" ? 0 : 1];

/** What is in the way at each side of a cell that the loop cannot take. */
function blockersOf(puzzle: Puzzle, board: Board, cell: number): Blocker[] {
  const grid = new Grid(puzzle.n);
  return DIRS.flatMap((d): Blocker[] => {
    const side = grid.cellSide(cell, d);
    const next = grid.neighbor(cell, d);
    if (side === null || next === null) return ["frame"];
    if (isBlack(puzzle, next)) return ["black"];
    if (hasWall(puzzle, side)) return ["wall"];
    return board.crosses.includes(side) ? ["cross"] : [];
  });
}
