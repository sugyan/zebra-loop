import { describe, expect, it } from "vitest";
import * as fixtures from "../fixtures";
import { puzzleOf } from "../test-boards";
import type { Puzzle } from "../types";
import {
  PuzzleTextError,
  decodePuzzle,
  encodePuzzle,
  type PuzzleTextErrorKind,
} from "./encoding";
// What the Rust side of the codec writes and reads.
import vectors from "../../../../crates/zebra-loop-core/tests/data/compact.json";

describe("the test vectors of the Rust crate", () => {
  it("are there, from the smallest board to the largest", () => {
    const sizes = vectors.map(({ puzzle }) => puzzle.n);
    expect(Math.min(...sizes)).toBe(2);
    expect(Math.max(...sizes)).toBe(16);
  });

  it.each(vectors)("$compact is written and read", ({ compact, puzzle }) => {
    expect(encodePuzzle(puzzle)).toBe(compact);
    expect(decodePuzzle(compact)).toEqual(puzzle);
  });
});

describe("a round trip", () => {
  it.each(Object.entries(fixtures))("keeps %s", (_, { puzzle }) => {
    expect(decodePuzzle(encodePuzzle(puzzle))).toEqual(puzzle);
  });

  it("does not depend on the order in which the ids are listed", () => {
    const puzzle = puzzleOf(4, { black: [9, 3], walls: [20, 4] });
    const { black, walls } = decodePuzzle(encodePuzzle(puzzle));
    expect([black, walls]).toEqual([
      [3, 9],
      [4, 20],
    ]);
  });

  it.each([2, 16])("keeps every id and every count of size %i", (n) => {
    const roundTrip = (puzzle: Puzzle) => decodePuzzle(encodePuzzle(puzzle));
    for (let cell = 0; cell < n * n; cell++) {
      const puzzle = puzzleOf(n, { black: [cell] });
      expect(roundTrip(puzzle)).toEqual(puzzle);
    }
    for (let side = 0; side < 2 * n * (n - 1); side++) {
      const puzzle = puzzleOf(n, { walls: [side] });
      expect(roundTrip(puzzle)).toEqual(puzzle);
    }
    for (let count = 0; count <= n; count += 2) {
      const vertical = Array<number | null>(n - 1).fill(null);
      vertical[n - 2] = count;
      const horizontal = [count, ...Array<null>(n - 2).fill(null)];
      const puzzle = puzzleOf(n, { vertical, horizontal });
      expect(roundTrip(puzzle)).toEqual(puzzle);
    }
  });
});

describe("decodePuzzle refuses", () => {
  /** The kind and the message of the error that a text gives. */
  function errorOf(text: string): [PuzzleTextErrorKind, string] {
    try {
      decodePuzzle(text);
    } catch (error) {
      if (error instanceof PuzzleTextError) return [error.kind, error.message];
      throw error;
    }
    throw new Error(`${text} was read`);
  }

  it.each(["", "z2.4.EAA.CAAI.EAYBAA", "Z1.4.EAA.CAAI.EAYBAA", " z1.4", "z1x"])(
    "another version: %j",
    (text) => {
      expect(errorOf(text)).toEqual([
        "version",
        'expected a text that starts with "z1."',
      ]);
    },
  );

  it.each([
    ["z1", 1],
    ["z1.4.EAA.CAAI", 4],
    ["z1.4.EAA.CAAI.EAYBAA.", 6],
  ])("another number of parts: %j", (text, found) => {
    expect(errorOf(text)).toEqual([
      "parts",
      `expected 5 parts separated by ".", found ${found}`,
    ]);
  });

  it.each(["", "0", "1", "17", "04", "+4", "4.0", "4e0", "0x4", " 4", "-4"])(
    "a size that is none: %j",
    (n) => {
      // The dot of "4.0" makes it one part more.
      const kind = n === "4.0" ? "parts" : "size";
      expect(errorOf(`z1.${n}.EAA.CAAI.EAYBAA`)[0]).toBe(kind);
    },
  );

  it.each([
    ["z1.4.E+A.CAAI.EAYBAA", 'black cells: "+" is not a base64url character'],
    ["z1.4.EAA.CAA=.EAYBAA", 'walls: "=" is not a base64url character'],
    ["z1.4.EAA.CAAI.EAYBA😀", 'counts: "😀" is not a base64url character'],
  ])("a character outside base64url: %j", (text, message) => {
    expect(errorOf(text)).toEqual(["base64", message]);
  });

  it.each([
    ["z1.4.EA.CAAI.EAYBAA", "black cells: expected 3 characters, found 2"],
    ["z1.4.EAA.CAAIA.EAYBAA", "walls: expected 4 characters, found 5"],
    ["z1.4.EAA.CAAI.", "counts: expected 6 characters, found 0"],
    // The fields are those of a smaller board.
    ["z1.5.EAA.CAAI.EAYBAA", "black cells: expected 6 characters, found 3"],
  ])("a field of another length: %j", (text, message) => {
    expect(errorOf(text)).toEqual(["length", message]);
  });

  it.each([
    // 16 bits in three characters leave two unused, 24 bits in four none.
    [
      "z1.4.EAB.CAAI.EAYBAA",
      "black cells: the unused bits at the end are not 0",
    ],
    // 12 bits make two bytes, which leaves four and two more.
    ["z1.3.AAA.AAQ.AAAA", "walls: the unused bits at the end are not 0"],
    ["z1.4.EAA.CAAI.EAYBAB", "counts: the unused bits at the end are not 0"],
  ])("unused bits that are set: %j", (text, message) => {
    expect(errorOf(text)).toEqual(["unused-bits", message]);
  });

  it("a code that stands for no count of the size", () => {
    // Per grid line five bits: 3 is the count 4 and the highest of size 4.
    expect(decodePuzzle("z1.4.AAA.AAAA.GAAAAA").vertical[0]).toBe(4);
    expect(errorOf("z1.4.AAA.AAAA.IAAAAA")).toEqual([
      "count-code",
      "counts: the code 4 of vertical line 1 is no count",
    ]);
    // The highest of size 3 is 2, the count 2.
    expect(decodePuzzle("z1.3.AAA.AAA.AAAg").horizontal[1]).toBe(2);
    expect(errorOf("z1.3.AAA.AAA.AAAw")).toEqual([
      "count-code",
      "counts: the code 3 of horizontal line 2 is no count",
    ]);
  });
});
