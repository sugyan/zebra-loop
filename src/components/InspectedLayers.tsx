import type { Grid } from "../grid";
import type { ColourSplit } from "../utils/colour-split";
import { CELL, along, sideCentre } from "../utils/geometry";

/*
 * What a board shows of a grid line whose count is split by colour. The widths
 * are in units of the viewBox, see `BoardView.tsx`.
 */
const BAND_W = 26;
/**
 * A disc and a ring are of one size. The ring is drawn inside of the edge of the
 * disc, and has a hollow that is wide enough to be seen on the smallest board.
 */
const PLACE_R = 19;
const RING_W = 7;
/** The rim that keeps a marker clear of the line and the band under it. */
const RIM_W = 5;

interface InspectedProps {
  grid: Grid;
  split: ColourSplit;
}

/** The band along the whole grid line, under the marks. */
export function InspectedBand({ grid, split }: InspectedProps) {
  return (
    <g data-layer="inspected">
      <line
        className="zebra-inspected"
        strokeWidth={BAND_W}
        {...along(split.line, 0, grid.n * CELL)}
      />
    </g>
  );
}

/**
 * A marker in the middle of each place: a disc where the cell before it is dark,
 * a ring where it is light. They lie over the lines.
 */
export function InspectedPlaces({ grid, split }: InspectedProps) {
  return (
    <g data-layer="places">
      {split.places.map(({ side, kind, drawn }) => {
        const [cx, cy] = sideCentre(grid, side);
        const r = kind === "dark" ? PLACE_R : PLACE_R - RING_W / 2;
        return (
          <g
            key={side}
            className="zebra-place"
            data-kind={kind}
            data-side={side}
            data-drawn={drawn ? "" : undefined}
          >
            <circle className="zebra-rim" cx={cx} cy={cy} r={PLACE_R + RIM_W} />
            <circle strokeWidth={RING_W} cx={cx} cy={cy} r={r} />
          </g>
        );
      })}
    </g>
  );
}
