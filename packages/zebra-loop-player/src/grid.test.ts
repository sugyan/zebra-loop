import { describe, expect, it } from "vitest";
import { DIRS, Grid, MAX_N, type Dir } from "./grid";

const OPPOSITE: Record<Dir, Dir> = { N: "S", E: "W", S: "N", W: "E" };

const range = (n: number) => Array.from({ length: n }, (_, k) => k);

describe("Grid", () => {
  it("counts the cells, sides and points", () => {
    const g = new Grid(6);
    expect(g.nCells).toBe(36);
    expect(g.nSides).toBe(60);
    expect(g.nPoints).toBe(49);
  });

  it("takes the sizes 2 to 16 only", () => {
    expect(new Grid(2).nSides).toBe(4);
    expect(new Grid(MAX_N).nSides).toBe(480);
    for (const n of [0, 1, 17, 6.5, NaN]) {
      expect(() => new Grid(n)).toThrow(RangeError);
    }
  });

  // The other tests hold for any consistent numbering; these ids are the ones
  // of the wire format.
  it("numbers a 4×4 board as the wire format does", () => {
    const g = new Grid(4);
    expect(g.cell(2, 1)).toBe(9);
    expect(g.vSide(0, 0)).toBe(0);
    expect(g.vSide(1, 1)).toBe(4);
    expect(g.vSide(3, 2)).toBe(11);
    expect(g.hSide(0, 0)).toBe(12);
    expect(g.hSide(2, 0)).toBe(20);
    expect(g.hSide(2, 3)).toBe(23);
    expect(g.point(1, 2)).toBe(7);
    expect(g.lineSides({ vertical: true, index: 1 })).toEqual([0, 3, 6, 9]);
    expect(g.lineSides({ vertical: false, index: 2 })).toEqual([
      16, 17, 18, 19,
    ]);
  });

  it("gives back the row and column of every cell and point", () => {
    const g = new Grid(5);
    for (const r of range(5)) {
      for (const c of range(5)) expect(g.cellRC(g.cell(r, c))).toEqual([r, c]);
    }
    for (const r of range(6)) {
      for (const c of range(6))
        expect(g.pointRC(g.point(r, c))).toEqual([r, c]);
    }
  });

  it("calls a cell dark when its row and column add up to an even number", () => {
    const g = new Grid(5);
    expect(g.isDark(g.cell(0, 0))).toBe(true);
    expect(g.isDark(g.cell(0, 1))).toBe(false);
    expect(g.isDark(g.cell(1, 0))).toBe(false);
    expect(g.isDark(g.cell(3, 1))).toBe(true);
    // On a board of even size the last cell of a row and the first one of the
    // next have the same shade.
    const even = new Grid(4);
    expect(even.isDark(3)).toBe(false);
    expect(even.isDark(4)).toBe(false);
  });

  it("numbers every side once and gives back where it is", () => {
    for (let n = 2; n <= 8; n++) {
      const g = new Grid(n);
      const seen: number[] = [];
      for (const r of range(n)) {
        for (const c of range(n - 1)) {
          const s = g.vSide(r, c);
          expect(g.isVSide(s)).toBe(true);
          expect(g.sideRC(s)).toEqual([r, c]);
          expect(g.sideCells(s)).toEqual([g.cell(r, c), g.cell(r, c + 1)]);
          seen.push(s);
        }
      }
      for (const r of range(n - 1)) {
        for (const c of range(n)) {
          const s = g.hSide(r, c);
          expect(g.isVSide(s)).toBe(false);
          expect(g.sideRC(s)).toEqual([r, c]);
          expect(g.sideCells(s)).toEqual([g.cell(r, c), g.cell(r + 1, c)]);
          seen.push(s);
        }
      }
      expect(seen).toEqual(range(g.nSides));
    }
  });

  it("has a side between a cell and each of its neighbours", () => {
    const g = new Grid(5);
    let sides = 0;
    for (const cell of range(g.nCells)) {
      for (const d of DIRS) {
        const other = g.neighbor(cell, d);
        const side = g.cellSide(cell, d);
        expect(side === null).toBe(other === null);
        if (other === null || side === null) continue;
        sides++;
        expect([...g.sideCells(side)].sort((a, b) => a - b)).toEqual(
          [cell, other].sort((a, b) => a - b),
        );
        expect(g.sideBetween(cell, other)).toBe(side);
        expect(g.neighbor(other, OPPOSITE[d])).toBe(cell);
        expect(g.cellSide(other, OPPOSITE[d])).toBe(side);
        // Both ends of the side are corners of both cells.
        for (const x of [cell, other]) {
          expect(g.cellPoints(x)).toEqual(
            expect.arrayContaining(g.sidePoints(side)),
          );
        }
      }
    }
    expect(sides).toBe(2 * g.nSides);
    expect(g.sideBetween(0, 6)).toBeNull();
    // The end of a row and the start of the next are no neighbours.
    expect(g.sideBetween(4, 5)).toBeNull();
  });

  it("gives the ends of a side from the top and from the left", () => {
    const g = new Grid(3);
    expect(g.sidePoints(g.vSide(0, 0))).toEqual([g.point(0, 1), g.point(1, 1)]);
    expect(g.sidePoints(g.hSide(0, 0))).toEqual([g.point(1, 0), g.point(1, 1)]);
  });

  it("has four sides meeting at a point inside the board, none at a corner", () => {
    for (let n = 2; n <= 7; n++) {
      const g = new Grid(n);
      const meeting = range(g.nPoints).map(() => 0);
      for (const s of range(g.nSides)) {
        for (const p of g.sidePoints(s)) meeting[p]++;
      }
      for (const p of range(g.nPoints)) {
        const onFrame = g.pointRC(p).filter((x) => x === 0 || x === n).length;
        expect(meeting[p]).toBe([4, 1, 0][onFrame]);
      }
    }
  });

  it("lists the grid lines, which cover each side once", () => {
    const g = new Grid(6);
    const lines = g.lines();
    expect(lines).toEqual([
      ...range(5).map((k) => ({ vertical: true, index: k + 1 })),
      ...range(5).map((k) => ({ vertical: false, index: k + 1 })),
    ]);
    const all = lines.flatMap((line) => {
      const sides = g.lineSides(line);
      expect(sides).toHaveLength(6);
      for (const s of sides) expect(g.isVSide(s)).toBe(line.vertical);
      return sides;
    });
    expect(all.sort((a, b) => a - b)).toEqual(range(g.nSides));
  });

  it("puts a grid line between the rows or columns before and at its index", () => {
    const g = new Grid(6);
    for (const line of g.lines()) {
      for (const s of g.lineSides(line)) {
        const [a, b] = g.sideCells(s).map((x) => g.cellRC(x));
        const axis = line.vertical ? 1 : 0;
        expect([a[axis], b[axis]]).toEqual([line.index - 1, line.index]);
        expect(g.sideLine(s)).toEqual(line);
      }
    }
  });

  it("has no grid line on the frame", () => {
    const g = new Grid(6);
    for (const index of [0, 6, 1.5]) {
      expect(() => g.lineSides({ vertical: true, index })).toThrow(RangeError);
    }
  });
});
