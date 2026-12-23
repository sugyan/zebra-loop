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
 * What a hint lights up on a board. The marks that it proposes are yellow with a
 * dark edge, so that by their shape too they are none of the player's. Those that
 * a what-if only tries have the colour of that edge and no filling: a thin dashed
 * line, a thin cross. Nothing else has either look: what a hint only points at is
 * a tint or a glow, without an edge. Where a rule breaks in the end it is red, and
 * without a glow: a grid line and a frame are of the full red, and inside of a
 * frame, or of the band under a loop, is a paler one that lines and trials show
 * on. The widths are in units of the viewBox, see `BoardView.tsx`.
 */
const LINE_W = 20;
const FRAME_W = 14;
const CHAIN_W = 46;
/** The red rim of a chain that breaks a rule, on either side. */
const CHAIN_RIM = 6;
/** The disc behind an end of a chain, which is wider than the chain. */
const END_R = 35;
/**
 * The glow along a side, from its soft rim to its core. It is as long as the
 * side and lies on the border, where a line would go through it.
 */
const GLOW_L = 84;
const GLOW = [
  { width: 54, opacity: 0.3 },
  { width: 38, opacity: 0.5 },
  { width: 20, opacity: 1 },
];
/**
 * The glow round the middle of a side, about as wide as the other is long. A
 * mark stands on it, so its core is less strong.
 */
const SPOT = [
  { r: 42, opacity: 0.3 },
  { r: 36, opacity: 0.35 },
  { r: 29, opacity: 0.45 },
];
/** The halo round the piece of a line that crosses a side. */
const HALO_W = 58;
const HALO_L = 16;
const GHOST_W = 23;
const GHOST_CROSS_R = 19;
const GHOST_CROSS_W = 14;
/** How much of the width of a ghost its hollow takes. */
const HOLLOW = 0.45;
/**
 * A mark that is only tried. The dashes of a line begin at the centres of both
 * cells, and a whole one shows before the disc of the label.
 */
const TRIAL_W = 9;
const TRIAL_DASHES = "11 6.5";
const TRIAL_CROSS_W = 6.5;
/** The disc under the label of a ghost, and the arms of a cross round it. */
const LABEL_R = 20;
const LABEL_FONT = 31;
const LABEL_W = 4;
const LABELLED_CROSS_R = 27;
/**
 * The arms of the cross that a what-if supposes. They reach out of the glow round
 * it, or they would look like its rays, but not to the rim of a line through the
 * middle of the cell, nor to the disc of the next side.
 */
const ASSUMED_CROSS_R = 34;
const ASSUMED_CROSS_W = 9;

interface LayerProps {
  grid: Grid;
  highlight: Highlight;
}

/** The tint of the cells, under everything that is drawn on them. */
export function LitCells({ grid, highlight }: LayerProps) {
  const { cells = [], byColour = false, broken } = highlight;
  if (cells.length === 0) return null;
  const tint = (cell: number) =>
    byColour && !broken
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
          data-broken={broken ? "" : undefined}
          className={tint(cell)}
          {...cellBox(grid, cell)}
        />
      ))}
    </g>
  );
}

/** Grid lines, sides, a frame and a chain, under the marks. */
export function LitPlaces({ grid, highlight }: LayerProps) {
  const {
    lines = [],
    sides = [],
    spots = [],
    crossings = [],
    framed = [],
    gaps,
    chain = [],
    broken,
  } = highlight;
  // The glows and the halos are never where the rule breaks.
  const red = broken ? "" : undefined;
  if (
    [lines, sides, spots, crossings, framed, chain].every(
      (lit) => lit.length === 0,
    )
  ) {
    return null;
  }
  const ends =
    chain[0] === chain.at(-1) ? [] : [chain[0], chain[chain.length - 1]];
  const chainPath = `M${chain.map((cell) => cellCentre(grid, cell).join(" ")).join("L")}`;
  const point = (id: number) => {
    const [r, c] = grid.pointRC(id);
    return `${c * CELL} ${r * CELL}`;
  };
  return (
    <g data-layer="lit">
      {lines.map((line) => (
        <line
          key={`${line.vertical} ${line.index}`}
          data-broken={red}
          className="zebra-lit-line"
          strokeWidth={LINE_W}
          {...along(line, 0, grid.n * CELL)}
        />
      ))}
      {framed.length > 0 && (
        <path
          data-broken={red}
          className="zebra-lit-frame"
          strokeWidth={FRAME_W}
          d={outlineOf(grid, framed, gaps)
            .map(([from, to]) => `M${point(from)}L${point(to)}`)
            .join("")}
        />
      )}
      {chain.length > 0 && (
        <path
          data-broken={red}
          className="zebra-lit-chain"
          strokeWidth={CHAIN_W}
          d={chainPath}
        />
      )}
      {ends.map((cell) => {
        const [cx, cy] = cellCentre(grid, cell);
        return (
          <circle
            key={cell}
            data-end={cell}
            data-broken={red}
            className="zebra-lit-end"
            cx={cx}
            cy={cy}
            r={END_R}
          />
        );
      })}
      {broken && chain.length > 0 && (
        <path
          data-broken={red}
          className="zebra-lit-inside"
          strokeWidth={CHAIN_W - 2 * CHAIN_RIM}
          d={chainPath}
        />
      )}
      {/* The glows lie over the band, which can lead through the side of one. */}
      {sides.map((side) => (
        <g key={side} data-side={side} className="zebra-lit-side">
          {GLOW.map(({ width, opacity }) => (
            <line
              key={width}
              strokeWidth={width}
              strokeOpacity={opacity}
              {...alongSide(grid, side, GLOW_L - width)}
            />
          ))}
        </g>
      ))}
      {spots.map((side) => {
        const [cx, cy] = sideCentre(grid, side);
        return (
          <g key={side} data-side={side} className="zebra-lit-spot">
            {SPOT.map(({ r, opacity }) => (
              <circle key={r} cx={cx} cy={cy} r={r} fillOpacity={opacity} />
            ))}
          </g>
        );
      })}
      {crossings.map((side) => (
        <line
          key={side}
          data-side={side}
          className="zebra-lit-crossing"
          strokeWidth={HALO_W}
          {...acrossSide(grid, side, HALO_L)}
        />
      ))}
    </g>
  );
}

/** The marks of a hint, over those of the player. */
export function Ghosts({ grid, highlight }: LayerProps) {
  const { ghosts = [] } = highlight;
  if (ghosts.length === 0) return null;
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
              data-trial={ghost.trial ? "" : undefined}
              strokeWidth={widthOf(ghost)}
              strokeDasharray={
                ghost.trial && ghost.mark === "line" ? TRIAL_DASHES : undefined
              }
              d={ghostPath(grid, ghost)}
            />
          ))}
          {layer
            .filter((ghost) => !ghost.trial)
            .map((ghost) => (
              <path
                key={ghost.side}
                className="zebra-hollow"
                strokeWidth={widthOf(ghost) * HOLLOW}
                d={ghostPath(grid, ghost)}
              />
            ))}
        </Fragment>
      ))}
      {ghosts.map((ghost) => {
        const { side, label } = ghost;
        if (label === undefined) return null;
        const [x, y] = sideCentre(grid, side);
        return (
          <g
            key={side}
            data-side={side}
            data-assumed={isAssumed(ghost) ? "" : undefined}
            className="zebra-ghost-label"
          >
            <circle strokeWidth={LABEL_W} cx={x} cy={y} r={LABEL_R} />
            <text x={x} y={y} dy="0.36em" fontSize={LABEL_FONT}>
              {label}
            </text>
          </g>
        );
      })}
    </g>
  );
}

/** Whether a ghost is the mark that a what-if supposes. */
const isAssumed = ({ label }: GhostMark) => label === "?";

function widthOf(ghost: GhostMark): number {
  const { mark, trial } = ghost;
  if (trial && mark === "cross" && isAssumed(ghost)) return ASSUMED_CROSS_W;
  if (trial) return mark === "line" ? TRIAL_W : TRIAL_CROSS_W;
  return mark === "line" ? GHOST_W : GHOST_CROSS_W;
}

function ghostPath(grid: Grid, ghost: GhostMark) {
  const { side, mark, label, trial } = ghost;
  const [x, y] = sideCentre(grid, side);
  if (mark === "line") {
    const { x1, y1, x2, y2 } = lineEnds(grid, side);
    // Dashes begin anew with each part, so that both halves look the same.
    return trial
      ? `M${x1} ${y1}L${x} ${y}M${x2} ${y2}L${x} ${y}`
      : `M${x1} ${y1}L${x2} ${y2}`;
  }
  const r =
    label === undefined
      ? GHOST_CROSS_R
      : isAssumed(ghost)
        ? ASSUMED_CROSS_R
        : LABELLED_CROSS_R;
  return (
    `M${x - r} ${y - r}L${x + r} ${y + r}` +
    `M${x - r} ${y + r}L${x + r} ${y - r}`
  );
}

/** A piece of the border that a side is, round its middle. */
function alongSide(grid: Grid, side: number, length: number) {
  return pieceAt(grid, side, length, grid.isVSide(side));
}

/** A piece of the line that crosses a side, round the border. */
function acrossSide(grid: Grid, side: number, length: number) {
  return pieceAt(grid, side, length, !grid.isVSide(side));
}

function pieceAt(grid: Grid, side: number, length: number, vertical: boolean) {
  const [x, y] = sideCentre(grid, side);
  const half = length / 2;
  return vertical
    ? { x1: x, y1: y - half, x2: x, y2: y + half }
    : { x1: x - half, y1: y, x2: x + half, y2: y };
}
