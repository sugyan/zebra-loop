import { Fragment } from "react";
import type { Grid } from "../grid";
import { outlineOf, type GhostMark, type Highlight } from "../hints/picture";
import {
  CELL,
  along,
  cellBox,
  cellCentre,
  lineEnds,
  sideCentre,
} from "../utils/geometry";

/*
 * What a hint lights up on a board. Its marks are hollow, so that by their
 * shape too they are none of the player's. The widths are in units of the
 * viewBox, see `BoardView.tsx`.
 */
const LINE_W = 20;
const PLACE_W = 20;
const PLACE_L = 58;
const FRAME_W = 9;
const CHAIN_W = 46;
/** The ring round an end of a chain. */
const END_R = 19;
const END_W = 6;
const GHOST_W = 23;
const GHOST_CROSS_R = 19;
const GHOST_CROSS_W = 14;
/** How much of the width of a ghost its hollow takes. */
const HOLLOW = 0.45;
/** The disc under the label of a ghost, and the arms of a cross round it. */
const LABEL_R = 20;
const LABEL_FONT = 31;
const LABEL_W = 4;
const LABELLED_CROSS_R = 27;

interface LayerProps {
  grid: Grid;
  highlight: Highlight;
}

/** The tint of the cells, under everything that is drawn on them. */
export function LitCells({ grid, highlight }: LayerProps) {
  const { cells = [], byColour = false } = highlight;
  if (cells.length === 0) return null;
  const tint = (cell: number) =>
    byColour
      ? grid.isDark(cell)
        ? "zebra-lit-dark"
        : "zebra-lit-light"
      : "zebra-lit-cell";
  return (
    <g data-layer="lit-cells">
      {cells.map((cell) => (
        <rect
          key={cell}
          data-cell={cell}
          className={tint(cell)}
          {...cellBox(grid, cell)}
        />
      ))}
    </g>
  );
}

/** Grid lines, sides, a frame and a chain, under the marks. */
export function LitPlaces({ grid, highlight }: LayerProps) {
  const { lines = [], sides = [], framed = [], gaps, chain = [] } = highlight;
  if ([lines, sides, framed, chain].every((lit) => lit.length === 0)) {
    return null;
  }
  const point = (id: number) => {
    const [r, c] = grid.pointRC(id);
    return `${c * CELL} ${r * CELL}`;
  };
  return (
    <g data-layer="lit">
      {lines.map((line) => (
        <line
          key={`${line.vertical} ${line.index}`}
          className="zebra-lit-line"
          strokeWidth={LINE_W}
          {...along(line, 0, grid.n * CELL)}
        />
      ))}
      {framed.length > 0 && (
        <path
          className="zebra-lit-frame"
          strokeWidth={FRAME_W}
          d={outlineOf(grid, framed, gaps)
            .map(([from, to]) => `M${point(from)}L${point(to)}`)
            .join("")}
        />
      )}
      {sides.map((side) => (
        // Hollow too: a solid bar could be taken for a wall.
        <g key={side} data-side={side} className="zebra-lit-side">
          <line strokeWidth={PLACE_W} {...alongSide(grid, side)} />
          <line
            className="zebra-hollow"
            strokeWidth={PLACE_W * HOLLOW}
            {...alongSide(grid, side)}
          />
        </g>
      ))}
      {chain.length > 0 && (
        <path
          className="zebra-lit-chain"
          strokeWidth={CHAIN_W}
          d={`M${chain.map((cell) => cellCentre(grid, cell).join(" ")).join("L")}`}
        />
      )}
    </g>
  );
}

/** The marks of a hint, and the ends of a chain, over the marks of the player. */
export function Ghosts({ grid, highlight }: LayerProps) {
  const { ghosts = [], chain = [] } = highlight;
  if (ghosts.length === 0 && chain.length === 0) return null;
  const ends =
    chain[0] === chain.at(-1) ? [] : [chain[0], chain[chain.length - 1]];
  // The hollows come after all the edges, so that lines that meet are open to
  // each other. The crosses stand on the lines, and the labels on both.
  const layers = (["line", "cross"] as const).map((mark) =>
    ghosts.filter((ghost) => ghost.mark === mark),
  );
  return (
    <g data-layer="ghosts" className="zebra-ghosts">
      {layers.map((layer, i) => (
        <Fragment key={i}>
          {layer.map((ghost) => (
            <path
              key={ghost.side}
              data-side={ghost.side}
              data-mark={ghost.mark}
              strokeWidth={widthOf(ghost)}
              d={ghostPath(grid, ghost)}
            />
          ))}
          {layer.map((ghost) => (
            <path
              key={ghost.side}
              className="zebra-hollow"
              strokeWidth={widthOf(ghost) * HOLLOW}
              d={ghostPath(grid, ghost)}
            />
          ))}
        </Fragment>
      ))}
      {ghosts.map(({ side, label }) => {
        if (label === undefined) return null;
        const [x, y] = sideCentre(grid, side);
        return (
          <g
            key={side}
            data-side={side}
            data-assumed={label === "?" ? "" : undefined}
            className="zebra-ghost-label"
          >
            <circle strokeWidth={LABEL_W} cx={x} cy={y} r={LABEL_R} />
            <text x={x} y={y} dy="0.36em" fontSize={LABEL_FONT}>
              {label}
            </text>
          </g>
        );
      })}
      {ends.map((cell) => {
        const [cx, cy] = cellCentre(grid, cell);
        return (
          <circle
            key={cell}
            data-end={cell}
            className="zebra-lit-end"
            strokeWidth={END_W}
            cx={cx}
            cy={cy}
            r={END_R}
          />
        );
      })}
    </g>
  );
}

const widthOf = ({ mark }: GhostMark) =>
  mark === "line" ? GHOST_W : GHOST_CROSS_W;

function ghostPath(grid: Grid, { side, mark, label }: GhostMark): string {
  if (mark === "line") {
    const { x1, y1, x2, y2 } = lineEnds(grid, side);
    return `M${x1} ${y1}L${x2} ${y2}`;
  }
  const [x, y] = sideCentre(grid, side);
  const r = label === undefined ? GHOST_CROSS_R : LABELLED_CROSS_R;
  return (
    `M${x - r} ${y - r}L${x + r} ${y + r}` +
    `M${x - r} ${y + r}L${x + r} ${y - r}`
  );
}

/** The middle part of a side, along it. */
function alongSide(grid: Grid, side: number) {
  const [x, y] = sideCentre(grid, side);
  const half = PLACE_L / 2;
  return grid.isVSide(side)
    ? { x1: x, y1: y - half, x2: x, y2: y + half }
    : { x1: x - half, y1: y, x2: x + half, y2: y };
}
