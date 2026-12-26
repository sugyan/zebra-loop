import {
  useEffect,
  useMemo,
  useRef,
  type CSSProperties,
  type KeyboardEvent,
  type PointerEvent,
} from "react";
import { Grid, type Line } from "../grid";
import {
  countOf,
  isBlack,
  type Board,
  type Puzzle,
  type Solution,
} from "../types";
import type { Highlight } from "../hints/picture";
import type { ColourSplit } from "../utils/colour-split";
import type { Derived } from "../utils/derive";
import { encodePuzzle } from "../utils/encoding";
import {
  CELL,
  TICK,
  TICK_GAP,
  along,
  cellBox,
  cellCentre,
  countBox,
  layOut,
  lineEnds,
  sideCentre,
} from "../utils/geometry";
import { InspectedBand, InspectedPlaces } from "./InspectedLayers";
import { Ghosts, LitCells, LitPlaces } from "./HighlightLayers";

/*
 * The widths of the strokes, in units of the viewBox. Everything but the thin
 * lines of the grid scales with the cell.
 */
const FRAME_W = 6;
const WALL_W = 12;
const LOOP_W = 19;
/** The line inside the border of a black cell: how far in, and how wide. */
const EDGE_INSET = 9;
const EDGE_W = 5;
/** What a light casing adds to the width of the stroke it lies under. */
const CASING = 5;
/** Half the width of a cross, and the width of its strokes. */
const CROSS_R = 11;
const CROSS_W = 4.5;
/** The size of an automatic cross, as a share of a player's. */
const AUTO_CROSS = 0.72;
/**
 * The dashed ring round a wrong mark. Round a line it is wider, as far as the rims
 * of two on the sides of one corner of a cell leave each other room.
 */
const RING_R = 23;
const LINE_RING_R = 29;
const RING_W = 5;
const RING_DASHES = 8;
/** How much of a ring is dashes. */
const RING_DASH = 0.55;
/**
 * The cursor: how far its corners stand off the border of the cell, how long
 * and how wide their arms are, and what the light rim adds to the width. They
 * leave the middle of each side free, where lines and crosses are.
 */
const CORNER_INSET = 13;
const CORNER_ARM = 17;
const CORNER_W = 7;
const CORNER_RIM = 6;

/** A wall or a black cell that has just refused a stroke. */
export type Refusal =
  { kind: "wall"; side: number } | { kind: "cell"; cell: number };

/** What makes a board take input, see `useBoardInput`. */
export type BoardHandlers = Record<
  "onPointerDown" | "onPointerMove" | "onPointerUp" | "onPointerCancel",
  (event: PointerEvent<SVGSVGElement>) => void
>;

/** What the board needs of the keys, see `useBoardKeys`. */
export interface BoardCursor {
  cell: number;
  /**
   * What an arrow key is awaited for, if one is: the cross of a side, or the
   * split of the count of its grid line.
   */
  waiting: false | "cross" | "split";
  onKeyDown: (event: KeyboardEvent<SVGSVGElement>) => void;
  /** Called when a pointer takes over, or the focus leaves the board. */
  onLeave: () => void;
  /** The id of the text that says how to play with the keys. */
  describedBy: string;
}

export interface BoardViewProps {
  puzzle: Puzzle;
  /** The marks of a player: lines and crosses. */
  board?: Board;
  /**
   * The finished loop. It is drawn alone, in the colour of a solved puzzle, in
   * place of the marks of `board`.
   */
  loop?: Solution;
  /**
   * What `derive` gives for the marks: the automatic crosses, the tallies of
   * the counts, and what breaks a rule, which is drawn in the warning colour:
   * lines, the cells that have too many of them, and counts.
   */
  derived?: Derived;
  /**
   * The sides whose marks are wrong. Each has a dashed ring round it, and is
   * drawn like any other mark besides.
   */
  wrong?: ReadonlySet<number>;
  /**
   * What a hint points at, and the marks it offers: cells, grid lines, a chain of
   * cells and ghosts, all in the colours of a hint, but for what is `broken`.
   */
  highlight?: Highlight;
  /** The accessible name of the board. */
  label?: string;
}

interface BoardDrawingProps extends BoardViewProps {
  /** What lights up because it refused a stroke. */
  refused?: readonly Refusal[];
  /** The grid line whose count is split by colour, with its places. */
  inspected?: ColourSplit;
  /** Makes the board take the pointer and the focus. */
  handlers?: BoardHandlers;
  /** Makes the board take the keys, beside `handlers`. */
  cursor?: BoardCursor;
}

const NOTHING_LIT: Highlight = {};

/** Draws a puzzle and what is marked on it, for looking at only. */
export function BoardView(props: BoardViewProps) {
  return <BoardDrawing {...props} />;
}

/**
 * The drawing of a board, which `<Player>` also makes playable. It is an SVG
 * that fills the width it is given up to a maximum (see `.zebra-board` in
 * `styles/app.css`, which also has the colours).
 *
 * The top left corner of the board is the origin of the drawing, and a cell is
 * 100 units wide. The layers are groups with a `data-layer`, from the bottom:
 * `background`, `shading`, `lit-cells`, `crowded`, `grid`, `black`, `frame`,
 * `inspected`, `lit`, `walls`, `marks`, `places`, `ghosts`, `labels`, `refused`,
 * `cursor`. `crowded` and those of a hint, `lit-cells`, `lit` and `ghosts`, are
 * there only with something in them. So are `inspected` and `places`: the band
 * along the grid line whose count is split by colour, and the markers of its
 * places, which lie over the lines that cross it there. Cells have a `data-cell`,
 * walls, lines, crosses and places a `data-side`, grid lines and their counts a
 * `data-line` (`v1` for the vertical line 1, `h1` for the horizontal one) and,
 * with `derived`, a `data-state`. The root has the compact form of the puzzle as its
 * `data-puzzle`, for whoever wants to take the puzzle out of a page.
 */
export function BoardDrawing({
  puzzle,
  board,
  loop,
  derived,
  wrong,
  refused = [],
  highlight = NOTHING_LIT,
  inspected,
  label,
  handlers,
  cursor,
}: BoardDrawingProps) {
  const grid = new Grid(puzzle.n);
  const size = puzzle.n * CELL;
  const cells = Array.from({ length: grid.nCells }, (_, cell) => cell);
  const counted = grid.lines().flatMap((line) => {
    const count = countOf(puzzle, line);
    return count === null ? [] : [{ line, count }];
  });

  const drawing = layOut(puzzle);
  const { left, top, width, height, countFont, tallyFont, tallyRise } = drawing;
  const isLit = (line: Line) =>
    highlight.lines?.some((lit) => lineId(lit) === lineId(line)) ?? false;
  const tallies = new Map(
    derived?.tallies.map((tally) => [lineId(tally.line), tally]),
  );

  const lines = loop?.lines ?? board?.lines ?? [];
  const isBroken = (side: number) => derived?.broken.has(side) ?? false;
  const isWrong = (side: number) => wrong?.has(side) ?? false;
  const pathOf = (sides: readonly number[]) =>
    sides
      .map((side) => {
        const { x1, y1, x2, y2 } = lineEnds(grid, side);
        return `M${x1} ${y1}L${x2} ${y2}`;
      })
      .join("");
  // The lines by how they look, those that stand out on top.
  const looks = [
    { broken: false, wrong: false },
    { broken: false, wrong: true },
    { broken: true, wrong: false },
    { broken: true, wrong: true },
  ].map((look) => ({
    ...look,
    sides: lines.filter(
      (side) => isBroken(side) === look.broken && isWrong(side) === look.wrong,
    ),
  }));

  const compact = useMemo(() => encodePuzzle(puzzle), [puzzle]);
  const playable = handlers !== undefined;
  const svgRef = useRef<SVGSVGElement>(null);
  useEffect(() => {
    // To the browser a quick stroke is a fling, even though nothing scrolls,
    // and it takes the next tap, on Undo say, for the one that stops the
    // fling: the tap has no click. A stroke whose moves are cancelled is no
    // fling. The moves of two fingers on the board are left to the browser,
    // which zooms the page with them, and so is what follows once it does.
    // React listens passively, so the listener is set by hand.
    const svg = svgRef.current;
    if (!playable || !svg) return;
    const cancel = (event: TouchEvent) => {
      if (event.targetTouches.length === 1 && event.cancelable) {
        event.preventDefault();
      }
    };
    svg.addEventListener("touchmove", cancel, { passive: false });
    return () => svg.removeEventListener("touchmove", cancel);
  }, [playable]);

  return (
    <svg
      ref={svgRef}
      className={playable ? "zebra-board zebra-playable" : "zebra-board"}
      data-puzzle={compact}
      data-solved={loop ? "" : undefined}
      // A screen reader keeps the keys for itself on an image, and hands them
      // on to an application.
      role={cursor ? "application" : label === undefined ? undefined : "img"}
      aria-label={label}
      aria-describedby={cursor?.describedBy}
      tabIndex={playable ? 0 : undefined}
      onContextMenu={playable ? (event) => event.preventDefault() : undefined}
      {...handlers}
      onKeyDown={cursor?.onKeyDown}
      // With `data-quiet` the board has the focus and does not show it, and
      // with `data-keys` it does even where the browser would not, since a
      // pointer gave it the focus. The attributes are not rendered, so that
      // `<PuzzleApp>` can set the first as well.
      onPointerDownCapture={
        playable
          ? ({ currentTarget }) => {
              currentTarget.toggleAttribute("data-quiet", true);
              currentTarget.removeAttribute("data-keys");
              cursor?.onLeave();
            }
          : undefined
      }
      onBlur={
        playable
          ? ({ currentTarget }) => {
              currentTarget.removeAttribute("data-quiet");
              currentTarget.removeAttribute("data-keys");
              cursor?.onLeave();
            }
          : undefined
      }
      viewBox={`${-left} ${-top} ${width} ${height}`}
      style={
        {
          "--zebra-board-cells": width / CELL,
          "--zebra-board-ratio": width / height,
        } as CSSProperties
      }
    >
      <g data-layer="background">
        <rect className="zebra-background" width={size} height={size} />
      </g>
      <g data-layer="shading">
        {cells
          .filter((cell) => !isBlack(puzzle, cell))
          .map((cell) => (
            <rect
              key={cell}
              data-cell={cell}
              className={grid.isDark(cell) ? "zebra-dark" : "zebra-light"}
              {...cellBox(grid, cell)}
            />
          ))}
      </g>
      <LitCells grid={grid} highlight={highlight} />
      {!loop && derived && derived.crowdedCells.length > 0 && (
        <g data-layer="crowded">
          {derived.crowdedCells.map((cell) => (
            <rect
              key={cell}
              data-cell={cell}
              className="zebra-crowded"
              {...cellBox(grid, cell)}
            />
          ))}
        </g>
      )}
      <g data-layer="grid">
        {grid.lines().map((line) => (
          <line
            key={lineId(line)}
            data-line={lineId(line)}
            data-state={tallies.get(lineId(line))?.state}
            className={
              countOf(puzzle, line) === null
                ? "zebra-grid"
                : "zebra-grid zebra-counted"
            }
            {...along(line, 0, size)}
          />
        ))}
      </g>
      <g data-layer="black">
        {puzzle.black.map((cell) => (
          <rect
            key={cell}
            data-cell={cell}
            className="zebra-black"
            {...cellBox(grid, cell)}
          />
        ))}
        {puzzle.black.map((cell) => (
          <rect
            key={cell}
            className="zebra-black-edge"
            strokeWidth={EDGE_W}
            {...cellBox(grid, cell, EDGE_INSET)}
          />
        ))}
      </g>
      <g data-layer="frame">
        <rect
          className="zebra-frame"
          width={size}
          height={size}
          strokeWidth={FRAME_W}
        />
        {counted.map(({ line }) => (
          <line
            key={lineId(line)}
            className="zebra-tick"
            {...along(line, -TICK, 0)}
          />
        ))}
      </g>
      {inspected && <InspectedBand grid={grid} split={inspected} />}
      <LitPlaces grid={grid} highlight={highlight} />
      <g data-layer="walls">
        {puzzle.walls.map((side) => (
          <line
            key={side}
            data-side={side}
            className="zebra-wall"
            strokeWidth={WALL_W}
            {...wallEnds(grid, side)}
          />
        ))}
      </g>
      <g data-layer="marks">
        {!loop &&
          derived?.autoCrosses.map((side) => (
            <Cross key={side} grid={grid} side={side} automatic />
          ))}
        {!loop &&
          board?.crosses.map((side) => (
            <Cross key={side} grid={grid} side={side} wrong={isWrong(side)} />
          ))}
        {lines.filter(isWrong).map((side) => (
          <RingCasing key={side} grid={grid} side={side} r={LINE_RING_R} />
        ))}
        {/* All lines of one look are painted as one path: strokes that
            overlap at the cell centres would show their ends there. The
            elements per line paint nothing themselves; they are there to be
            addressed. */}
        <path
          className="zebra-casing"
          strokeWidth={LOOP_W + CASING}
          d={pathOf(lines)}
        />
        {looks.map(({ broken, wrong, sides }) =>
          sides.length === 0 && (broken || wrong) ? null : (
            <path
              key={`${broken} ${wrong}`}
              className="zebra-line"
              data-broken={broken ? "" : undefined}
              data-wrong={wrong ? "" : undefined}
              strokeWidth={LOOP_W}
              d={pathOf(sides)}
            />
          ),
        )}
        {lines.map((side) => (
          <line
            key={side}
            data-side={side}
            data-broken={isBroken(side) ? "" : undefined}
            data-wrong={isWrong(side) ? "" : undefined}
            className="zebra-segment"
            strokeWidth={LOOP_W}
            {...lineEnds(grid, side)}
          />
        ))}
        {lines.filter(isWrong).map((side) => (
          <Ring key={side} grid={grid} side={side} r={LINE_RING_R} />
        ))}
      </g>
      {inspected && <InspectedPlaces grid={grid} split={inspected} />}
      <Ghosts grid={grid} highlight={highlight} />
      {/* A number alone says nothing to somebody who does not see where it
          stands. The player has a text about them. */}
      <g data-layer="labels" aria-hidden={cursor ? true : undefined}>
        {counted.map(({ line, count }) => {
          const at = line.index * CELL;
          const off = -TICK - TICK_GAP;
          const tally = tallies.get(lineId(line));
          // Where a tally stands over its count, each has a place of its own.
          const places =
            line.vertical && tallyRise !== null
              ? {
                  tally: { x: at, y: off - tallyRise },
                  count: { x: at, y: off },
                }
              : { tally: {}, count: {} };
          const text = (
            <text
              key={lineId(line)}
              data-line={lineId(line)}
              data-state={tally?.state}
              data-inspected={
                inspected && lineId(inspected.line) === lineId(line)
                  ? ""
                  : undefined
              }
              className="zebra-count"
              fontSize={countFont}
              {...(line.vertical
                ? { x: at, y: off, textAnchor: "middle" }
                : { x: off, y: at, dy: "0.36em", textAnchor: "end" })}
            >
              {tally && tally.drawn > 0 && (
                <tspan
                  className="zebra-tally"
                  fontSize={tallyFont}
                  {...places.tally}
                >
                  {`${tally.drawn}/`}
                </tspan>
              )}
              <tspan {...places.count}>{count}</tspan>
            </text>
          );
          if (!isLit(line)) return text;
          return (
            <g
              key={lineId(line)}
              data-broken={highlight.broken ? "" : undefined}
              className="zebra-lit"
            >
              <rect
                className="zebra-lit-count"
                {...countBox(drawing, line, count, tally?.drawn ?? 0)}
              />
              {text}
            </g>
          );
        })}
      </g>
      <g data-layer="refused">
        {refused.map((refusal) =>
          refusal.kind === "wall" ? (
            <line
              key={`wall-${refusal.side}`}
              data-side={refusal.side}
              className="zebra-refused"
              strokeWidth={WALL_W + 8}
              {...wallEnds(grid, refusal.side)}
            />
          ) : (
            <rect
              key={`cell-${refusal.cell}`}
              data-cell={refusal.cell}
              className="zebra-refused"
              {...cellBox(grid, refusal.cell)}
            />
          ),
        )}
      </g>
      <g data-layer="cursor">
        {cursor && (
          <Cursor grid={grid} cell={cursor.cell} waiting={cursor.waiting} />
        )}
      </g>
      {/* One element lies over the whole board and takes the pointer. It stays
          while everything under it is drawn anew: a touch whose target leaves
          the document can cost the tap after it its click. */}
      {playable && (
        <rect
          className="zebra-touch"
          x={-left}
          y={-top}
          width={width}
          height={height}
        />
      )}
    </svg>
  );
}

/**
 * The cell that the keys act on: four corners inside of it, and an arrow
 * towards each side while a direction is awaited. The style sheet shows it
 * only while the board has the focus and is played by key.
 */
function Cursor({
  grid,
  cell,
  waiting,
}: {
  grid: Grid;
  cell: number;
  waiting: BoardCursor["waiting"];
}) {
  const [x, y] = cellCentre(grid, cell);
  const far = CELL / 2 - CORNER_INSET;
  const near = far - CORNER_ARM;
  const corners = [
    [-1, -1],
    [1, -1],
    [1, 1],
    [-1, 1],
  ]
    .map(
      ([h, v]) =>
        `M${x + h * near} ${y + v * far}H${x + h * far}V${y + v * near}`,
    )
    .join("");
  return (
    <g
      className="zebra-cursor"
      data-cursor={cell}
      data-waiting={waiting || undefined}
    >
      <path
        className="zebra-casing"
        strokeWidth={CORNER_W + CORNER_RIM}
        d={corners}
      />
      <path strokeWidth={CORNER_W} d={corners} />
      {waiting &&
        [0, 90, 180, 270].map((angle) => (
          <path
            key={angle}
            className="zebra-arrow"
            strokeWidth={CORNER_RIM}
            d="M0 -36L13 -19H-13Z"
            transform={`translate(${x} ${y}) rotate(${angle})`}
          />
        ))}
    </g>
  );
}

interface CrossProps {
  grid: Grid;
  side: number;
  /** An automatic cross: smaller and fainter than one of the player. */
  automatic?: boolean;
  /** A dashed ring round the cross says that it is wrong. */
  wrong?: boolean;
}

function Cross({ grid, side, automatic, wrong }: CrossProps) {
  const [x, y] = sideCentre(grid, side);
  const r = automatic ? CROSS_R * AUTO_CROSS : CROSS_R;
  const d =
    `M${x - r} ${y - r}L${x + r} ${y + r}` +
    `M${x - r} ${y + r}L${x + r} ${y - r}`;
  return (
    <g
      data-side={side}
      data-wrong={wrong ? "" : undefined}
      className={automatic ? "zebra-cross zebra-auto" : "zebra-cross"}
    >
      <path className="zebra-casing" strokeWidth={CROSS_W + CASING} d={d} />
      <path strokeWidth={CROSS_W} d={d} />
      {wrong && (
        <>
          <RingCasing grid={grid} side={side} r={RING_R} />
          <Ring grid={grid} side={side} r={RING_R} />
        </>
      )}
    </g>
  );
}

interface RingProps {
  grid: Grid;
  side: number;
  r: number;
}

/**
 * The sign of a wrong mark: a dashed ring round the middle of its side. A line
 * goes through two of the gaps, and stays whole.
 */
function Ring({ grid, side, r }: RingProps) {
  const [cx, cy] = sideCentre(grid, side);
  const period = (2 * Math.PI * r) / RING_DASHES;
  const dash = period * RING_DASH;
  return (
    <circle
      className="zebra-ring"
      strokeWidth={RING_W}
      strokeDasharray={`${dash} ${period - dash}`}
      // The circle begins on the right. The middle of a gap is there.
      strokeDashoffset={(period + dash) / 2}
      {...{ cx, cy, r }}
    />
  );
}

/** The rim of a ring, which would cut a line that it lay on. */
function RingCasing({ grid, side, r }: RingProps) {
  const [cx, cy] = sideCentre(grid, side);
  return (
    <circle
      className="zebra-casing"
      strokeWidth={RING_W + CASING}
      {...{ cx, cy, r }}
    />
  );
}

/** The value of `data-line` for a grid line. */
function lineId({ vertical, index }: Line): string {
  return `${vertical ? "v" : "h"}${index}`;
}

/**
 * The ends of the bar of a wall. It reaches past the ends of its side by half
 * its width, which closes the corner with a wall that meets it there, but not
 * beyond the outer edge of the frame.
 */
function wallEnds(grid: Grid, side: number) {
  const [r, c] = grid.sideRC(side);
  const vertical = grid.isVSide(side);
  const start = (vertical ? r : c) * CELL;
  const edge = FRAME_W / 2;
  return along(
    { vertical, index: (vertical ? c : r) + 1 },
    Math.max(start - WALL_W / 2, -edge),
    Math.min(start + CELL + WALL_W / 2, grid.n * CELL + edge),
  );
}
