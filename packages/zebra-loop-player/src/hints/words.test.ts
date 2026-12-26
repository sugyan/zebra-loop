import { describe, expect, it } from "vitest";
import { LADDER, type Hint, type Reason, type Step } from "../engine/hint";
import { defaultMessages } from "../messages/en";
import type { HintTexts } from "../messages/types";
import { WIRE, puzzleOf, wireSteps } from "../test-boards";
import { fixedIn, keysIn, keysMissing, markedMessages } from "../test-messages";
import type { Board, Puzzle } from "../types";
import { hintWords, pointerText, sentenceText } from "./words";

/**
 * What is said in the texts of the player, after a look at the same in those of
 * a host, in which `fixedIn` must find nothing that is from no message.
 */
function inBoth<T extends string | object>(say: (texts: HintTexts) => T): T {
  const marked = say(markedMessages.hints);
  for (const text of typeof marked === "string"
    ? [marked]
    : Object.values(marked)) {
    expect(fixedIn(text ?? ""), text).toEqual([]);
  }
  return say(defaultMessages.hints);
}
const wordsOf = (hint: Hint, puzzle: Puzzle, board: Board) =>
  inBoth((texts) => hintWords(hint, puzzle, board, texts));
const pointerOf = (reason: Reason, puzzle: Puzzle) =>
  inBoth((texts) => pointerText(reason, puzzle, texts));
const sentenceOf = (step: Step, puzzle: Puzzle, board: Board) =>
  inBoth((texts) => sentenceText(step, puzzle, board, texts));

/** The numbers in a text, those that are words included. */
function numbersIn(text: string): number[] {
  const words: Record<string, number> = {
    no: 0,
    none: 0,
    never: 0,
    one: 1,
    once: 1,
    twice: 2,
    two: 2,
    both: 2,
    three: 3,
  };
  return (
    withoutNames(text)
      .toLowerCase()
      .match(/\d+|[a-z]+/g) ?? []
  ).flatMap((word) => (/\d/.test(word) ? [Number(word)] : (words[word] ?? [])));
}

/**
 * A sentence without the names of techniques that it quotes: "No early loop" is
 * no number of the step.
 */
function withoutNames(text: string): string {
  return Object.values(defaultMessages.hints.names).reduce(
    (rest, name) => rest.replaceAll(`“${name}”`, ""),
    text,
  );
}

/** Every number that a sentence about a step may have, besides its places. */
function factsOf(reason: Reason, marks: number, nOpen: number): number[] {
  switch (reason.kind) {
    case "full-cell":
    case "two-open-sides":
      return [1, 2, marks];
    case "no-early-loop":
      return [2, reason.chain.length, nOpen - reason.chain.length];
    case "line-count": {
      const { count, drawn, open } = reason;
      return [count, drawn, open, count - drawn];
    }
    case "row-count": {
      const { cells, before, after, joins, drawn, open } = reason;
      const [a, b] = [before, after].map((x) => (x === "frame" ? 0 : x));
      return [2, 0, cells, 2 * cells, a, b, a + b, 2 * joins].concat([
        joins,
        drawn,
        open,
        joins - drawn,
      ]);
    }
    case "ways-through": {
      const cells = reason.chain.length + 1;
      return [1, 2, 3, cells, nOpen - cells];
    }
    case "two-ways-in":
      return [1, 2, reason.part.length, nOpen - reason.part.length];
    case "line-colours": {
      const { count, dark, light, need, drawn, open } = reason;
      const surplus = Math.abs(dark - light);
      return [1, 2, count, dark, light, surplus, 2 * surplus, need].concat([
        count - need,
        drawn,
        open,
        need - drawn,
      ]);
    }
    case "area-colours": {
      const { area, dark, light, at_dark, at_light } = reason;
      const cells = area.cells ? [area.cells.length] : [];
      // With what is still open, a number of lines can go up to the sum.
      return [1, dark, light, 2 * Math.abs(dark - light), ...cells].concat(
        [at_dark, at_light].flatMap(({ need, drawn, open }) => [
          need,
          drawn,
          open,
          drawn + 1,
          drawn + open,
        ]),
      );
    }
    case "what-if": {
      const { rounds, conflict } = reason;
      const inConflict = Object.values(conflict).filter(
        (value) => typeof value === "number",
      );
      const loop =
        conflict.kind === "early-loop"
          ? [conflict.cells.length, nOpen - conflict.cells.length]
          : [];
      // A round says how many marks each technique gives: no more than it has.
      const inRounds = rounds.flatMap((round) => round.map((_, i) => i + 1));
      // Of the lines across a grid line, some are on the board already.
      const before =
        conflict.kind === "count-exceeded"
          ? Array.from({ length: conflict.drawn }, (_, i) => i + 1)
          : [];
      return [2, ...inRounds, ...inConflict, ...loop, ...before];
    }
  }
}

/** The numbers of a count of lines and places that a sentence has to say. */
function countsOf(reason: Reason): number[] {
  if (reason.kind === "area-colours") {
    const { at_dark, at_light } = reason;
    return [at_dark, at_light].flatMap(({ need, drawn, open }) => [
      need,
      drawn,
      open,
    ]);
  }
  if (reason.kind !== "what-if") return [];
  const { conflict } = reason;
  switch (conflict.kind) {
    case "too-many-lines":
      return [conflict.lines];
    case "too-few-sides":
      return [conflict.left];
    case "count-exceeded":
      return [conflict.drawn];
    case "count-out-of-reach":
      return [conflict.drawn, conflict.open];
    case "early-loop":
      return [conflict.cells.length];
  }
}

/** The numbers of the rows, columns and counts in the names of the places. */
function placesOf(puzzle: Puzzle): number[] {
  return [
    ...Array.from({ length: puzzle.n }, (_, i) => i + 1),
    ...[...puzzle.vertical, ...puzzle.horizontal].filter((c) => c !== null),
  ];
}

describe("every hint of the golden file", () => {
  const said = WIRE.map(({ hint, puzzle, board }) => ({
    hint,
    puzzle,
    words: hintWords(hint, puzzle, board, defaultMessages.hints),
  }));

  it("has a name and a sentence, and a step a pointer, with nothing left out", () => {
    for (const { hint, words } of said) {
      const { name, pointer, sentence } = words;
      expect(pointer === null, name).toBe(hint.kind !== "step");
      for (const text of [name, sentence, pointer ?? "pointer"]) {
        expect(text.trim(), name).toBe(text);
        expect(text, name).not.toBe("");
        expect(text, name).not.toMatch(
          /undefined|null|NaN|Infinity|object|[{}$]|-\d| {2}| [.,:]/,
        );
      }
      expect(sentence, name).toMatch(/\.$/);
    }
  });

  it("has no number that is not one of its reason", () => {
    for (const { hint, puzzle, words } of said) {
      if (hint.kind !== "step") continue;
      const nOpen = puzzle.n ** 2 - puzzle.black.length;
      const facts = factsOf(hint.reason, hint.marks.length, nOpen);
      const allowed = new Set([...facts, ...placesOf(puzzle)]);
      const wrong = numbersIn(words.sentence).filter((x) => !allowed.has(x));
      expect(wrong, words.sentence).toEqual([]);
    }
  });

  it("says every number of a count, a 0 too", () => {
    for (const { hint, words } of said) {
      if (hint.kind !== "step") continue;
      expect(numbersIn(words.sentence), words.sentence).toEqual(
        expect.arrayContaining(countsOf(hint.reason)),
      );
    }
  });

  it("points to a place without a word of what follows there", () => {
    for (const { hint, puzzle, words } of said) {
      if (hint.kind !== "step") continue;
      const { reason } = hint;
      if (reason.kind === "what-if") {
        // It says which mark to suppose, and nothing of the marks that follow
        // or of the rule that is broken in the end.
        const other = reason.assumed === "line" ? "cross" : "line";
        const turned = { ...reason, assumed: other } as const;
        expect(pointerOf(turned, puzzle)).not.toBe(words.pointer);
        const later = {
          ...reason,
          conflict: { kind: "early-loop", cells: [] },
        };
        expect(pointerOf(later as Reason, puzzle)).toBe(words.pointer);
        expect(words.pointer).not.toMatch(/numbered|[①-⑨]/);
        for (const name of Object.values(defaultMessages.hints.names)) {
          expect(words.pointer).not.toContain(`“${name}”`);
        }
      } else {
        expect(words.pointer).not.toMatch(/×|\bis\b|\bare\b/);
        if ("case" in reason) {
          const other = reason.case === "reached" ? "needs-all" : "reached";
          const turned = { ...reason, case: other } as const;
          expect(pointerOf(turned, puzzle)).toBe(words.pointer);
        }
      }
    }
  });
});

describe("the texts of a host", () => {
  it("are all that a hint says, and each of them is said", () => {
    const texts = markedMessages.hints;
    // In the golden file every grid line of a hint has its number. One without
    // goes by its place alone.
    const puzzle = puzzleOf(4);
    const lines = [true, false].map((vertical) =>
      pointerText(
        {
          kind: "line-colours",
          line: { vertical, index: 1 },
          count: 2,
          half: "before",
          dark: 2,
          light: 2,
          colour: "dark",
          need: 1,
          drawn: 1,
          open: 1,
          case: "reached",
        },
        puzzle,
        texts,
      ),
    );
    const all = WIRE.flatMap(({ hint, puzzle, board }) =>
      Object.values(hintWords(hint, puzzle, board, texts)).filter(
        (text) => text !== null,
      ),
    ).concat(lines);
    for (const text of all) expect(fixedIn(text), text).toEqual([]);
    expect(keysMissing("hints", all.flatMap(keysIn))).toEqual([]);
  });
});

describe("a what-if of the golden file", () => {
  const whatIfs = WIRE.flatMap(({ hint, puzzle, board }) =>
    hint.kind === "step" && hint.reason.kind === "what-if"
      ? [
          {
            reason: hint.reason,
            puzzle,
            lines: hintWords(
              hint,
              puzzle,
              board,
              defaultMessages.hints,
            ).sentence.split("\n"),
          },
        ]
      : [],
  );
  /** The marks that a line of the text counts. */
  const marksIn = (line: string) =>
    [...line.matchAll(/(\d+) (?:lines|× marks)|a line|an ×/g)].reduce(
      (sum, [, count]) => sum + Number(count ?? 1),
      0,
    );

  it("has a line for the assumption, for each round, for the conflict and for the result", () => {
    expect(whatIfs.length).toBeGreaterThan(4);
    for (const { reason, lines } of whatIfs) {
      const rounds = reason.rounds.length;
      expect(lines.length, lines.join("|")).toBe(rounds + 3);
      lines.slice(1, 1 + rounds).forEach((line, i) => {
        expect(line.startsWith(`${"①②③④"[i]} `), line).toBe(true);
      });
    }
  });

  it("says of every round as many marks as it has", () => {
    for (const { reason, lines } of whatIfs) {
      reason.rounds.forEach((round, i) => {
        const line = withoutNames(lines[1 + i]);
        expect(marksIn(line), lines[1 + i]).toBe(round.length);
      });
    }
  });

  it("names every technique of a round, and the grid line of an exact count", () => {
    const { names, lineWithCountAt } = defaultMessages.hints;
    let counted = 0;
    for (const { reason, puzzle, lines } of whatIfs) {
      reason.rounds.forEach((round, i) => {
        const line = lines[1 + i];
        for (const { side, technique } of round) {
          expect(line, line).toContain(names[technique]);
          if (technique !== "line-count") continue;
          counted++;
          // The grid line that the side lies on, by one of its two names.
          const { n } = puzzle;
          const vertical = side < n * (n - 1);
          const index = vertical
            ? (side % (n - 1)) + 1
            : Math.floor((side - n * (n - 1)) / n) + 1;
          const count = (vertical ? puzzle.vertical : puzzle.horizontal)[
            index - 1
          ]!;
          expect(line).toContain(lineWithCountAt(vertical, count, index));
        }
      });
    }
    expect(counted).toBeGreaterThan(0);
  });
});

describe("the rounds of a what-if", () => {
  // Two lines of the board cross the grid line between columns 2 and 3.
  const puzzle = puzzleOf(6, {
    vertical: [null, 2, null, null, null],
    horizontal: [null, null, null, 4, null],
  });
  const grid = {
    v: (r: number, c: number) => r * 5 + c,
    h: (r: number, c: number) => 30 + r * 6 + c,
  };
  const board = { lines: [grid.v(0, 1), grid.v(5, 1)], crosses: [] };
  const say = (rounds: Extract<Reason, { kind: "what-if" }>["rounds"]) =>
    sentenceOf(
      {
        technique: "what-if",
        marks: [[grid.v(3, 1), "cross"]],
        reason: {
          kind: "what-if",
          side: grid.v(3, 1),
          assumed: "line",
          rounds,
          conflict: {
            kind: "count-exceeded",
            line: { vertical: true, index: 2 },
            count: 2,
            drawn: 3,
          },
        },
      },
      puzzle,
      board,
    ).split("\n");

  it("are told as the marks are met on the board, from the top and from the left", () => {
    const said = say([
      [
        { side: grid.h(4, 0), mark: "cross", technique: "full-cell" },
        { side: grid.v(1, 3), mark: "line", technique: "two-open-sides" },
        { side: grid.h(0, 5), mark: "cross", technique: "no-early-loop" },
      ],
    ]);
    expect(said[1]).toBe(
      "① an × in column 6 between rows 1 and 2 by “No early loop”; a line in row 2 between columns 4 and 5 by “Two open sides”; an × in column 1 between rows 5 and 6 by “Full cell”.",
    );
  });

  it("name the place of a single mark only where there is more to tell apart", () => {
    const alone = say([
      [{ side: grid.h(4, 0), mark: "cross", technique: "full-cell" }],
    ]);
    expect(alone[1]).toBe("① an × by “Full cell”.");
    // Two marks of one technique are not placed, and neither is an exact
    // count, which has its grid line.
    const said = say([
      [
        { side: grid.h(4, 0), mark: "cross", technique: "full-cell" },
        { side: grid.h(4, 1), mark: "cross", technique: "full-cell" },
        { side: grid.v(2, 1), mark: "cross", technique: "line-count" },
      ],
    ]);
    expect(said[1]).toBe(
      "① an × by “Exact count” on the grid line with the 2 between columns 2 and 3; 2 × marks by “Full cell”.",
    );
  });

  it("name every grid line of an exact count with the marks on it", () => {
    const said = say([
      [
        { side: grid.v(2, 1), mark: "cross", technique: "line-count" },
        { side: grid.h(3, 0), mark: "line", technique: "line-count" },
        { side: grid.h(3, 4), mark: "line", technique: "line-count" },
      ],
    ]);
    expect(said[1]).toBe(
      "① an × by “Exact count” on the grid line with the 2 between columns 2 and 3; 2 lines by “Exact count” on the grid line with the 4 between rows 4 and 5.",
    );
  });

  it("go from the left within a row", () => {
    const said = say([
      [
        { side: grid.v(2, 4), mark: "line", technique: "two-open-sides" },
        { side: grid.v(2, 0), mark: "cross", technique: "full-cell" },
      ],
    ]);
    expect(said[1]).toBe(
      "① an × in row 3 between columns 1 and 2 by “Full cell”; a line in row 3 between columns 5 and 6 by “Two open sides”.",
    );
  });

  it("put a technique where the first of its marks is met, whatever its number", () => {
    // The sides in the rows have the lower numbers.
    const said = say([
      [
        { side: grid.v(2, 3), mark: "line", technique: "two-open-sides" },
        { side: grid.v(4, 0), mark: "cross", technique: "full-cell" },
        { side: grid.h(0, 5), mark: "cross", technique: "full-cell" },
      ],
    ]);
    expect(said[1]).toBe(
      "① 2 × marks by “Full cell”; a line in row 3 between columns 4 and 5 by “Two open sides”.",
    );
  });

  it("end with the lines that are drawn already, where a count is exceeded", () => {
    const said = say([]);
    expect(said[1]).toBe(
      "At once a rule is broken, where the picture is red: the grid line with the 2 between columns 2 and 3 would be crossed 3 times, 2 of them drawn already (they glow in the picture), which is too often.",
    );
  });
});

describe("the names of the techniques", () => {
  it("are there for every one, and differ", () => {
    const { names } = defaultMessages.hints;
    expect(Object.keys(names)).toEqual(
      LADDER.map(({ technique }) => technique),
    );
    expect(new Set(Object.values(names)).size).toBe(LADDER.length);
  });
});

/** The words for the hint of a technique at a place in the golden file. */
function wordsFor(
  technique: Parameters<typeof wireSteps>[0],
  at: number,
): string[] {
  const { hint, puzzle, board } = wireSteps(technique)[at];
  const { pointer, sentence } = wordsOf(hint, puzzle, board);
  return [pointer!, sentence];
}

describe("the words of a hint", () => {
  it("say full-cell", () => {
    expect(wordsFor("full-cell", 0)).toEqual([
      "Look at the lit cell in row 1, column 2.",
      "The cell in row 1, column 2 has its two lines already, and the loop passes through it only once. So its open side gets an ×.",
    ]);
  });

  it("say two-open-sides", () => {
    expect(wordsFor("two-open-sides", 0)).toEqual([
      "Look at the lit cell in row 1, column 1.",
      "From the cell in row 1, column 1 the loop can only go two ways, because of the edge of the board. It has to take both, so both are lines.",
    ]);
  });

  it("say no-early-loop", () => {
    expect(wordsFor("no-early-loop", 0)).toEqual([
      "Look at the lit chain of lines and at its two ends, in row 2, column 1 and in row 2, column 2.",
      "The lit chain of lines joins 4 cells, and its two ends are neighbours. A line between them, in row 2 between columns 1 and 2, would close a loop that misses the other 20 cells. So this side gets an ×.",
    ]);
  });

  it("say line-count", () => {
    expect(wordsFor("line-count", 0)).toEqual([
      "Look at the grid line with the 2 between rows 4 and 5.",
      "The grid line with the 2 between rows 4 and 5 is crossed twice already, as often as its number says. So the 2 places still open on it get an ×.",
    ]);
    expect(wordsFor("line-count", 1)).toEqual([
      "Look at the grid line with the 4 between columns 4 and 5.",
      "The grid line with the 4 between columns 4 and 5 is crossed twice so far and needs 2 more crossings. Exactly 2 places on it are still open, so the loop crosses at both of them.",
    ]);
  });

  it("say row-count", () => {
    expect(wordsFor("row-count", 0)).toEqual([
      "Look at row 3 and the grid lines above and below it.",
      "Two lines meet in each of the 4 cells of row 3 (black cells do not count), which makes 8 line ends. The loop has to cross the grid line above twice and the one below twice, which takes 4 of these ends. The other 4 belong to lines inside the row. Each of those has two ends, so there are 2 lines. Exactly 2 places are still open there, so both are lines.",
    ]);
    expect(wordsFor("row-count", 1)).toEqual([
      "Look at column 3 and the grid lines to the left and right of it.",
      "Two lines meet in each of the 6 cells of column 3, which makes 12 line ends. The loop has to cross the grid line on the left 4 times and the one on the right 4 times, which takes 8 of these ends. The other 4 belong to lines inside the column. Each of those has two ends, so there are 2 lines. Both are drawn already, so the 2 places still open there get an ×.",
    ]);
    expect(wordsFor("row-count", 2)).toEqual([
      "Look at row 1 and the grid line below it.",
      "Two lines meet in each of the 4 cells of row 1, which makes 8 line ends. The loop never crosses the edge of the board above and has to cross the grid line below twice, which takes 2 of these ends. The other 6 belong to lines inside the row. Each of those has two ends, so there are 3 lines. Exactly 3 places are still open there, so all are lines.",
    ]);
  });

  it("say ways-through", () => {
    expect(wordsFor("ways-through", 0)).toEqual([
      "Look at the lit cell in row 2, column 2, and at where its open sides lead.",
      "The cell in row 2, column 2 has three open sides. Two of them lead to the two ends of the lit chain of lines. Taking both would close a loop of 4 cells that misses the other 32. So the loop has to take the third side, which is a line.",
    ]);
  });

  it("say two-ways-in", () => {
    expect(wordsFor("two-ways-in", 0)).toEqual([
      "Look at the 6 lit cells. How can the loop get in and out?",
      "Only two sides join the 6 lit cells to the other 18. The loop has to go in through one and come out through the other, so both are lines.",
    ]);
  });

  it("say line-colours", () => {
    expect(wordsFor("line-colours", 0)).toEqual([
      "Look at the grid line with the 2 between columns 3 and 4, and count the dark and the light cells to the right of it.",
      "The side to the right of the grid line with the 2 between columns 3 and 4 has 4 dark cells and 5 light ones (black cells do not count). Every cell has two lines, and a line between two of these cells joins a dark cell and a light one. So 1 more light cell means 2 more crossings at light cells than at dark ones: both are at light cells of this side and none at dark ones. So the place still open at a dark cell gets an ×.",
    ]);
    expect(wordsFor("line-colours", 1)).toEqual([
      "Look at the grid line with the 4 between rows 2 and 3, and count the dark and the light cells above it.",
      "The side above the grid line with the 4 between rows 2 and 3 has 2 dark cells and 3 light ones (black cells do not count). Every cell has two lines, and a line between two of these cells joins a dark cell and a light one. So 1 more light cell means 2 more crossings at light cells than at dark ones: 1 of the 4 is at a dark cell of this side and 3 are at light ones. At light cells 2 are drawn (they glow in the picture) and 1 is missing, and exactly 1 place is still open, so it is a line.",
    ]);
  });

  it("say area-colours", () => {
    expect(wordsFor("area-colours", 0)).toEqual([
      "Look at the framed area (rows 1 to 2, columns 2 to 3), and count its dark and its light cells.",
      "The framed area (rows 1 to 2, columns 2 to 3) has 2 dark cells and 2 light ones. Lines inside it join a dark cell and a light one, so as many lines leave it at dark cells as at light ones. The lines that cross its frame glow in the picture. At dark cells 1 line crosses the frame and 1 side is open, so 1 or 2 lines; at light cells 2 lines cross it and 1 side is open, so 2 or 3 lines. These numbers have to be equal, so each is 2. So the open side at a dark cell is a line, and the open side at a light cell gets an ×.",
    ]);
    expect(wordsFor("area-colours", 1)).toEqual([
      "Look at the framed area (8 cells), and count its dark and its light cells.",
      "The framed area (8 cells) has 4 dark cells and 4 light ones. Lines inside it join a dark cell and a light one, so as many lines leave it at dark cells as at light ones, and at least 1 of each, since the loop has to get in and out. At dark cells no line crosses the frame yet and 2 sides are open, so at most 2 lines; at light cells no line crosses it yet and 1 side is open, so at most 1 line. These numbers have to be equal, so each is 1. So the open side at a light cell is a line.",
    ]);
  });

  it("say what-if", () => {
    expect(wordsFor("what-if", 0)).toEqual([
      "Look at the side marked “?”, in row 3 between columns 5 and 6. Suppose it had an ×, and fill in what follows: a rule is soon broken.",
      "Suppose there were an × on the side marked “?”, in row 3 between columns 5 and 6. Then the numbered marks would follow:\n① 2 lines by “Two open sides”.\nIn the end a rule is broken, where the picture is red: the loop through 6 cells would be closed and miss the other 40.\nSo the side marked “?” is a line.",
    ]);
    expect(wordsFor("what-if", 1)).toEqual([
      "Look at the side marked “?”, in row 3 between columns 3 and 4. Suppose it had an ×, and fill in what follows: a rule is soon broken.",
      "Suppose there were an × on the side marked “?”, in row 3 between columns 3 and 4. Then the numbered marks would follow:\n① a line in column 4 between rows 3 and 4 by “Two open sides”; a line by “Exact count” on the grid line with the 4 between columns 3 and 4.\n② an × in column 5 between rows 3 and 4 by “No early loop”; an × in row 4 between columns 4 and 5 by “Full cell”.\nIn the end a rule is broken, where the picture is red: the loop would have only one way into the framed cell in row 4, column 5, and could not leave it again.\nSo the side marked “?” is a line.",
    ]);
    expect(wordsFor("what-if", 2)).toEqual([
      "Look at the side marked “?”, in row 3 between columns 5 and 6. Suppose there were a line across it, and fill in what follows: a rule is soon broken.",
      "Suppose there were a line across the side marked “?”, in row 3 between columns 5 and 6. Then the numbered marks would follow:\n① 2 × marks by “Full cell”.\n② 2 lines by “Two open sides”.\nIn the end a rule is broken, where the picture is red: the grid line with the 4 between columns 5 and 6 would be crossed 5 times, 2 of them drawn already (they glow in the picture), which is too often.\nSo the side marked “?” gets an ×.",
    ]);
    expect(wordsFor("what-if", 3)).toEqual([
      "Look at the side marked “?”, in row 3 between columns 2 and 3. Suppose there were a line across it, and fill in what follows: a rule is soon broken.",
      "Suppose there were a line across the side marked “?”, in row 3 between columns 2 and 3. Then the numbered marks would follow:\n① 2 × marks by “Full cell”.\n② a line by “Exact count” on the grid line with the 2 between rows 3 and 4; a line in row 4 between columns 1 and 2 by “Two open sides”.\nIn the end a rule is broken, where the picture is red: the framed cell in row 4, column 1 would have 3 lines.\nSo the side marked “?” gets an ×.",
    ]);
  });

  it("say deep-what-if", () => {
    expect(wordsFor("deep-what-if", 0)).toEqual([
      "Look at the side marked “?”, in column 5 between rows 3 and 4. Suppose there were a line across it, and fill in what follows, step by step: in the end a rule is broken.",
      "Suppose there were a line across the side marked “?”, in column 5 between rows 3 and 4. Then the numbered marks would follow:\n① an × by “No early loop”.\n② 2 lines by “Two open sides”.\n③ an × in column 3 between rows 1 and 2 by “No early loop”; an × in column 4 between rows 1 and 2 by “Full cell”.\nIn the end a rule is broken, where the picture is red: the grid line with the 4 between rows 1 and 2 would have only 2 lines across it and 1 open place, which is not enough.\nSo the side marked “?” gets an ×.",
    ]);
    expect(wordsFor("deep-what-if", 1)).toEqual([
      "Look at the side marked “?”, in column 1 between rows 3 and 4. Suppose it had an ×, and fill in what follows, step by step: in the end a rule is broken.",
      "Suppose there were an × on the side marked “?”, in column 1 between rows 3 and 4. Then the numbered marks would follow:\n① 2 lines by “Two open sides”.\n② an × by “Full cell”.\n③ a line by “Two open sides”.\n④ an × in row 4 between columns 2 and 3 by “Full cell”; an × by “Exact count” on the grid line with the 2 between rows 4 and 5.\nIn the end a rule is broken, where the picture is red: the loop would have only one way into the framed cell in row 4, column 3, and could not leave it again.\nSo the side marked “?” is a line.",
    ]);
  });
});

describe("the words of a hint that is no step", () => {
  const say = (kind: string) => {
    const { hint, puzzle, board } = WIRE.find((w) => w.hint.kind === kind)!;
    return wordsOf(hint, puzzle, board);
  };

  it("reveal a mark", () => {
    expect(say("reveal")).toEqual({
      name: "No technique helps here",
      pointer: null,
      sentence:
        "None of the techniques leads on from here. This is one mark of the solution: a line in row 2 between columns 2 and 3.",
    });
  });

  it("count mistakes", () => {
    expect(say("mistakes")).toEqual({
      name: "Mistakes",
      pointer: null,
      sentence:
        "1 line and 1 × on the board are wrong. Dashed rings mark them. Remove them before you go on.",
    });
  });

  it("tell wrong lines from wrong crosses, and leave out the marks that are right", () => {
    const board = { lines: [0, 3, 7], crosses: [2, 9] };
    const hint = { kind: "mistakes", sides: [0, 7, 9] } as const;
    expect(wordsOf(hint, puzzleOf(4), board).sentence).toBe(
      "2 lines and 1 × on the board are wrong. Dashed rings mark them. Remove them before you go on.",
    );
  });

  it("count one mistake, or several of both kinds", () => {
    const mistakes = (lines: number, crosses: number) => {
      const wrong = Array.from({ length: lines + crosses }, (_, side) => side);
      const board = {
        lines: wrong.slice(0, lines),
        crosses: wrong.slice(lines),
      };
      const hint = { kind: "mistakes", sides: wrong } as const;
      return wordsOf(hint, puzzleOf(4), board).sentence;
    };
    expect(mistakes(1, 0)).toBe(
      "1 line on the board is wrong. A dashed ring marks it. Remove it before you go on.",
    );
    expect(mistakes(0, 1)).toBe(
      "1 × on the board is wrong. A dashed ring marks it. Remove it before you go on.",
    );
    expect(mistakes(2, 0)).toBe(
      "2 lines on the board are wrong. Dashed rings mark them. Remove them before you go on.",
    );
    expect(mistakes(0, 2)).toBe(
      "2 × marks on the board are wrong. Dashed rings mark them. Remove them before you go on.",
    );
    expect(mistakes(2, 3)).toBe(
      "2 lines and 3 × marks on the board are wrong. Dashed rings mark them. Remove them before you go on.",
    );
  });
});

describe("what the golden file does not show", () => {
  const puzzle = puzzleOf(6, {
    black: [8],
    walls: [31],
    vertical: [0, 4, null, 2, 4],
    horizontal: [null, 4, 2, null, 6],
  });
  const say = (
    reason: Reason,
    marks = 1,
    on: { puzzle?: Puzzle; lines?: number[] } = {},
  ) =>
    sentenceOf(
      {
        technique: "full-cell",
        marks: Array.from({ length: marks }, (_, i) => [i, "line"] as const),
        reason,
      },
      on.puzzle ?? puzzle,
      { lines: on.lines ?? [], crosses: [2] },
    );
  const vertical = (index: number) => ({ vertical: true, index });
  const horizontal = (index: number) => ({ vertical: false, index });
  it("says two open sides of a full cell", () => {
    expect(say({ kind: "full-cell", cell: 14 }, 2)).toBe(
      "The cell in row 3, column 3 has its two lines already, and the loop passes through it only once. So its 2 open sides get an ×.",
    );
  });

  it("says a cell with one of its two lines", () => {
    expect(say({ kind: "two-open-sides", cell: 1 })).toBe(
      "From the cell in row 1, column 2 the loop can only go two ways, because of the edge of the board and a wall. It has to take both, and one is a line already, so the other is a line too.",
    );
  });

  it("says a cell between two black cells or crosses", () => {
    expect(say({ kind: "two-open-sides", cell: 9 }, 2)).toBe(
      "From the cell in row 2, column 4 the loop can only go two ways, because of a black cell. It has to take both, so both are lines.",
    );
  });

  it("says a grid line without a line yet", () => {
    expect(
      say({
        kind: "line-count",
        line: horizontal(5),
        count: 6,
        drawn: 0,
        open: 6,
        case: "needs-all",
      }),
    ).toBe(
      "The grid line with the 6 between rows 5 and 6 has to be crossed 6 times. Exactly 6 places on it are still open, so the loop crosses at every one of them.",
    );
  });

  it("says a grid line that needs one place", () => {
    expect(
      say({
        kind: "line-count",
        line: horizontal(5),
        count: 6,
        drawn: 5,
        open: 1,
        case: "needs-all",
      }),
    ).toBe(
      "The grid line with the 6 between rows 5 and 6 is crossed 5 times so far and needs 1 more crossing. Exactly 1 place on it is still open, so the loop crosses there.",
    );
  });

  it("says a grid line with a 0", () => {
    expect(
      say({
        kind: "line-count",
        line: vertical(1),
        count: 0,
        drawn: 0,
        open: 3,
        case: "reached",
      }),
    ).toBe(
      "The grid line with the 0 between columns 1 and 2 is never crossed. So the 3 places still open on it get an ×.",
    );
  });

  it("says a row that has a part of its lines", () => {
    expect(
      say({
        kind: "row-count",
        column: false,
        index: 1,
        cells: 5,
        before: 2,
        after: 4,
        joins: 2,
        drawn: 1,
        open: 1,
        case: "needs-all",
      }),
    ).toBe(
      "Two lines meet in each of the 5 cells of row 2 (black cells do not count), which makes 10 line ends. The loop has to cross the grid line above twice and the one below 4 times, which takes 6 of these ends. The other 4 belong to lines inside the row. Each of those has two ends, so there are 2 lines. So far 1 is drawn, and 1 is missing. Exactly 1 place is still open there, so it is a line.",
    );
  });

  it("says a row without a line inside", () => {
    expect(
      say({
        kind: "row-count",
        column: false,
        index: 1,
        cells: 5,
        before: 6,
        after: 4,
        joins: 0,
        drawn: 0,
        open: 2,
        case: "reached",
      }),
    ).toBe(
      "Two lines meet in each of the 5 cells of row 2 (black cells do not count), which makes 10 line ends. The loop has to cross the grid line above 6 times and the one below 4 times, which takes 10 of these ends. None is left for a line inside the row, so the 2 places still open there get an ×.",
    );
  });

  it("says a column at the frame on the right", () => {
    expect(
      say({
        kind: "row-count",
        column: true,
        index: 5,
        cells: 5,
        before: 2,
        after: "frame",
        joins: 4,
        drawn: 1,
        open: 3,
        case: "needs-all",
      }),
    ).toBe(
      "Two lines meet in each of the 5 cells of column 6 (black cells do not count), which makes 10 line ends. The loop has to cross the grid line on the left twice and never crosses the edge of the board on the right, which takes 2 of these ends. The other 8 belong to lines inside the column. Each of those has two ends, so there are 4 lines. So far 1 is drawn, and 3 are missing. Exactly 3 places are still open there, so all are lines.",
    );
  });

  it("says a row below a grid line with a 0", () => {
    expect(
      say({
        kind: "row-count",
        column: false,
        index: 1,
        cells: 5,
        before: 0,
        after: 4,
        joins: 3,
        drawn: 3,
        open: 1,
        case: "reached",
      }),
    ).toBe(
      "Two lines meet in each of the 5 cells of row 2 (black cells do not count), which makes 10 line ends. The loop never crosses the grid line above and has to cross the grid line below 4 times, which takes 4 of these ends. The other 6 belong to lines inside the row. Each of those has two ends, so there are 3 lines. All are drawn already, so the place still open there gets an ×.",
    );
  });

  it("says a row whose only line is drawn", () => {
    expect(
      say({
        kind: "row-count",
        column: false,
        index: 1,
        cells: 5,
        before: 4,
        after: 4,
        joins: 1,
        drawn: 1,
        open: 2,
        case: "reached",
      }),
    ).toBe(
      "Two lines meet in each of the 5 cells of row 2 (black cells do not count), which makes 10 line ends. The loop has to cross the grid line above 4 times and the one below 4 times, which takes 8 of these ends. The other 2 belong to lines inside the row. Each of those has two ends, so there is 1 line. It is drawn already, so the 2 places still open there get an ×.",
    );
  });

  it("says nothing of black cells in a row that has none", () => {
    expect(
      say({
        kind: "row-count",
        column: false,
        index: 2,
        cells: 6,
        before: 4,
        after: 2,
        joins: 3,
        drawn: 0,
        open: 3,
        case: "needs-all",
      }),
    ).toBe(
      "Two lines meet in each of the 6 cells of row 3, which makes 12 line ends. The loop has to cross the grid line above 4 times and the one below twice, which takes 6 of these ends. The other 6 belong to lines inside the row. Each of those has two ends, so there are 3 lines. Exactly 3 places are still open there, so all are lines.",
    );
  });

  it("says a part with a line into it", () => {
    expect(say({ kind: "two-ways-in", sides: [1, 2], part: [0, 1] })).toBe(
      "Only two sides join the 2 lit cells to the other 33. The loop has to go in through one and come out through the other, and one is a line already, so the other is a line too.",
    );
  });

  it("says as many dark cells as light ones, and a missing line", () => {
    expect(
      say({
        kind: "line-colours",
        line: vertical(4),
        count: 2,
        half: "after",
        dark: 6,
        light: 6,
        colour: "light",
        need: 1,
        drawn: 0,
        open: 1,
        case: "needs-all",
      }),
    ).toBe(
      "The side to the right of the grid line with the 2 between columns 4 and 5 has 6 dark cells and 6 light ones. Every cell has two lines, and a line between two of these cells joins a dark cell and a light one. So with as many dark cells as light ones, the crossings are shared evenly: 1 of the 2 is at a dark cell of this side and 1 is at a light one. At light cells exactly 1 place is still open, so it is a line.",
    );
  });

  it("says as many dark cells as light ones, and no line missing", () => {
    expect(
      say({
        kind: "line-colours",
        line: vertical(4),
        count: 2,
        half: "after",
        dark: 6,
        light: 6,
        colour: "light",
        need: 1,
        drawn: 1,
        open: 3,
        case: "reached",
      }),
    ).toBe(
      "The side to the right of the grid line with the 2 between columns 4 and 5 has 6 dark cells and 6 light ones. Every cell has two lines, and a line between two of these cells joins a dark cell and a light one. So with as many dark cells as light ones, the crossings are shared evenly: 1 of the 2 is at a dark cell of this side and 1 is at a light one. The one at a light cell is drawn already (it glows in the picture), so the 3 places still open at light cells get an ×.",
    );
  });

  it("says a grid line with all its crossings at one colour", () => {
    // Left of the 4 the loop runs in two pieces, round one black cell each.
    const twoBlack = puzzleOf(8, {
      black: [17, 49],
      vertical: [null, 4, null, null, null, null, null],
    });
    expect(
      say(
        {
          kind: "line-colours",
          line: vertical(2),
          count: 4,
          half: "before",
          dark: 8,
          light: 6,
          colour: "light",
          need: 0,
          drawn: 0,
          open: 2,
          case: "reached",
        },
        2,
        { puzzle: twoBlack },
      ),
    ).toBe(
      "The side to the left of the grid line with the 4 between columns 2 and 3 has 8 dark cells and 6 light ones (black cells do not count). Every cell has two lines, and a line between two of these cells joins a dark cell and a light one. So 2 more dark cells mean 4 more crossings at dark cells than at light ones: all 4 are at dark cells of this side and none at light ones. So the 2 places still open at light cells get an ×.",
    );
  });

  it("says an area with two more dark cells", () => {
    expect(
      say({
        kind: "area-colours",
        area: { rectangle: { top: 0, left: 0, bottom: 2, right: 2 } },
        dark: 5,
        light: 3,
        at_dark: { need: 4, drawn: 1, open: 3, case: "needs-all" },
        at_light: { need: 0, drawn: 0, open: 2, case: "reached" },
      }),
    ).toBe(
      "The framed area (rows 1 to 3, columns 1 to 3) has 5 dark cells and 3 light ones (black cells do not count). Lines inside it join a dark cell and a light one, so 4 more lines leave it at dark cells than at light ones. The line that crosses its frame glows in the picture. At dark cells 1 line crosses the frame and 3 sides are open, so 1 to 4 lines; at light cells no line crosses it yet and 2 sides are open, so at most 2 lines. With 4 more at dark cells, that leaves only one way: 4 lines at dark cells and none at light ones. So the 3 open sides at dark cells are lines, and the 2 open sides at light cells get an ×.",
    );
  });

  it("says an area with two more light cells, and no line at the dark ones", () => {
    expect(
      say({
        kind: "area-colours",
        area: { rectangle: { top: 0, left: 0, bottom: 2, right: 2 } },
        dark: 3,
        light: 5,
        at_dark: { need: 0, drawn: 0, open: 2, case: "reached" },
        at_light: { need: 4, drawn: 1, open: 3, case: "needs-all" },
      }),
    ).toBe(
      "The framed area (rows 1 to 3, columns 1 to 3) has 3 dark cells and 5 light ones (black cells do not count). Lines inside it join a dark cell and a light one, so 4 more lines leave it at light cells than at dark ones. The line that crosses its frame glows in the picture. At dark cells no line crosses the frame yet and 2 sides are open, so at most 2 lines; at light cells 1 line crosses it and 3 sides are open, so 1 to 4 lines. With 4 more at light cells, that leaves only one way: no line at dark cells and 4 at light ones. So the 2 open sides at dark cells get an ×, and the 3 open sides at light cells are lines.",
    );
  });

  it("says a row as an area", () => {
    expect(
      say({
        kind: "area-colours",
        area: { rectangle: { top: 1, left: 0, bottom: 1, right: 5 } },
        dark: 2,
        light: 3,
        at_dark: { need: 1, drawn: 1, open: 0, case: null },
        at_light: { need: 3, drawn: 1, open: 2, case: "needs-all" },
      }),
    ).toBe(
      "The framed area (row 2, columns 1 to 6) has 2 dark cells and 3 light ones (black cells do not count). Lines inside it join a dark cell and a light one, so 2 more lines leave it at light cells than at dark ones. The lines that cross its frame glow in the picture. At dark cells 1 line crosses the frame and no side is open; at light cells 1 line crosses it and 2 sides are open, so 1 to 3 lines. With 2 more at light cells, that leaves only one way: 1 line at dark cells and 3 at light ones. So the 2 open sides at light cells are lines.",
    );
  });

  it("says an area with one more dark cell and no line yet, which light cells need not have", () => {
    expect(
      say({
        kind: "area-colours",
        area: { rectangle: { top: 3, left: 3, bottom: 5, right: 5 } },
        dark: 5,
        light: 4,
        at_dark: { need: 2, drawn: 0, open: 2, case: "needs-all" },
        at_light: { need: 0, drawn: 0, open: 1, case: "reached" },
      }),
    ).toBe(
      "The framed area (rows 4 to 6, columns 4 to 6) has 5 dark cells and 4 light ones. Lines inside it join a dark cell and a light one, so 2 more lines leave it at dark cells than at light ones. At dark cells no line crosses the frame yet and 2 sides are open, so at most 2 lines; at light cells no line crosses it yet and 1 side is open, so at most 1 line. With 2 more at dark cells, that leaves only one way: 2 lines at dark cells and none at light ones. So the 2 open sides at dark cells are lines, and the open side at a light cell gets an ×.",
    );
  });

  it("says nothing of black cells for an area that has none", () => {
    // A block beside the black cell, and a part in steps on its other side.
    expect(
      say({
        kind: "area-colours",
        area: { rectangle: { top: 0, left: 0, bottom: 1, right: 1 } },
        dark: 2,
        light: 2,
        at_dark: { need: 1, drawn: 0, open: 1, case: "needs-all" },
        at_light: { need: 1, drawn: 0, open: 2, case: null },
      }),
    ).toBe(
      "The framed area (rows 1 to 2, columns 1 to 2) has 2 dark cells and 2 light ones. Lines inside it join a dark cell and a light one, so as many lines leave it at dark cells as at light ones, and at least 1 of each, since the loop has to get in and out. At dark cells no line crosses the frame yet and 1 side is open, so at most 1 line; at light cells no line crosses it yet and 2 sides are open, so at most 2 lines. These numbers have to be equal, so each is 1. So the open side at a dark cell is a line.",
    );
    expect(
      say({
        kind: "area-colours",
        area: { cells: [4, 5, 9, 10] },
        dark: 2,
        light: 2,
        at_dark: { need: 2, drawn: 1, open: 1, case: "needs-all" },
        at_light: { need: 2, drawn: 2, open: 0, case: null },
      }),
    ).toBe(
      "The framed area (4 cells) has 2 dark cells and 2 light ones. Lines inside it join a dark cell and a light one, so as many lines leave it at dark cells as at light ones. The lines that cross its frame glow in the picture. At dark cells 1 line crosses the frame and 1 side is open, so 1 or 2 lines; at light cells 2 lines cross it and no side is open. These numbers have to be equal, so each is 2. So the open side at a dark cell is a line.",
    );
  });

  it("says one cell of a colour as one", () => {
    const area = say({
      kind: "area-colours",
      area: { cells: [4, 5, 11] },
      dark: 2,
      light: 1,
      at_dark: { need: 2, drawn: 1, open: 1, case: "needs-all" },
      at_light: { need: 0, drawn: 0, open: 1, case: "reached" },
    });
    expect(area).toContain(
      "The framed area (3 cells) has 2 dark cells and 1 light one. ",
    );
    const half = say({
      kind: "line-colours",
      line: horizontal(1),
      count: 2,
      half: "before",
      dark: 1,
      light: 2,
      colour: "dark",
      need: 0,
      drawn: 0,
      open: 1,
      case: "reached",
    });
    expect(half).toContain(
      " has 1 dark cell and 2 light ones. Every cell has two lines, and a line between two of these cells joins a dark cell and a light one. So 1 more light cell means 2 more crossings at light cells than at dark ones: both are at light cells of this side and none at dark ones. ",
    );
  });

  it.each([
    [
      0,
      2,
      "At dark cells no line crosses the frame and no side is open; at light cells no line crosses it yet and 2 sides are open, so at most 2 lines.",
    ],
    [
      1,
      0,
      "At dark cells no line crosses the frame yet and 1 side is open, so at most 1 line; at light cells no line crosses it and no side is open.",
    ],
  ])(
    "says an area with no line yet, and %i and %i sides",
    (dark, light, sentence) => {
      const at = (open: number) => ({ need: open, drawn: 0, open, case: null });
      const reason = {
        kind: "area-colours",
        area: { rectangle: { top: 0, left: 0, bottom: 1, right: 1 } },
        dark: 2,
        light: 2,
        at_dark: at(dark),
        at_light: at(light),
      } as const;
      const said = say(reason);
      expect(said).toContain(sentence);
      expect(numbersIn(said)).toEqual(expect.arrayContaining(countsOf(reason)));
    },
  );

  it.each([
    [1, 2, "have only 1 line across it and 2 open places,"],
    [2, 0, "have only 2 lines across it and no open place left,"],
    [0, 1, "have no line across it and only 1 open place,"],
    [0, 0, "have no line across it and no open place left,"],
  ])(
    "says a grid line with %i lines and %i places, which are too few",
    (drawn, open, has) => {
      const reason = {
        kind: "what-if",
        side: 3,
        assumed: "cross",
        rounds: [],
        conflict: {
          kind: "count-out-of-reach",
          line: horizontal(5),
          count: 6,
          drawn,
          open,
        },
      } as const;
      const said = say(reason);
      expect(said).toBe(
        `Suppose there were an × on the side marked “?”, in row 1 between columns 4 and 5.\nAt once a rule is broken, where the picture is red: the grid line with the 6 between rows 5 and 6 would ${has} which is not enough.\nSo the side marked “?” is a line.`,
      );
      expect(numbersIn(said)).toEqual(expect.arrayContaining(countsOf(reason)));
    },
  );

  it.each([
    [
      "no line",
      [],
      [13, 18],
      "2 lines by",
      "crossed 3 times, which is too often",
    ],
    [
      "one line",
      [28],
      [13],
      "a line by",
      "crossed 3 times, 1 of them drawn already (it glows in the picture), which is too often",
    ],
  ])(
    "says a count that is exceeded with %s on the board",
    (_, lines, follow, gain, crossed) => {
      const reason: Reason = {
        kind: "what-if",
        side: 3,
        assumed: "line",
        rounds: [
          follow.map((side) => ({
            side,
            mark: "line",
            technique: "two-open-sides",
          })),
        ],
        conflict: {
          kind: "count-exceeded",
          line: vertical(4),
          count: 2,
          drawn: 3,
        },
      };
      expect(say(reason, 1, { lines })).toBe(
        `Suppose there were a line across the side marked “?”, in row 1 between columns 4 and 5. Then the numbered marks would follow:\n① ${gain} “Two open sides”.\nIn the end a rule is broken, where the picture is red: the grid line with the 2 between columns 4 and 5 would be ${crossed}.\nSo the side marked “?” gets an ×.`,
      );
    },
  );

  it("says an assumption that breaks a rule at once", () => {
    expect(
      say({
        kind: "what-if",
        side: 3,
        assumed: "line",
        rounds: [],
        conflict: { kind: "too-few-sides", cell: 5, left: 0 },
      }),
    ).toBe(
      "Suppose there were a line across the side marked “?”, in row 1 between columns 4 and 5.\nAt once a rule is broken, where the picture is red: the loop would have no way into the framed cell in row 1, column 6.\nSo the side marked “?” gets an ×.",
    );
  });
});
