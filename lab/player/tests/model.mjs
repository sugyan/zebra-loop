// Reference model of the lab conventions, written from lab/README.md and
// lab/player/README.md and kept independent of the page's own code, so the
// checks can compare the two.

export const DIRS = ["N", "E", "S", "W"];
const DELTA = { N: [-1, 0], E: [0, 1], S: [1, 0], W: [0, -1] };

/** Id arithmetic of an n-by-n board (cells, sides, points). */
export class Grid {
  constructor(n) {
    if (!Number.isInteger(n) || n < 2 || n > 16) throw new Error(`bad board size ${n}`);
    this.n = n;
    this.nCells = n * n;
    this.nVSides = n * (n - 1);
    this.nSides = 2 * n * (n - 1);
    this.nPoints = (n + 1) * (n + 1);
  }

  cell(r, c) {
    return r * this.n + c;
  }

  cellRC(cell) {
    return [Math.floor(cell / this.n), cell % this.n];
  }

  neighbor(cell, dir) {
    const [r, c] = this.cellRC(cell);
    const [dr, dc] = DELTA[dir];
    const [rr, cc] = [r + dr, c + dc];
    return rr >= 0 && cc >= 0 && rr < this.n && cc < this.n ? this.cell(rr, cc) : null;
  }

  /** The side of `cell` in direction `dir`, or null on the outer frame. */
  cellSide(cell, dir) {
    const [r, c] = this.cellRC(cell);
    switch (dir) {
      case "N":
        return r > 0 ? this.hSide(r - 1, c) : null;
      case "E":
        return c + 1 < this.n ? this.vSide(r, c) : null;
      case "S":
        return r + 1 < this.n ? this.hSide(r, c) : null;
      default:
        return c > 0 ? this.vSide(r, c - 1) : null;
    }
  }

  sideBetween(a, b) {
    for (const dir of DIRS) if (this.neighbor(a, dir) === b) return this.cellSide(a, dir);
    return null;
  }

  /** Vertical side between (r, c) and (r, c + 1). */
  vSide(r, c) {
    return r * (this.n - 1) + c;
  }

  /** Horizontal side between (r, c) and (r + 1, c). */
  hSide(r, c) {
    return this.nVSides + r * this.n + c;
  }

  isVSide(side) {
    return side < this.nVSides;
  }

  /** [isVertical, r, c] as passed to vSide or hSide. */
  sideRC(side) {
    if (this.isVSide(side)) return [true, Math.floor(side / (this.n - 1)), side % (this.n - 1)];
    const k = side - this.nVSides;
    return [false, Math.floor(k / this.n), k % this.n];
  }

  /** [first, second]: west and east, or north and south. */
  sideCells(side) {
    const [v, r, c] = this.sideRC(side);
    return v ? [this.cell(r, c), this.cell(r, c + 1)] : [this.cell(r, c), this.cell(r + 1, c)];
  }

  /** [top, bottom] for a vertical side, [left, right] for a horizontal one. */
  sidePoints(side) {
    const [v, r, c] = this.sideRC(side);
    return v
      ? [this.point(r, c + 1), this.point(r + 1, c + 1)]
      : [this.point(r + 1, c), this.point(r + 1, c + 1)];
  }

  /** The end point that is inside the loop when the side is crossed forward. */
  sideRightPoint(side) {
    const [a, b] = this.sidePoints(side);
    return this.isVSide(side) ? b : a;
  }

  sideLeftPoint(side) {
    const [a, b] = this.sidePoints(side);
    return this.isVSide(side) ? a : b;
  }

  lineSides(vertical, index) {
    if (index < 1 || index >= this.n) throw new Error(`grid line ${index} out of range`);
    const out = [];
    for (let k = 0; k < this.n; k++) {
      out.push(vertical ? this.vSide(k, index - 1) : this.hSide(index - 1, k));
    }
    return out;
  }

  point(pr, pc) {
    return pr * (this.n + 1) + pc;
  }

  pointRC(point) {
    return [Math.floor(point / (this.n + 1)), point % (this.n + 1)];
  }

  isBorderPoint(point) {
    const [pr, pc] = this.pointRC(point);
    return pr === 0 || pc === 0 || pr === this.n || pc === this.n;
  }

  /** The sides meeting at a point: north, east, south, west (null on the frame). */
  pointSides(point) {
    const [pr, pc] = this.pointRC(point);
    const n = this.n;
    const colInner = pc >= 1 && pc < n;
    const rowInner = pr >= 1 && pr < n;
    return [
      colInner && pr >= 1 ? this.vSide(pr - 1, pc - 1) : null,
      rowInner && pc < n ? this.hSide(pr - 1, pc) : null,
      colInner && pr < n ? this.vSide(pr, pc - 1) : null,
      rowInner && pc >= 1 ? this.hSide(pr - 1, pc - 1) : null,
    ];
  }
}

/** Parses box-drawing art (one glyph per cell, `#` for a blocked cell). */
export function fromAscii(art) {
  const rows = art
    .split("\n")
    .map((l) => l.trim())
    .filter((l) => l.length > 0)
    .map((l) => [...l]);
  const n = rows.length;
  if (rows.some((r) => r.length !== n)) throw new Error(`expected ${n} rows of ${n} glyphs`);
  const g = new Grid(n);
  const blocked = new Array(g.nCells).fill(false);
  const lines = new Array(g.nSides).fill(false);
  const glyphs = { "─": "EW", "│": "NS", "┌": "SE", "┐": "SW", "└": "NE", "┘": "NW" };
  rows.forEach((row, r) =>
    row.forEach((glyph, c) => {
      const cell = g.cell(r, c);
      if (glyph === "#") {
        blocked[cell] = true;
        return;
      }
      if (!(glyph in glyphs)) throw new Error(`unknown glyph ${glyph}`);
      for (const dir of glyphs[glyph]) {
        const side = g.cellSide(cell, dir);
        if (side === null) throw new Error(`cell (${r}, ${c}) leaves the board`);
        lines[side] = true;
      }
    }),
  );
  return { n, blocked, lines };
}

/** Box-drawing art of a board, as accepted by `fromAscii`. */
export function toAscii(n, blocked, lines) {
  const g = new Grid(n);
  const glyphs = { NS: "│", EW: "─", ES: "┌", SW: "┐", NE: "└", NW: "┘" };
  let out = "";
  for (let r = 0; r < n; r++) {
    for (let c = 0; c < n; c++) {
      const cell = g.cell(r, c);
      const used = DIRS.filter((d) => {
        const s = g.cellSide(cell, d);
        return s !== null && lines[s];
      }).join("");
      out += blocked[cell] ? "#" : (glyphs[used] ?? "?");
    }
    out += "\n";
  }
  return out;
}

/**
 * Checks the base rule: every open cell has exactly two crossed sides, no
 * crossed side touches a blocked cell, and the crossed sides form one loop.
 * Returns null when the loop is valid, otherwise a description of the fault.
 */
export function loopFault(n, blocked, lines) {
  const g = new Grid(n);
  if (blocked.length !== g.nCells || lines.length !== g.nSides) return "wrong vector lengths";
  const degree = new Array(g.nCells).fill(0);
  for (let side = 0; side < g.nSides; side++) {
    if (!lines[side]) continue;
    const [a, b] = g.sideCells(side);
    if (blocked[a] || blocked[b]) return `side ${side} is crossed next to a blocked cell`;
    degree[a]++;
    degree[b]++;
  }
  const start = blocked.indexOf(false);
  if (start < 0) return "no open cell";
  for (let cell = 0; cell < g.nCells; cell++) {
    if (!blocked[cell] && degree[cell] !== 2) return `cell ${cell} has ${degree[cell]} crossed sides`;
  }
  const nOpen = blocked.filter((b) => !b).length;
  let [prev, cur, steps] = [-1, start, 0];
  for (;;) {
    let next = null;
    for (const dir of DIRS) {
      const side = g.cellSide(cur, dir);
      const nb = g.neighbor(cur, dir);
      if (side !== null && lines[side] && nb !== prev) {
        next = nb;
        break;
      }
    }
    if (next === null) return `dead end at cell ${cur}`;
    steps++;
    prev = cur;
    cur = next;
    if (cur === start) break;
    if (steps > g.nCells) return "walk does not close";
  }
  return steps === nOpen ? null : `loop covers ${steps} of ${nOpen} open cells`;
}

/**
 * The chains of a drawing: its lines in groups that are joined through
 * cells. Returns, per side, the lowest side of its chain, or -1 where no
 * line is drawn.
 */
export function chainOf(n, lines) {
  const g = new Grid(n);
  const drawn = lines.flatMap((line, side) => (line ? [side] : []));
  const of = new Array(g.nSides).fill(-1);
  for (const first of drawn) {
    if (of[first] >= 0) continue;
    of[first] = first;
    const queue = [first];
    while (queue.length) {
      const cells = g.sideCells(queue.pop());
      for (const other of drawn) {
        if (of[other] >= 0 || !g.sideCells(other).some((cell) => cells.includes(cell))) continue;
        of[other] = first;
        queue.push(other);
      }
    }
  }
  return of;
}

/**
 * The drawn sides that break the base rule as they stand, sorted: those at a
 * cell where three or more meet, and those on a closed loop (a side whose two
 * cells are still joined by the other lines), unless the lines are the one
 * loop through every open cell.
 */
export function brokenSides(n, blocked, lines) {
  const g = new Grid(n);
  const drawn = lines.flatMap((line, side) => (line ? [side] : []));
  const degree = new Array(g.nCells).fill(0);
  for (const side of drawn) for (const cell of g.sideCells(side)) degree[cell]++;
  const joinedWithout = (side) => {
    const [from, to] = g.sideCells(side);
    const seen = new Set([from]);
    const queue = [from];
    while (queue.length) {
      const cell = queue.pop();
      for (const other of drawn) {
        if (other === side) continue;
        const [a, b] = g.sideCells(other);
        const next = a === cell ? b : b === cell ? a : -1;
        if (next >= 0 && !seen.has(next)) {
          seen.add(next);
          queue.push(next);
        }
      }
    }
    return seen.has(to);
  };
  const whole = loopFault(n, blocked, lines) === null;
  return drawn.filter((side) => g.sideCells(side).some((cell) => degree[cell] >= 3) || (!whole && joinedWithout(side)));
}

/** Per point: true if the point is inside the loop. */
export function insidePoints(n, lines) {
  const g = new Grid(n);
  const inside = new Array(g.nPoints).fill(false);
  for (let pc = 1; pc < n; pc++) {
    let flag = false;
    for (let pr = 1; pr < n; pr++) {
      if (lines[g.vSide(pr - 1, pc - 1)]) flag = !flag;
      inside[g.point(pr, pc)] = flag;
    }
  }
  return inside;
}

/** Per side: null if not crossed, otherwise whether the clockwise loop crosses it forward. */
export function forwardSides(n, lines) {
  const g = new Grid(n);
  const inside = insidePoints(n, lines);
  return lines.map((line, s) => (line ? inside[g.sideRightPoint(s)] : null));
}

/** The cells in clockwise travel order, starting at the first open cell. */
export function cycle(n, blocked, lines) {
  const g = new Grid(n);
  const forward = forwardSides(n, lines);
  const start = blocked.indexOf(false);
  const out = [start];
  let cur = start;
  for (;;) {
    let next = null;
    for (const dir of DIRS) {
      const side = g.cellSide(cur, dir);
      if (side === null || forward[side] === null) continue;
      if ((g.sideCells(side)[0] === cur) === forward[side]) next = g.neighbor(cur, dir);
    }
    if (next === null) throw new Error(`no way out of cell ${cur}`);
    if (next === start) return out;
    out.push(next);
    cur = next;
    if (out.length > g.nCells) throw new Error("walk does not close");
  }
}

/**
 * The sides that hold a segment before anything is drawn, sorted: the side
 * every arrow crosses, unless it is off the board, has a wall or touches a
 * blocked cell.
 */
export function givenSides(n, blocked, clues) {
  const g = new Grid(n);
  const walls = new Set(clues.filter((clue) => clue.kind === "wall").map((clue) => clue.side));
  const sides = new Set();
  for (const clue of clues) {
    if (clue.kind !== "arrow") continue;
    const side = g.cellSide(clue.cell, clue.dir);
    if (side === null || walls.has(side) || g.sideCells(side).some((cell) => blocked[cell])) continue;
    sides.add(side);
  }
  return [...sides].sort((a, b) => a - b);
}

/** [outline, inner] sides of a group of cells. */
export function lakeSides(g, cells) {
  const member = new Array(g.nCells).fill(false);
  for (const c of cells) member[c] = true;
  const outline = [];
  const inner = [];
  for (let side = 0; side < g.nSides; side++) {
    const [a, b] = g.sideCells(side);
    if (member[a] && member[b]) inner.push(side);
    else if (member[a] || member[b]) outline.push(side);
  }
  return [outline, inner];
}

/** The "exactly n of these sides are crossed" constraints a clue amounts to. */
export function exactForms(g, clue) {
  switch (clue.kind) {
    case "wall":
      return [{ sides: [clue.side], n: 0 }];
    case "post":
      return [{ sides: g.pointSides(clue.point).filter((s) => s !== null), n: clue.n }];
    case "one-way":
      return [];
    case "arrow": {
      const side = g.cellSide(clue.cell, clue.dir);
      return [{ sides: side === null ? [] : [side], n: 1 }];
    }
    case "count":
      return [{ sides: [...clue.sides], n: clue.n }];
    case "line-count":
      return [{ sides: g.lineSides(clue.vertical, clue.index), n: clue.n }];
    case "lake": {
      const [outline, inner] = lakeSides(g, clue.cells);
      return [
        { sides: outline, n: 2 },
        { sides: inner, n: Math.max(0, clue.cells.length - 1) },
      ];
    }
    default:
      throw new Error(`unknown clue kind ${clue.kind}`);
  }
}

/** For one-way and arrow clues: { side, forward, mustCross }; otherwise null. */
export function directedForm(g, clue) {
  if (clue.kind === "one-way") return { side: clue.side, forward: clue.forward, mustCross: false };
  if (clue.kind === "arrow") {
    const side = g.cellSide(clue.cell, clue.dir);
    if (side === null) return null;
    return { side, forward: g.sideCells(side)[0] === clue.cell, mustCross: true };
  }
  return null;
}

/** Whether a loop (given by its crossed sides) satisfies one clue. */
export function satisfies(n, lines, clue) {
  const g = new Grid(n);
  for (const e of exactForms(g, clue)) {
    if (e.sides.filter((s) => lines[s]).length !== e.n) return false;
  }
  const d = directedForm(g, clue);
  if (d === null) return true;
  const fwd = forwardSides(n, lines)[d.side];
  return fwd === null ? !d.mustCross : fwd === d.forward;
}
