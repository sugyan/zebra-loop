import { DIRS, Grid, type Dir } from "../grid";
import type { Texts } from "../messages/types";
import type { Marks } from "../state/types";
import { countOf, hasWall, isBlack, type Puzzle } from "../types";

/** What a key of the board has done, or why it has done nothing. */
export type KeyOutcome =
  /** There is nothing to say but what the cell holds. */
  | { kind: "none" }
  | {
      kind:
        | "lineDrawn"
        | "lineErased"
        | "crossSet"
        | "crossErased"
        | "noCell"
        | "wallInTheWay"
        | "blackInTheWay";
      /** The direction of the key. */
      d: Dir;
    }
  | {
      kind:
        | "inBlackCell"
        | "crossWaits"
        | "crossCancelled"
        | "splitWaits"
        | "splitCancelled"
        /** The grid line has no count that can be split by colour. */
        | "noSplit"
        | "splitEnded"
        | "undone"
        | "redone"
        /** The board is completed, and takes no marks. */
        | "solved";
    };

/**
 * What a screen reader says after a key: what the key has done, then what the
 * cell of the cursor holds now.
 */
export function spokenText(
  puzzle: Puzzle,
  marks: Marks,
  cell: number,
  outcome: KeyOutcome,
  texts: Texts,
): string {
  const said = outcomeText(outcome, texts);
  const holds = cellText(puzzle, marks, cell, texts);
  return said === null ? holds : said + texts.sentenceGap + holds;
}

function outcomeText(outcome: KeyOutcome, texts: Texts): string | null {
  const { speech } = texts;
  if (outcome.kind === "none") return null;
  if (outcome.kind === "solved") return texts.solved;
  if ("d" in outcome) return speech[outcome.kind](speech.dirs[outcome.d]);
  return speech[outcome.kind];
}

/**
 * What a cell holds, in a fixed order: its place, its lines, its crosses, its
 * walls, the black cells beside it, and where the board ends. A side is named
 * once, a wall beside a black cell as a wall. Of a black cell nothing else is
 * said. The automatic crosses are no marks, and are left out.
 */
export function cellText(
  puzzle: Puzzle,
  marks: Marks,
  cell: number,
  texts: Texts,
): string {
  const { speech, sentenceGap } = texts;
  const grid = new Grid(puzzle.n);
  const [r, c] = grid.cellRC(cell);
  const said = [speech.cell(r + 1, c + 1)];
  if (isBlack(puzzle, cell)) {
    return [...said, speech.blackCell].join(sentenceGap);
  }

  const holds = (d: Dir) => {
    const side = grid.cellSide(cell, d);
    const next = grid.neighbor(cell, d);
    if (side === null || next === null) return "edges";
    if (hasWall(puzzle, side)) return "walls";
    if (isBlack(puzzle, next)) return "blackCells";
    if (marks[side] === "line") return "lines";
    return marks[side] === "cross" ? "crosses" : null;
  };
  for (const thing of [
    "lines",
    "crosses",
    "walls",
    "blackCells",
    "edges",
  ] as const) {
    const where = DIRS.filter((d) => holds(d) === thing);
    if (where.length > 0) {
      said.push(speech[thing](where.length, listOf(where, texts)));
    }
  }
  return said.join(sentenceGap);
}

/** Directions as they are said one after the other. */
function listOf(dirs: readonly Dir[], { speech }: Texts): string {
  const names = dirs.map((d) => speech.dirs[d]);
  const last = names.pop()!;
  return names.length === 0
    ? last
    : names.join(speech.comma) + speech.and + last;
}

/**
 * The numbers outside the grid, each with the rows or columns that it stands
 * between; `null` if the puzzle has none.
 */
export function countsText(puzzle: Puzzle, texts: Texts): string | null {
  const { speech, sentenceGap } = texts;
  const said = new Grid(puzzle.n).lines().flatMap((line) => {
    const count = countOf(puzzle, line);
    if (count === null) return [];
    return line.vertical
      ? [speech.countBetweenColumns(line.index, count)]
      : [speech.countBetweenRows(line.index, count)];
  });
  return said.length === 0 ? null : [speech.counts, ...said].join(sentenceGap);
}
