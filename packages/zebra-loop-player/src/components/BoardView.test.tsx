// @vitest-environment happy-dom
import { act, type ComponentProps } from "react";
import { createRoot, type Root } from "react-dom/client";
import { afterEach, describe, expect, it } from "vitest";
import * as fixtures from "../fixtures";
import { Grid } from "../grid";
import type { Highlight } from "../hints/picture";
import { marksOn, puzzleOf, tour, sidesAlong } from "../test-boards";
import type { Board, Puzzle } from "../types";
import { derive } from "../utils/derive";
import { decodePuzzle } from "../utils/encoding";
import { BoardDrawing } from "./BoardView";

type BoardDrawingProps = ComponentProps<typeof BoardDrawing>;

// Lets React know that the updates below are wrapped in act().
(
  globalThis as { IS_REACT_ACT_ENVIRONMENT?: boolean }
).IS_REACT_ACT_ENVIRONMENT = true;

const { tutorial6, easy8, black8 } = fixtures;

let root: Root | null = null;

/** Draws a board and gives its SVG. */
function draw(props: BoardDrawingProps): SVGSVGElement {
  const container = document.createElement("div");
  root = createRoot(container);
  act(() => root!.render(<BoardDrawing {...props} />));
  return container.querySelector("svg")!;
}

afterEach(() => {
  act(() => root?.unmount());
  root = null;
});

const all = (svg: Element, selector: string) => [
  ...svg.querySelectorAll(selector),
];

/** The attributes `names` of an element, as numbers. */
const numbers = (element: Element, ...names: string[]) =>
  names.map((name) => Number(element.getAttribute(name)));

/** The values of a `data-` attribute that holds ids, ascending. */
const ids = (elements: Element[], name: string) =>
  elements
    .map((element) => Number(element.getAttribute(name)))
    .sort((a, b) => a - b);

/** The strokes of the path that paints the lines, each as x1, y1, x2, y2. */
const painted = (svg: Element) =>
  svg
    .querySelector(".zebra-line")!
    .getAttribute("d")!
    .split("M")
    .slice(1)
    .map((stroke) => stroke.split(/[ L]/).map(Number));

it("has the compact form of its puzzle on the root, marks or not", () => {
  const { puzzle, solution } = black8;
  const taken = (svg: Element) =>
    decodePuzzle(svg.getAttribute("data-puzzle")!);
  const svg = draw({ puzzle });
  expect(taken(svg)).toEqual(puzzle);
  const board = { lines: solution.lines, crosses: [] };
  act(() => root!.render(<BoardDrawing puzzle={puzzle} board={board} />));
  expect(taken(svg)).toEqual(puzzle);
  act(() => root!.render(<BoardDrawing puzzle={easy8.puzzle} />));
  expect(taken(svg)).toEqual(easy8.puzzle);
});

describe("the drawing of a board", () => {
  it.each([
    { name: "tutorial6", cells: 36, black: [], walls: [39], counts: 5 },
    { name: "easy8", cells: 64, black: [], walls: [41, 52, 73], counts: 10 },
    { name: "black8", cells: 64, black: [3, 50], walls: [], counts: 7 },
  ] as const)(
    "draws the cells, black cells, walls and counts of $name",
    ({ name, cells, black, walls, counts }) => {
      const { puzzle } = fixtures[name];
      const svg = draw({ puzzle });

      // Every cell is there once, shaded or black.
      expect(ids(all(svg, "[data-cell]"), "data-cell")).toEqual(
        Array.from({ length: cells }, (_, cell) => cell),
      );
      const blackCells = all(svg, "[data-layer=black] [data-cell]");
      expect(ids(blackCells, "data-cell")).toEqual(black);
      expect(
        ids(all(svg, "[data-layer=walls] [data-side]"), "data-side"),
      ).toEqual(walls);
      expect(all(svg, "[data-layer=labels] text")).toHaveLength(counts);
      expect(all(svg, ".zebra-tick")).toHaveLength(counts);
      expect(all(svg, "[data-layer=grid] line")).toHaveLength(
        2 * (puzzle.n - 1),
      );
      // Nothing is marked on it.
      expect(all(svg, "[data-layer=marks] [data-side]")).toEqual([]);
      expect(painted(svg)).toEqual([]);
    },
  );

  it("draws a cell where its row and column are", () => {
    const svg = draw({ puzzle: black8.puzzle });
    const box = (cell: number) =>
      numbers(svg.querySelector(`[data-cell="${cell}"]`)!, "x", "y");
    expect(box(3)).toEqual([300, 0]); // row 0, column 3
    expect(box(50)).toEqual([200, 600]); // row 6, column 2
    expect(box(63)).toEqual([700, 700]);
  });

  it("puts each count at the end of its own grid line", () => {
    const svg = draw({ puzzle: easy8.puzzle });
    const labels = all(svg, "[data-layer=labels] text").map((text) => [
      text.getAttribute("data-line"),
      text.textContent,
    ]);
    expect(labels).toEqual([
      ["v2", "4"],
      ["v4", "4"],
      ["v5", "4"],
      ["v7", "4"],
      ["h1", "2"],
      ["h2", "8"],
      ["h3", "6"],
      ["h4", "6"],
      ["h5", "4"],
      ["h7", "6"],
    ]);

    for (const text of all(svg, "[data-layer=labels] text")) {
      const id = text.getAttribute("data-line")!;
      const at = Number(id.slice(1)) * 100;
      const line = svg.querySelector(`[data-layer=grid] [data-line=${id}]`)!;
      const ends = numbers(line, "x1", "y1", "x2", "y2");
      const [x, y] = numbers(text, "x", "y");
      if (id.startsWith("v")) {
        // Above the frame, on the line that runs from top to bottom.
        expect(ends).toEqual([at, 0, at, 800]);
        expect(x).toBe(at);
        expect(y).toBeLessThan(0);
      } else {
        // Left of the frame, on the line that runs from left to right.
        expect(ends).toEqual([0, at, 800, at]);
        expect(y).toBe(at);
        expect(x).toBeLessThan(0);
      }
    }
  });

  it("draws the grid lines with a count stronger, and a 0 is a count", () => {
    const puzzle: Puzzle = {
      n: 3,
      black: [],
      walls: [],
      vertical: [null, 0],
      horizontal: [2, null],
    };
    const svg = draw({ puzzle });
    expect(
      all(svg, ".zebra-counted").map((line) => line.getAttribute("data-line")),
    ).toEqual(["v2", "h1"]);
    expect(
      all(svg, "[data-layer=labels] text").map((text) => text.textContent),
    ).toEqual(["0", "2"]);
  });

  it("shades the open cells as a checkerboard, dark in the top left corner", () => {
    const svg = draw({ puzzle: black8.puzzle });
    const shaded = (name: string) => ids(all(svg, name), "data-cell");
    const cells = Array.from({ length: 64 }, (_, cell) => cell).filter(
      (cell) => cell !== 3 && cell !== 50,
    );
    const isDark = (cell: number) =>
      (Math.floor(cell / 8) + (cell % 8)) % 2 === 0;
    expect(shaded(".zebra-dark")).toEqual(cells.filter(isDark));
    expect(shaded(".zebra-light")).toEqual(cells.filter((c) => !isDark(c)));
    expect(shaded(".zebra-dark")).toContain(0);
  });

  it("draws a line inside the border of each black cell, over it", () => {
    const layer = draw({ puzzle: black8.puzzle }).querySelector(
      "[data-layer=black]",
    )!;
    const boxes = (name: string) =>
      all(layer, name).map((e) => numbers(e, "x", "y", "width", "height"));
    expect(boxes(".zebra-black")).toEqual([
      [300, 0, 100, 100],
      [200, 600, 100, 100],
    ]);
    const edges = all(layer, ".zebra-black-edge");
    const [width] = numbers(edges[0], "stroke-width");
    const [[x, y, w, h]] = boxes(".zebra-black-edge");
    expect(edges).toHaveLength(2);
    expect(x - width / 2).toBeGreaterThan(300);
    expect(y - width / 2).toBeGreaterThan(0);
    expect([2 * (x - 300) + w, 2 * y + h]).toEqual([100, 100]);
    expect(layer.lastElementChild).toBe(edges[1]);
  });

  it("draws a wall along its side, up to the outer edge of the frame", () => {
    const walled: Puzzle = {
      n: 3,
      black: [],
      walls: [0, 2, 9], // right of (0, 0) and of (1, 0), under (1, 0)
      vertical: [null, null],
      horizontal: [null, null],
    };
    const svg = draw({ puzzle: walled });
    const ends = (side: number) =>
      numbers(
        svg.querySelector(`.zebra-wall[data-side="${side}"]`)!,
        "x1",
        "y1",
        "x2",
        "y2",
      );
    expect(ends(0)).toEqual([100, -3, 100, 106]);
    expect(ends(2)).toEqual([100, 94, 100, 206]);
    expect(ends(9)).toEqual([-3, 200, 106, 200]);
  });

  it.each([
    ["tutorial6", tutorial6],
    ["easy8", easy8],
    ["black8", black8],
  ])("draws the loop of %s through every open cell", (_, fixture) => {
    const { puzzle, solution } = fixture;
    const svg = draw({ puzzle, loop: solution });
    const segments = all(svg, ".zebra-segment");
    const open = puzzle.n ** 2 - puzzle.black.length;
    expect(segments).toHaveLength(open);
    expect(ids(segments, "data-side")).toEqual(solution.lines);
    // What is painted is these segments.
    expect(painted(svg)).toEqual(
      segments.map((segment) => numbers(segment, "x1", "y1", "x2", "y2")),
    );

    // Two segments end at the centre of every open cell, none anywhere else.
    const ends = new Map<string, number>();
    for (const segment of segments) {
      const [x1, y1, x2, y2] = numbers(segment, "x1", "y1", "x2", "y2");
      expect(Math.abs(x2 - x1) + Math.abs(y2 - y1)).toBe(100);
      for (const at of [`${x1},${y1}`, `${x2},${y2}`]) {
        ends.set(at, (ends.get(at) ?? 0) + 1);
      }
    }
    const grid = new Grid(puzzle.n);
    const centres = Array.from({ length: grid.nCells }, (_, cell) => cell)
      .filter((cell) => !puzzle.black.includes(cell))
      .map((cell) => {
        const [r, c] = grid.cellRC(cell);
        return `${c * 100 + 50},${r * 100 + 50}`;
      });
    expect([...ends.keys()].sort()).toEqual(centres.sort());
    expect(new Set(ends.values())).toEqual(new Set([2]));
  });

  it("draws the marks of a board: lines, and crosses on their sides", () => {
    const { puzzle } = tutorial6;
    const svg = draw({ puzzle, board: { lines: [0, 30], crosses: [1, 35] } });
    expect(ids(all(svg, ".zebra-segment"), "data-side")).toEqual([0, 30]);
    expect(
      numbers(all(svg, ".zebra-segment")[1], "x1", "y1", "x2", "y2"),
    ).toEqual([50, 50, 50, 150]);
    const crosses = all(svg, ".zebra-cross");
    expect(ids(crosses, "data-side")).toEqual([1, 35]);
    // Side 1 is right of cell (0, 1), side 35 under cell (0, 5).
    const starts = crosses.map(
      (x) => x.querySelector("path")!.getAttribute("d")!.split("L")[0],
    );
    expect(starts).toEqual(["M189 39", "M539 89"]);
    expect(svg.hasAttribute("data-solved")).toBe(false);
  });

  it("draws a finished loop alone", () => {
    const { puzzle, solution } = tutorial6;
    const svg = draw({
      puzzle,
      board: { lines: [5], crosses: [11] },
      loop: solution,
    });
    expect(ids(all(svg, ".zebra-segment"), "data-side")).toEqual(
      solution.lines,
    );
    expect(all(svg, ".zebra-cross")).toEqual([]);
    expect(svg.hasAttribute("data-solved")).toBe(true);
  });

  it("keeps everything that it draws inside its box", () => {
    const wide: Puzzle = {
      n: 10,
      black: [],
      walls: [],
      vertical: [10, ...Array<null>(8).fill(null)],
      horizontal: [10, ...Array<null>(8).fill(null)],
    };
    for (const puzzle of [tutorial6.puzzle, easy8.puzzle, wide]) {
      const svg = draw({ puzzle });
      const [x, y, width, height] = svg
        .getAttribute("viewBox")!
        .split(" ")
        .map(Number);
      const size = puzzle.n * 100;
      expect(x + width).toBeGreaterThan(size + 3);
      expect(y + height).toBeGreaterThan(size + 3);
      for (const text of all(svg, "text")) {
        const [tx, ty, font] = numbers(text, "x", "y", "font-size");
        if (text.getAttribute("text-anchor") === "end") {
          // A bold digit is about 0.6 of the font size wide.
          expect(tx - text.textContent!.length * font * 0.6).toBeGreaterThan(x);
        } else {
          expect(ty - font * 0.8).toBeGreaterThan(y);
        }
      }
      act(() => root?.unmount());
    }
  });

  describe("with what derives from the marks", () => {
    const grid = new Grid(4);
    const [v, h] = [grid.vSide.bind(grid), grid.hSide.bind(grid)];
    /** Two crossings of the vertical line 2, four of the horizontal one. */
    const counted = puzzleOf(4, {
      vertical: [null, 2, null],
      horizontal: [null, 4, null],
    });
    const drawMarks = (
      board: Partial<Board>,
      props: Partial<BoardDrawingProps> = {},
      { puzzle = counted, autoCrosses = true } = {},
    ) =>
      draw({
        puzzle,
        board: { lines: [], crosses: [], ...board },
        derived: derive(puzzle, marksOn(puzzle.n, board), { autoCrosses }),
        ...props,
      });
    const counts = (svg: Element) =>
      all(svg, ".zebra-count").map((text) => [
        text.textContent,
        text.getAttribute("data-state"),
      ]);

    it("draws the automatic crosses smaller than those of the player", () => {
      const svg = drawMarks({ lines: [v(1, 0), h(1, 1)], crosses: [v(1, 1)] });
      const width = (cross: Element) => {
        const [x1, , x2] = cross
          .querySelector("path")!
          .getAttribute("d")!
          .split(/[ LM]/)
          .slice(1)
          .map(Number);
        return x2 - x1;
      };
      const [auto] = all(svg, ".zebra-cross.zebra-auto");
      const [own] = all(svg, ".zebra-cross:not(.zebra-auto)");
      expect(all(svg, ".zebra-cross")).toHaveLength(2);
      expect(ids([auto, own], "data-side")).toEqual([v(1, 1), h(0, 1)]);
      expect(width(auto) / width(own)).toBeCloseTo(0.72);
    });

    it("shows the tally of a count from its first line on", () => {
      expect(counts(drawMarks({}))).toEqual([
        ["2", "untouched"],
        ["4", "untouched"],
      ]);
      act(() => root?.unmount());
      expect(counts(drawMarks({ lines: [v(2, 1), v(3, 1), h(1, 0)] }))).toEqual(
        [
          ["2/2", "met"],
          ["1/4", "started"],
        ],
      );
    });

    it("marks a count that is broken along its whole grid line", () => {
      const svg = drawMarks({ crosses: [h(1, 0)] });
      expect(counts(svg)).toEqual([
        ["2", "untouched"],
        ["4", "broken"],
      ]);
      const red = all(svg, ".zebra-grid[data-state=broken]");
      expect(red.map((line) => line.getAttribute("data-line"))).toEqual(["h2"]);
    });

    it("paints broken, wrong and other lines each in their own look", () => {
      // A loop closed too early, with one line that the player checked, and
      // two lines elsewhere, one of them checked.
      const ring = [v(0, 0), h(0, 1), v(1, 0), h(0, 0)];
      const wrong = new Set([v(1, 0), v(3, 0)]);
      const lines = [...ring, v(3, 0), v(3, 2)];
      const svg = drawMarks({ lines }, { wrong });
      const looks = all(svg, ".zebra-line").map((path) => [
        path.hasAttribute("data-broken"),
        path.hasAttribute("data-wrong"),
        path.hasAttribute("stroke-dasharray"),
        path.getAttribute("d")!.split("M").length - 1,
      ]);
      expect(looks).toEqual([
        [false, false, false, 1],
        [false, true, false, 1],
        [true, false, false, 3],
        [true, true, false, 1],
      ]);
      // One rim lies under all of them, or it would show between two of them.
      const rims = all(svg, "[data-layer=marks] > path.zebra-casing");
      expect(
        rims.map((rim) => rim.getAttribute("d")!.split("M").length - 1),
      ).toEqual([lines.length]);
      const sides = (look: string) =>
        ids(all(svg, `.zebra-segment${look}`), "data-side");
      const sorted = (list: number[]) => [...list].sort((a, b) => a - b);
      expect(sides("[data-broken]")).toEqual(sorted(ring));
      expect(sides("[data-wrong]")).toEqual([v(1, 0), v(3, 0)]);
      expect(sides("")).toEqual(sorted(lines));
    });

    it("puts a dashed ring round a wrong cross and a wrong line, and round no other", () => {
      const svg = drawMarks(
        { crosses: [v(0, 0), v(2, 1)], lines: [h(0, 2), h(1, 2), h(2, 2)] },
        { wrong: new Set([v(2, 1), h(1, 2)]) },
      );
      const rings = all(svg, ".zebra-ring");
      expect(rings.map((ring) => numbers(ring, "cx", "cy"))).toEqual([
        [200, 250],
        [250, 200],
      ]);
      for (const ring of rings) {
        // It begins on the right, in the middle of a gap, and has another every
        // quarter: there a line goes through.
        const [r, offset] = numbers(ring, "r", "stroke-dashoffset");
        const [dash, gap] = ring
          .getAttribute("stroke-dasharray")!
          .split(" ")
          .map(Number);
        expect(offset).toBeCloseTo(dash + gap / 2);
        expect(((2 * Math.PI * r) / 4 / (dash + gap)) % 1).toBeCloseTo(0);
      }
      // The ring lies over the line, and its rim under it, which it would cut.
      const marks = [...svg.querySelector("[data-layer=marks]")!.children];
      expect(marks.at(-1)).toBe(rings[1]);
      const [x, y] = numbers(rings[1], "cx", "cy");
      const rim = marks.findIndex((mark) =>
        mark.matches(`circle.zebra-casing[cx="${x}"][cy="${y}"]`),
      );
      const line = marks.findIndex((mark) => mark.matches(".zebra-line"));
      expect(rim).toBeGreaterThan(-1);
      expect(rim).toBeLessThan(line);
    });

    it("tints a cell with more than two lines, under everything drawn on it", () => {
      const crowded = (svg: Element) =>
        ids(all(svg, "[data-layer=crowded] .zebra-crowded"), "data-cell");
      const layers = (svg: Element) =>
        all(svg, "[data-layer]").map((l) => l.getAttribute("data-layer")!);
      const two = [v(1, 0), v(1, 1)];
      expect(layers(drawMarks({ lines: two }))).not.toContain("crowded");
      act(() => root?.unmount());
      const svg = drawMarks(
        { lines: [...two, h(1, 1)] },
        { highlight: { cells: [5] } },
      );
      expect(crowded(svg)).toEqual([5]);
      const order = layers(svg);
      const at = order.indexOf("crowded");
      expect(at).toBeGreaterThan(order.indexOf("lit-cells"));
      expect(at).toBeLessThan(order.indexOf("grid"));
      expect(at).toBeLessThan(order.indexOf("marks"));
    });

    it("keeps the box of the board and all tallies in it", () => {
      const wide: Puzzle = {
        ...puzzleOf(10),
        vertical: Array<number>(9).fill(10),
        horizontal: Array<number>(9).fill(10),
      };
      const boxOf = (svg: Element) => svg.getAttribute("viewBox");
      const empty = boxOf(draw({ puzzle: wide }));
      act(() => root?.unmount());
      const zigzag = Array.from({ length: 100 }, (_, i) =>
        Math.floor(i / 10) % 2 === 0
          ? i
          : 10 * Math.floor(i / 10) + 9 - (i % 10),
      );
      const svg = drawMarks(
        { lines: sidesAlong(10, zigzag) },
        {},
        { puzzle: wide },
      );
      expect(boxOf(svg)).toBe(empty);
      expect(counts(svg)[0]).toEqual(["10/10", "met"]);
      const [x] = empty!.split(" ").map(Number);
      for (const text of all(svg, "text[text-anchor=end]")) {
        const [tx, font] = numbers(text, "x", "font-size");
        const small = numbers(text.querySelector("tspan")!, "font-size")[0];
        // Three more characters at most, in the smaller font: "10/".
        expect(tx - 2 * font * 0.6 - (2 * 0.6 + 0.4) * small).toBeGreaterThan(
          x,
        );
      }
      // Above the board the tally has a line of its own, over its count.
      const [, y] = empty!.split(" ").map(Number);
      for (const text of all(svg, "text[text-anchor=middle]")) {
        const [tally, count] = [...text.children];
        const [tx, ty, small] = numbers(tally, "x", "y", "font-size");
        const [cx, cy] = numbers(count, "x", "y");
        const [at, font] = numbers(text, "x", "font-size");
        expect([tx, cx]).toEqual([at, at]);
        expect(ty).toBeLessThan(cy - 0.8 * font);
        expect(ty - 0.8 * small).toBeGreaterThan(y);
      }
    });

    it("draws the solved board with its tallies and without a cross", () => {
      const { puzzle, solution } = tutorial6;
      const lines = sidesAlong(6, tour(solution));
      const svg = drawMarks(
        { lines, crosses: [5] },
        { loop: solution },
        { puzzle },
      );
      expect(all(svg, ".zebra-cross")).toEqual([]);
      expect(new Set(counts(svg).map(([, state]) => state))).toEqual(
        new Set(["met"]),
      );
    });
  });

  it("lights up a wall or a black cell that refused a stroke", () => {
    const puzzle = puzzleOf(3, { black: [4], walls: [0] });
    const svg = draw({
      puzzle,
      refused: [
        { kind: "wall", side: 0 },
        { kind: "cell", cell: 4 },
      ],
    });
    const lit = all(svg, ".zebra-refused");
    expect(lit.map((node) => node.tagName.toLowerCase())).toEqual([
      "line",
      "rect",
    ]);
    expect(numbers(lit[0], "x1", "x2")).toEqual([100, 100]);
    expect(numbers(lit[1], "x", "y")).toEqual([100, 100]);
  });

  it("draws the cursor inside its cell, clear of the middle of the sides", () => {
    const cursor = {
      cell: 5,
      waiting: false as const,
      onKeyDown: () => {},
      onLeave: () => {},
      describedBy: "keys",
    };
    const puzzle = puzzleOf(3);
    let svg = draw({ puzzle, cursor });
    const drawn = () => svg.querySelector("[data-cursor='5']")!;
    const [rim, corners] = [...drawn().querySelectorAll("path")].map((path) =>
      path.getAttribute("d"),
    );
    expect(rim).toBe(corners);
    // Cell 5 is the last of the second row: x from 200, y from 100.
    const xs = [...corners!.matchAll(/[MH](\d+)/g)].map(([, x]) => Number(x));
    const ys = [...corners!.matchAll(/(?: |V)(\d+)/g)].map(([, y]) =>
      Number(y),
    );
    // Each stands 10 to 30 units off the border, 20 to 40 off the middle.
    for (const [values, from] of [
      [xs, 200],
      [ys, 100],
    ] as const) {
      expect(new Set(values).size).toBe(4);
      for (const value of values) {
        const off = Math.abs(value - from - 50);
        expect(off).toBeGreaterThanOrEqual(20);
        expect(off).toBeLessThan(40);
      }
    }
    expect(drawn().querySelectorAll(".zebra-arrow")).toHaveLength(0);
    act(() => root?.unmount());

    svg = draw({ puzzle, cursor: { ...cursor, waiting: "cross" } });
    const arrows = [...drawn().querySelectorAll(".zebra-arrow")].map((arrow) =>
      arrow.getAttribute("transform"),
    );
    expect(arrows).toEqual(
      [0, 90, 180, 270].map((angle) => `translate(250 150) rotate(${angle})`),
    );
    // The cursor says what the arrows are awaited for.
    const waitingFor = () => drawn().getAttribute("data-waiting");
    expect(waitingFor()).toBe("cross");
    act(() => root?.unmount());
    svg = draw({ puzzle, cursor: { ...cursor, waiting: "split" } });
    expect(waitingFor()).toBe("split");
    expect(drawn().querySelectorAll(".zebra-arrow")).toHaveLength(4);
  });

  it("takes the pointer and the focus only with handlers", () => {
    const { puzzle } = tutorial6;
    const still = draw({ puzzle, label: "Board" });
    expect(still.classList.contains("zebra-playable")).toBe(false);
    expect(still.hasAttribute("tabindex")).toBe(false);
    expect(still.querySelector(".zebra-touch")).toBeNull();
    expect([
      still.getAttribute("role"),
      still.getAttribute("aria-label"),
    ]).toEqual(["img", "Board"]);
    expect(still.querySelector("[data-cursor]")).toBeNull();
    act(() => root?.unmount());

    const nothing = () => {};
    const svg = draw({
      puzzle,
      handlers: {
        onPointerDown: nothing,
        onPointerMove: nothing,
        onPointerUp: nothing,
        onPointerCancel: nothing,
      },
    });
    expect(svg.classList.contains("zebra-playable")).toBe(true);
    expect(svg.getAttribute("tabindex")).toBe("0");
    // It lies over everything else.
    const touch = svg.lastElementChild!;
    expect(touch.getAttribute("class")).toBe("zebra-touch");
    // And over the margins, where a stroke may start.
    expect(numbers(touch, "x", "y", "width", "height")).toEqual(
      svg.getAttribute("viewBox")!.split(" ").map(Number),
    );
    const isPrevented = (type: string, fingers = 0) => {
      const event = new Event(type, { bubbles: true, cancelable: true });
      Object.assign(event, { targetTouches: Array(fingers).fill({}) });
      act(() => {
        svg.lastElementChild!.dispatchEvent(event);
      });
      return event.defaultPrevented;
    };
    // Neither the menu of a right-click nor the fling of a quick stroke, but
    // the zoom of two fingers.
    expect(isPrevented("contextmenu")).toBe(true);
    expect(isPrevented("touchmove", 1)).toBe(true);
    expect(isPrevented("touchmove", 2)).toBe(false);
  });
});

describe("what a hint lights up", () => {
  const puzzle = puzzleOf(4, { vertical: [2, null, 4] });
  const lit = (highlight: Highlight, props: Partial<BoardDrawingProps> = {}) =>
    draw({ puzzle, highlight, ...props });

  it("is nothing without a hint", () => {
    const svg = draw({ puzzle });
    for (const layer of ["lit-cells", "lit", "ghosts"]) {
      expect(svg.querySelector(`[data-layer=${layer}]`)).toBeNull();
    }
    expect(svg.querySelector(".zebra-lit-count")).toBeNull();
  });

  it("has cells of one tint, or of one for each colour", () => {
    const tints = (svg: Element) =>
      all(svg, "[data-layer=lit-cells] rect").map((rect) => [
        Number(rect.getAttribute("data-cell")),
        rect.getAttribute("class"),
      ]);
    expect(tints(lit({ cells: [0, 1] }))).toEqual([
      [0, "zebra-lit-cell"],
      [1, "zebra-lit-cell"],
    ]);
    expect(tints(lit({ cells: [0, 1], byColour: true }))).toEqual([
      [0, "zebra-lit-dark"],
      [1, "zebra-lit-light"],
    ]);
  });

  it("has whole grid lines, with their numbers", () => {
    const svg = lit({
      lines: [
        { vertical: true, index: 3 },
        { vertical: false, index: 2 },
      ],
    });
    const lines = all(svg, ".zebra-lit-line");
    expect(lines.map((line) => numbers(line, "x1", "y1", "x2", "y2"))).toEqual([
      [300, 0, 300, 400],
      [0, 200, 400, 200],
    ]);
    // The second line has no number.
    const boxes = all(svg, ".zebra-lit-count");
    expect(boxes.map((box) => box.parentElement!.textContent)).toEqual(["4"]);
  });

  it("has single sides with a glow along them, and a frame with gaps", () => {
    const grid = new Grid(4);
    const svg = lit({
      sides: [grid.vSide(0, 0), grid.hSide(1, 2)],
      framed: [0],
      gaps: [grid.vSide(0, 0)],
    });
    expect(
      all(svg, ".zebra-lit-side line:first-child").map((side) =>
        numbers(side, "x1", "y1", "x2", "y2"),
      ),
    ).toEqual([
      [100, 35, 100, 65],
      [235, 200, 265, 200],
    ]);
    expect(ids(all(svg, ".zebra-lit-side"), "data-side")).toEqual([
      grid.vSide(0, 0),
      grid.hSide(1, 2),
    ]);
    const frame = svg.querySelector(".zebra-lit-frame")!;
    expect(frame.getAttribute("d")).toBe("M0 0L100 0M100 100L0 100M0 100L0 0");
  });

  it("has a round glow at the middle of a side", () => {
    const grid = new Grid(4);
    const spots = [grid.vSide(0, 0), grid.hSide(1, 2)];
    const svg = lit({ spots });
    const glows = all(svg, "[data-layer=lit] .zebra-lit-spot");
    expect(ids(glows, "data-side")).toEqual(spots);
    const circles = glows.map((glow) => [...glow.children]);
    expect(circles.map(([rim]) => numbers(rim, "cx", "cy"))).toEqual([
      [100, 50],
      [250, 200],
    ]);
    for (const [name, sign] of [
      ["r", -1],
      ["fill-opacity", 1],
    ] as const) {
      // From a wide soft rim to a small core.
      const values = circles[0].map((circle) => numbers(circle, name)[0]);
      expect(values.length).toBeGreaterThan(1);
      expect(values).toEqual(values.toSorted((a, b) => sign * (a - b)));
    }
    expect(all(svg, ".zebra-lit-side")).toEqual([]);
  });

  it("has a halo round a line where it crosses a side that counts", () => {
    const grid = new Grid(4);
    const crossings = [grid.vSide(0, 0), grid.hSide(1, 2)];
    const svg = lit({ crossings });
    const halos = all(svg, "[data-layer=lit] .zebra-lit-crossing");
    expect(ids(halos, "data-side")).toEqual(crossings);
    // Across the border, as the line goes, and not along it.
    expect(halos.map((halo) => numbers(halo, "x1", "y1", "x2", "y2"))).toEqual([
      [92, 50, 108, 50],
      [250, 192, 250, 208],
    ]);
    expect(svg.querySelector("[data-layer=ghosts]")).toBeNull();
  });

  it("marks what is broken, but not the glows and halos beside it", () => {
    const highlight: Highlight = {
      cells: [0, 1],
      byColour: true,
      framed: [0, 1],
      lines: [{ vertical: true, index: 3 }],
      sides: [3],
      spots: [9],
      crossings: [4],
      chain: [4, 5, 6],
    };
    const red = (svg: Element) =>
      all(svg, "[data-broken]").map((part) => part.getAttribute("class"));
    const svg = lit({ ...highlight, broken: true });
    expect(red(svg)).toEqual([
      "zebra-lit-cell",
      "zebra-lit-cell",
      "zebra-lit-line",
      "zebra-lit-frame",
      "zebra-lit-chain",
      "zebra-lit-end",
      "zebra-lit-end",
      "zebra-lit-inside",
      "zebra-lit",
    ]);
    // The band is paler inside, between two rims.
    const [band, inside] = all(svg, ".zebra-lit-chain, .zebra-lit-inside");
    expect(inside.getAttribute("d")).toBe(band.getAttribute("d"));
    expect(numbers(inside, "stroke-width")[0]).toBeLessThan(
      numbers(band, "stroke-width")[0],
    );
    act(() => root?.unmount());
    const other = lit(highlight);
    expect(red(other)).toEqual([]);
    expect(other.querySelector(".zebra-lit-inside")).toBeNull();
  });

  it("has the round glow of a side over the band of a chain that goes through it", () => {
    const svg = lit({ chain: [0, 1, 5, 4, 0], spots: [0], broken: true });
    const [last] = all(svg, "[data-layer=lit] > *").slice(-1);
    expect(last.getAttribute("class")).toBe("zebra-lit-spot");
  });

  it("has a cross that is supposed with arms out of its glow, and numbered ones that keep clear of each other", () => {
    const trial = true;
    const svg = lit({
      spots: [0],
      ghosts: [
        { side: 0, mark: "cross", label: "?", trial },
        { side: 3, mark: "cross", label: "1", trial },
      ],
    });
    // From the middle of the side to the end of an arm.
    const armOf = (side: number) => {
      const ghost = svg.querySelector(`path[data-side="${side}"]`)!;
      const [x1, y1, x2, y2] = ghost
        .getAttribute("d")!
        .match(/-?[\d.]+/g)!
        .map(Number);
      return Math.hypot(x2 - x1, y2 - y1) / 2;
    };
    const glow = Math.max(
      ...all(svg, ".zebra-lit-spot circle").map((c) => numbers(c, "r")[0]),
    );
    const [disc, edge] = numbers(
      svg.querySelector(".zebra-ghost-label circle")!,
      "r",
      "stroke-width",
    );
    expect(armOf(0)).toBeGreaterThan(glow + 5);
    // The next side is half a diagonal away. Its disc stays free.
    expect(armOf(0)).toBeLessThan(Math.hypot(50, 50) - disc - edge / 2);
    expect(armOf(3)).toBeLessThan(armOf(0) * 0.85);
  });

  it("has the look of a mark on nothing but the ghosts", () => {
    // Everything that a hint can point at.
    const svg = lit({
      cells: [0, 1],
      framed: [0, 1],
      gaps: [0],
      lines: [{ vertical: true, index: 3 }],
      sides: [3],
      spots: [9],
      crossings: [4],
      chain: [4, 5, 6],
    });
    expect(svg.querySelector(".zebra-hollow, .zebra-ghosts")).toBeNull();
  });

  it("has a chain under the lines, with a disc behind both ends", () => {
    const board = { lines: sidesAlong(4, [4, 0, 1]), crosses: [] };
    const svg = lit({ chain: [4, 0, 1] }, { board });
    const chain = svg.querySelector(".zebra-lit-chain")!;
    expect(chain.getAttribute("d")).toBe("M50 150L50 50L150 50");
    const ends = all(svg, "[data-layer=lit] .zebra-lit-end");
    expect(ids(ends, "data-end")).toEqual([1, 4]);
    const closed = lit({ chain: [0, 1, 5, 4, 0] });
    expect(all(closed, ".zebra-lit-end")).toEqual([]);
    const layers = all(svg, "[data-layer]").map((layer) =>
      layer.getAttribute("data-layer"),
    );
    expect(layers.indexOf("lit")).toBeLessThan(layers.indexOf("marks"));
  });

  it("has ghosts that are no marks of the player", () => {
    const svg = lit({
      ghosts: [
        { side: 3, mark: "cross", label: "1" },
        { side: 0, mark: "line", label: "?" },
        { side: 5, mark: "cross" },
      ],
    });
    const ghosts = all(svg, "[data-layer=ghosts] path[data-side]");
    // The lines first, so that they lie under the crosses.
    expect(
      ghosts.map((ghost) => [
        Number(ghost.getAttribute("data-side")),
        ghost.getAttribute("data-mark"),
      ]),
    ).toEqual([
      [0, "line"],
      [3, "cross"],
      [5, "cross"],
    ]);
    // Each has a filling, and the labels are over all of them.
    const parts = [...svg.querySelector("[data-layer=ghosts]")!.children];
    const labels = parts.filter((part) => part.matches(".zebra-ghost-label"));
    expect(parts.slice(-2)).toEqual(labels);
    expect(parts.filter((part) => part.matches(".zebra-hollow"))).toHaveLength(
      3,
    );
    expect(
      labels.map((label) => [
        Number(label.getAttribute("data-side")),
        label.textContent,
        label.hasAttribute("data-assumed"),
      ]),
    ).toEqual([
      [3, "1", false],
      [0, "?", true],
    ]);
    expect(all(svg, ".zebra-segment, .zebra-cross")).toEqual([]);
    const layers = all(svg, "[data-layer]").map((layer) =>
      layer.getAttribute("data-layer"),
    );
    expect(layers.indexOf("marks")).toBeLessThan(layers.indexOf("ghosts"));
    expect(ghosts[0].getAttribute("d")).toBe("M50 50L150 50");
  });

  it("has trials that are thin and have no filling, with dashed lines", () => {
    const trial = true;
    const svg = lit({
      ghosts: [
        { side: 0, mark: "line", label: "?", trial },
        { side: 3, mark: "cross", label: "1", trial },
        { side: 5, mark: "line" },
        { side: 7, mark: "cross" },
      ],
    });
    const ghost = (side: number) =>
      svg.querySelector(`[data-layer=ghosts] path[data-side="${side}"]`)!;
    const width = (side: number) => numbers(ghost(side), "stroke-width")[0];
    const has = (name: string) =>
      [0, 3, 5, 7].map((side) => ghost(side).hasAttribute(name));
    expect(has("data-trial")).toEqual([true, true, false, false]);
    expect(has("stroke-dasharray")).toEqual([true, false, false, false]);
    expect(width(0)).toBeLessThan(width(5) / 2);
    expect(width(3)).toBeLessThan(width(7) / 1.5);
    expect(all(svg, ".zebra-hollow")).toHaveLength(2);

    // From the centres of both cells to the side, so that both halves have the
    // same dashes, with a whole one between the first and the label.
    expect(ghost(0).getAttribute("d")).toBe("M50 50L100 50M150 50L100 50");
    const dashes = ghost(0).getAttribute("stroke-dasharray")!;
    const [dash, gap] = dashes.split(" ").map(Number);
    const disc = svg.querySelector(".zebra-ghost-label circle")!;
    const [r, edge] = numbers(disc, "r", "stroke-width");
    expect(2 * dash + gap).toBeGreaterThanOrEqual(50 - r - edge / 2);
    expect(dash + gap).toBeLessThan((50 - r - edge / 2) * 0.65);
  });
});
