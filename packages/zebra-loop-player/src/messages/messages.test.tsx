// @vitest-environment happy-dom
import { act, type ReactNode } from "react";
import { createRoot, type Root } from "react-dom/client";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { HINT_SETTLE_MS, HintPanel } from "../components/HintPanel";
import type { Hint } from "../engine/hint";
import { WIRE_HINTS } from "../engine/wire.generated";
import { tutorial6, type Fixture } from "../fixtures";
import { hintWords } from "../hints/words";
// From the entry of the package, as a host that has texts of its own.
import {
  HowToPlayModal,
  Player,
  PuzzleApp,
  defaultMessages,
  type Board,
  type GenerateResult,
  type Messages,
  type PlayerProps,
  type PuzzleAppProps,
  type Solution,
  type ZebraLoopEngine,
} from "../index";
import {
  WIRE,
  comb4,
  otherLoop4,
  puzzleOf,
  sidesAlong,
  walled4,
} from "../test-boards";
import {
  JOINED,
  fixedIn,
  keysIn,
  keysMissing,
  keysShown,
  markedMessages,
  namesIn,
  textsIn,
} from "../test-messages";
import type { GameStorage } from "../utils/storage";

// Lets React know that the updates below are wrapped in act().
(
  globalThis as { IS_REACT_ACT_ENVIRONMENT?: boolean }
).IS_REACT_ACT_ENVIRONMENT = true;

/** The player on the board that a hint of the golden file was given for. */
function given(kind: string): Partial<PlayerProps> {
  const index = WIRE_HINTS.findIndex(
    ({ hint }) =>
      hint.kind === kind || (hint.kind === "step" && hint.technique === kind),
  );
  const { puzzle, board, hint } = WIRE[index];
  return {
    puzzle,
    solution: structuredClone(
      WIRE_HINTS[index].arguments.solution,
    ) as unknown as Solution,
    initialBoard: board,
    engine: { ...engine, requestHint: () => Promise.resolve(hint) },
  };
}

const engine: ZebraLoopEngine = {
  generatePuzzle: () => Promise.resolve({ ...tutorial6, difficulty: "hard" }),
  requestHint: () => Promise.resolve(null),
  randomSeed: () => 7n,
};

let container: HTMLDivElement;
let root: Root;

beforeEach(() => {
  vi.useFakeTimers({ toFake: ["setTimeout", "clearTimeout"] });
  container = document.createElement("div");
  document.body.appendChild(container);
  root = createRoot(container);
});

afterEach(() => {
  act(() => root.unmount());
  container.remove();
  vi.useRealTimers();
});

const render = (node: ReactNode) => act(() => root.render(node));
const find = (selector: string) => container.querySelector(selector);
const wait = (ms: number) => act(async () => vi.advanceTimersByTime(ms));

/**
 * Presses a button by its name, or by the key of that in marked messages: the one
 * in front if a dialog has it too.
 */
async function press(name: string) {
  await wait(HINT_SETTLE_MS);
  const button = [...container.querySelectorAll("button")].findLast((b) => {
    const shown = b.getAttribute("aria-label") ?? b.textContent;
    return shown === name || keysIn(shown)[0] === name;
  });
  if (!button) throw new Error(`no "${name}" button`);
  await act(async () => button.click());
}

/** Presses keys on the board one after the other; `+` stands for Shift. */
const keys = (...names: string[]) =>
  names.forEach((name) =>
    act(() => {
      find(".zebra-playable")!.dispatchEvent(
        new KeyboardEvent("keydown", {
          key: name.replace("+", ""),
          shiftKey: name.startsWith("+"),
          ctrlKey: name === "z" || name === "y",
          bubbles: true,
        }),
      );
    }),
  );
const [UP, RIGHT, DOWN, LEFT] = [
  "ArrowUp",
  "ArrowRight",
  "ArrowDown",
  "ArrowLeft",
];

const player = (props: Partial<PlayerProps> = {}) => (
  <Player
    {...comb4}
    engine={engine}
    difficulty="hard"
    onNewPuzzle={() => {}}
    onShowHowToPlay={() => {}}
    {...props}
  />
);

/** Lets the main pointer be a finger, on a screen as small as that of a phone. */
async function onPhone(go: () => Promise<void> | void) {
  const matchMedia = vi.spyOn(window, "matchMedia").mockImplementation(
    (query) =>
      Object.assign(new EventTarget(), {
        matches: query === "(pointer: coarse)",
      }) as unknown as MediaQueryList,
  );
  try {
    await go();
  } finally {
    // What comes after it has a mouse again.
    render(null);
    matchMedia.mockRestore();
  }
}

/** A storage that has kept this board, whatever the puzzle is. */
const storageWith = (board: Board): GameStorage => ({
  getItem: (key) => (key.includes(":board:") ? JSON.stringify(board) : null),
  setItem: () => {},
  removeItem: () => {},
});

/** A walk takes much less, but the machine can be busy. */
const WALK_LIMIT_MS = 60_000;

describe("the messages of a host", () => {
  /** The keys of all that a walk has shown so far. */
  let seen: Set<string>;

  /**
   * Expects that `fixedIn` finds nothing in what is shown now, that the texts of
   * these keys are among it, that none of it says which language it is in, and
   * that all that needs a name for a screen reader has one from a message: a
   * board, and the panel of a hint, the one that says what it is. That another
   * text is the right one for its place is not looked at.
   */
  function look(...expected: string[]) {
    expect(textsIn(container).flatMap(fixedIn)).toEqual([]);
    const withLang = [...container.querySelectorAll("[lang]")];
    expect(withLang.map(({ outerHTML }) => outerHTML)).toEqual([]);
    const misnamed = namesIn(container).filter(({ element, key }) => {
      if (element.matches("svg")) return key !== "board";
      if (element.matches("[data-slot=hint]")) return key !== "hint";
      return key === undefined;
    });
    expect(misnamed.map(({ element }) => element.outerHTML)).toEqual([]);
    const shown = keysShown(container);
    expect(expected.filter((key) => !shown.includes(key))).toEqual([]);
    for (const key of shown) seen.add(key);
  }
  /** Begins a game on a board, anew also if it is the one before. */
  function play(props: Partial<PlayerProps> = {}) {
    render(null);
    render(player({ messages: markedMessages, ...props }));
  }
  function openApp(props: Partial<PuzzleAppProps> = {}) {
    render(null);
    render(<PuzzleApp engine={engine} messages={markedMessages} {...props} />);
  }
  /** Presses Check or Hint a second time, and expects that it counts two uses. */
  async function pressAgain(name: "check" | "hint") {
    await press(name);
    const counts = [...container.querySelectorAll("button + [aria-hidden]")];
    expect(counts.map((count) => count.textContent)).toEqual(["2"]);
  }
  const lines = (...paths: number[][]): Board => ({
    lines: paths.flatMap((path) => sidesAlong(4, path)),
    crosses: [],
  });

  /**
   * What it takes to show every text that a component says, state by state. A
   * text that is new needs a place in here.
   */
  const WALKS: Record<string, () => Promise<void> | void> = {
    "a board in play": () => {
      play({ initialBoard: lines([0, 1, 2]) });
      look("title", "difficulties.hard", "howToPlay", "newPuzzle", "board");
      look("undo", "redo", "reset", "check", "hint", "help");
      look("autoCrosses", "autoCrossesNote");
      look("speech.help", "sentenceGap", "speech.helpSplit");
      const autoCrosses = find("[role=switch]") as HTMLInputElement;
      act(() => autoCrosses.click());
      expect(autoCrosses.checked).toBe(false);
      look("autoCrosses");
    },

    "a board with less around it": () => {
      play({ assist: "check" });
      look("check", "undo", "speech.help");
      play({
        assist: "none",
        difficulty: undefined,
        showTitle: false,
        onNewPuzzle: undefined,
        onShowHowToPlay: undefined,
      });
      look("undo", "help", "board");
      openApp({ showTitle: false });
      look("howToPlay", "generate");
    },

    "a board under a finger": () =>
      onPhone(() => {
        play();
        look("helpTouch");
      }),

    "a hint": async () => {
      for (const technique of ["line-count", "deep-what-if"]) {
        play(given(technique));
        await press("hint");
        look(`hints.names.${technique}`, "nameGap", "used", "close");
        look("aboutTechnique", "showWhy");
        await press("showWhy");
        look(`hints.names.${technique}`, "nameGap", "apply");
        await press("apply");
        look("help");
      }
      play({ ...given("line-count"), onShowHowToPlay: undefined });
      await press("hint");
      look("hints.names.line-count");
    },

    "a hint that is no step": async () => {
      play(given("mistakes"));
      await press("hint");
      look("hints.mistakesName", "nameGap", "hints.mistakes", "takeOff");
      await press("takeOff");
      look("help");
      // One alone.
      const [line] = sidesAlong(4, [5, 6]);
      const hint: Hint = { kind: "mistakes", sides: [line] };
      play({
        initialBoard: { lines: [line], crosses: [] },
        engine: { ...engine, requestHint: () => Promise.resolve(hint) },
      });
      await press("hint");
      look("hints.mistakesName", "nameGap", "hints.mistakes", "takeOff");
      // Hint takes no press on a solved board, so its answer is shown by hand.
      const solved = WIRE.find(({ hint }) => hint.kind === "solved")!;
      const { name, sentence } = hintWords(
        solved.hint,
        solved.puzzle,
        solved.board,
        markedMessages.hints,
      );
      const nothing = () => {};
      render(
        <HintPanel
          hint={solved.hint}
          whole
          name={name}
          text={sentence}
          onShowWhole={nothing}
          onApply={nothing}
          onErase={nothing}
          onClose={nothing}
          onFocusLost={nothing}
          texts={markedMessages}
        />,
      );
      look("hints.solvedName", "hints.solved", "close");
      play(given("reveal"));
      await press("hint");
      look("hints.revealName", "nameGap", "hints.reveal", "apply");
      play();
      await press("hint");
      look("noHint", "used");
      await pressAgain("hint");
      look("noHint", "used");
      // While the engine is at work, and after it has failed.
      const requestHint = vi.fn<ZebraLoopEngine["requestHint"]>();
      requestHint.mockReturnValueOnce(new Promise(() => {}));
      play({ engine: { ...engine, requestHint } });
      await press("hint");
      look("hint", "help", "used");
      requestHint.mockRejectedValueOnce(new Error("503"));
      play({ engine: { ...engine, requestHint } });
      await press("hint");
      look("noHint", "used");
    },

    "the answer of Check": async () => {
      play();
      await press("check");
      look("checkNone", "used");
      await pressAgain("check");
      look("checkNone", "used");
      const [line, more] = [sidesAlong(4, [5, 6]), sidesAlong(4, [4, 5, 6])];
      const [cross, crosses] = [
        sidesAlong(4, [0, 1]),
        sidesAlong(4, [4, 0, 1]),
      ];
      for (const wrong of [
        { lines: line, crosses: [] },
        { lines: more, crosses: [] },
        { lines: [], crosses: cross },
        { lines: [], crosses },
        { lines: line, crosses: cross },
      ]) {
        play({ initialBoard: wrong });
        await press("check");
        look("checkSome", "used");
      }
    },

    "what is red": async () => {
      /** Looks at it alone, and under each answer that can stand over it. */
      const on = async (
        puzzle: Fixture["puzzle"],
        initialBoard: Board,
        ...rules: string[]
      ) => {
        play({ puzzle, initialBoard });
        look("ruleBroken", ...rules);
        await press("check");
        look("ruleBroken", ...rules);
        expect(find("[role=status]")!.textContent).toMatch(/check(Some|None)/);
        await press("hint");
        look("noHint", "ruleBroken", ...rules);
        for (const arrow of [RIGHT, DOWN]) {
          play({ puzzle, initialBoard });
          keys("c", arrow);
          look("splitLead", "ruleBroken", ...rules);
        }
      };
      // With a number at both grid lines of the first cell, which are split.
      const numbers = (across: number, down: number) =>
        puzzleOf(4, {
          vertical: [across, null, null],
          horizontal: [down, null, null],
        });
      const small = [0, 1, 5, 4, 0];
      const cross = { crosses: sidesAlong(4, [0, 4]) };
      await on(numbers(2, 2), lines([1, 5, 9], [5, 6]), "ruleCrowded");
      await on(numbers(2, 2), lines(small), "ruleEarly");
      await on(numbers(0, 2), lines([0, 1]), "ruleNumberOver", "tallyNote");
      await on(numbers(2, 4), { lines: [], ...cross }, "ruleNumberShort");
      await on(
        numbers(0, 4),
        { ...lines([0, 1]), ...cross },
        "ruleNumberOver",
        "ruleNumberShort",
      );
      await on(
        puzzleOf(4, { vertical: [0, null, null], horizontal: [2, null, 4] }),
        {
          ...lines(small, [9, 10, 11], [10, 14]),
          crosses: sidesAlong(4, [8, 12]),
        },
        "ruleCrowded",
        "ruleEarly",
        "ruleNumberOver",
        "ruleNumberShort",
      );
      // Two of each: cells, numbers that are passed, and numbers out of reach.
      await on(
        puzzleOf(4, { vertical: [0, 0, null], horizontal: [4, null, 4] }),
        {
          ...lines([0, 1, 5, 9], [2, 6, 10], [5, 6]),
          crosses: [...cross.crosses, ...sidesAlong(4, [8, 12])],
        },
        "ruleCrowded",
        "ruleNumberOver",
        "ruleNumberShort",
      );
      const { ruleCrowded, ruleNumberOver, ruleNumberShort } = defaultMessages;
      for (const rule of [ruleCrowded, ruleNumberOver, ruleNumberShort]) {
        expect(find("[role=status]:nth-of-type(2)")!.textContent).toContain(
          rule(2),
        );
      }
      // A loop through every cell, which leaves a number unmet.
      play({
        puzzle: puzzleOf(4, { horizontal: [4, null, null] }),
        initialBoard: { lines: [...otherLoop4.lines], crosses: [] },
      });
      look("loopBroken", "ruleNumberShort");
      await press("check");
      look("checkSome", "ruleBroken", "ruleNumberShort");
    },

    "a solved board": async () => {
      const initialBoard = { lines: [...comb4.solution.lines], crosses: [] };
      const solved = { initialBoard, onNextPuzzle: () => {} };
      play({ initialBoard });
      look("solved");
      // It is solved again after Reset and Undo, with a step to redo.
      await press("reset");
      await press("reset");
      look("resetDone");
      await press("undo");
      look("solved");
      play(solved);
      look("solved", "nextPuzzle");
      // What a key says there is the same word.
      keys("x");
      look("solved", "speech.cell");
      play({ ...solved, nextPuzzlePending: true });
      look("solved", "generating");
    },

    "the questions": async () => {
      play({ initialBoard: lines([0, 1]) });
      await press("newPuzzle");
      look("leaveTitle", "leaveMessage", "leaveConfirm", "cancel");
      await press("cancel");
      await press("reset");
      look("resetTitle", "resetMessage", "reset", "cancel");
      await press("reset");
      look("resetDone");
    },

    "a number that is split by colour": () => {
      const puzzle = puzzleOf(4, {
        vertical: [2, null, null],
        horizontal: [4, null, null],
      });
      play({ puzzle });
      for (const arrow of [RIGHT, DOWN]) {
        keys("c", arrow);
        look("splitLead", "hints.lineWithCountAt", "splitKind", "tallyNote");
      }
    },

    "what is said after a key": () => {
      play(walled4);
      look("speech.help", "speech.helpSplit");
      for (const [key, outcome] of [
        ["x", "crossWaits"],
        ["x", "crossCancelled"],
        ["x", "crossWaits"],
        [RIGHT, "crossSet"],
        [UP, "noCell"],
        ["c", "splitWaits"],
        [RIGHT, "noSplit"],
        ["c", "splitWaits"],
        ["c", "splitCancelled"],
        [`+${DOWN}`, "lineDrawn"],
        [`+${RIGHT}`, "blackInTheWay"],
        ["z", "undone"],
        ["y", "redone"],
        [`+${UP}`, "lineErased"],
        ["x", "crossWaits"],
        [RIGHT, "crossErased"],
        [DOWN, "cell"],
        [RIGHT, "blackCell"],
        [`+${DOWN}`, "inBlackCell"],
        [DOWN, "walls"],
        [`+${LEFT}`, "wallInTheWay"],
      ]) {
        keys(key);
        look(`speech.${outcome}`, "speech.cell");
      }
      // The numbers outside the grid, and the end of a split.
      play(tutorial6);
      look("speech.counts");
      keys("c", DOWN, "c", DOWN);
      look("speech.splitEnded");
    },

    "the form": async () => {
      let fail: (error: unknown) => void = () => {};
      const generatePuzzle = () =>
        new Promise<GenerateResult>((_, reject) => {
          fail = reject;
        });
      openApp({ engine: { ...engine, generatePuzzle } });
      const { difficulties } = defaultMessages;
      look("title", "howToPlay", "size", "difficulty", "generate");
      look(...Object.keys(difficulties).map((name) => `difficulties.${name}`));
      look("seed", "seedRandom");
      await press("howToPlay");
      look("rules.title", "hints.techniquesTitle", "gotIt");
      await press("gotIt");
      await press("generate");
      look("generating");
      // After a second it can be cancelled, and a line says what goes on.
      await wait(1000);
      look("generating", "cancel");
      await press("cancel");
      look("generate");
      // The words of an engine are its own. This one has a number, or says nothing.
      for (const error of [new Error("503"), 503, new Error("")]) {
        await press("generate");
        await act(async () => fail(error));
        look("generateFailed", "lastSeed");
      }
      openApp({ initialForm: { seed: -1n } });
      await press("generate");
      look("seedInvalid");
    },

    "the form after a puzzle": async () => {
      /** Opens the app at a solved puzzle, and asks for the next one. */
      const goOn = async (next: Partial<ZebraLoopEngine>) => {
        const generatePuzzle = vi
          .fn<ZebraLoopEngine["generatePuzzle"]>()
          .mockResolvedValueOnce({ ...comb4, difficulty: "hard" })
          .mockReturnValue(new Promise(() => {}));
        openApp({
          engine: { ...engine, generatePuzzle, ...next },
          initialRequest: { n: 4, seed: 7n },
          storage: storageWith({
            lines: [...comb4.solution.lines],
            crosses: [],
          }),
        });
        await act(async () => {});
        look("solved", "nextPuzzle", "seedOf");
        await press("nextPuzzle");
        return generatePuzzle;
      };
      // The form takes over from a puzzle that is long in the making.
      await goOn({});
      look("solved", "generating");
      await wait(1000);
      look("size", "generating", "cancel");
      await press("cancel");
      look("generate", "lastSeed");
      // And where there is none.
      await goOn({
        randomSeed: () => {
          throw new Error("503");
        },
      });
      look("generate", "generateFailed", "lastSeed");
    },

    "the app with a puzzle": async () => {
      // On its way, which can take long.
      openApp({
        engine: { ...engine, generatePuzzle: () => new Promise(() => {}) },
        initialRequest: { n: 6, seed: 7n },
      });
      look("size", "generating");
      await wait(1000);
      look("size", "generating", "cancel");
      const generatePuzzle = () =>
        Promise.resolve({ ...tutorial6, difficulty: "hard", exact: false });
      openApp({
        engine: { ...engine, generatePuzzle } as ZebraLoopEngine,
        initialRequest: { n: 6, seed: 7n, difficulty: "master" },
      });
      await act(async () => {});
      look("notExact", "difficulties.master", "difficulties.hard", "seedOf");
      await press("howToPlay");
      look("rules.title");
    },

    "from a hint to its lesson": async () => {
      // One of the lessons that are always open, and one that unfolds.
      for (const technique of ["line-count", "deep-what-if"]) {
        const { puzzle, solution, initialBoard, engine } = given(technique);
        const made = { puzzle, solution, difficulty: "hard" } as GenerateResult;
        openApp({
          engine: { ...engine!, generatePuzzle: () => Promise.resolve(made) },
          initialRequest: { n: puzzle!.n, seed: 7n },
          storage: storageWith(initialBoard!),
        });
        await act(async () => {});
        await press("hint");
        await press("aboutTechnique");
        look("howToPlay", "contents", `hints.names.${technique}`, "gotIt");
        look(`hints.lessons.${technique}.0`, "hints.splitLesson");
      }
    },

    "How to play with less help": () => {
      const open = (assist: "check" | "none") => {
        render(null);
        render(
          <HowToPlayModal
            assist={assist}
            messages={markedMessages}
            onClose={() => {}}
          />,
        );
      };
      open("check");
      look("controls.checkText", "controls.keysText", "hints.techniquesTitle");
      open("none");
      look("controls.resetText", "controls.keysText", "hints.techniquesTitle");
    },

    "How to play on a phone": () =>
      onPhone(() => {
        render(<HowToPlayModal messages={markedMessages} onClose={() => {}} />);
        look("controls.keys", "controls.keysText", "hints.names.what-if");
      }),

    "How to play": () => {
      render(<HowToPlayModal messages={markedMessages} onClose={() => {}} />);
      look("howToPlay", "close", "contents", "gotIt", "board");
      look("rules.title", "controls.title", "hints.techniquesTitle");
      // The names of buttons, two of them in one row.
      look("undo", "redo", "reset", "check", "hint");
    },
  };

  const walked = new Map<string, Promise<Set<string>>>();
  /** Takes a walk, once for all tests, and gives the keys that it has shown. */
  function walk(name: string): Promise<Set<string>> {
    const go = async () => {
      seen = new Set();
      await WALKS[name]();
      return seen;
    };
    const known = walked.get(name) ?? go();
    walked.set(name, known);
    return known;
  }

  it.each(Object.keys(WALKS))(
    "are all that is said: %s",
    async (name) => {
      expect((await walk(name)).size).toBeGreaterThan(0);
    },
    WALK_LIMIT_MS,
  );

  it(
    "are each shown somewhere",
    async () => {
      const shown: string[] = [];
      for (const name of Object.keys(WALKS)) shown.push(...(await walk(name)));
      expect(keysMissing("components", shown)).toEqual([]);
    },
    WALK_LIMIT_MS,
  );

  it("are marked with no language, which only the host knows", () => {
    render(
      <div lang="fr">
        {player({ messages: markedMessages })}
        <HowToPlayModal messages={markedMessages} onClose={() => {}} />
      </div>,
    );
    expect(find(".zebra-player")!.closest("[lang]")).toBe(find("[lang=fr]"));
    expect(find("dialog")!.closest("[lang]")).toBe(find("[lang=fr]"));
  });

  it("can change during a game, with a hint open", async () => {
    render(player(given("line-count")));
    await press("Hint");
    await press("Show why");
    // A mark before the first word keeps it from a capital letter.
    const sentence = () =>
      find("[data-slot=hint] p")!
        .textContent.replace(/ǅ⟦[^¦]*¦|⟧/g, "")
        .toLowerCase();
    const before = sentence();
    render(player({ ...given("line-count"), messages: markedMessages }));
    expect(sentence()).toBe(before);
    expect(textsIn(container).flatMap(fixedIn)).toEqual([]);
    expect(keysShown(container)).toContain("apply");
  });

  it("get the names of the difficulties as the host writes them", async () => {
    const messages: Messages = {
      ...defaultMessages,
      difficulties: {
        ...defaultMessages.difficulties,
        hard: "Schwer",
        master: "Meister",
      },
      notExact: (asked, has) => `Stufe ${has} statt ${asked}`,
    };
    render(
      <PuzzleApp
        engine={{
          ...engine,
          generatePuzzle: () =>
            Promise.resolve({ ...tutorial6, difficulty: "hard", exact: false }),
        }}
        messages={messages}
        initialRequest={{ n: 6, seed: 7n, difficulty: "master" }}
      />,
    );
    await act(async () => {});
    expect(find("[data-slot=notice]")!.textContent).toBe(
      "Stufe Schwer statt Meister",
    );
  });

  it("can be those of the player with a few words changed", () => {
    const difficulties = {
      ...defaultMessages.difficulties,
      hard: "Tricky",
    };
    render(player({ messages: { ...defaultMessages, difficulties } }));
    expect(find("[data-slot=header]")!.textContent).toBe(
      "Zebra LoopTricky?New puzzle",
    );
  });
});

describe.each(JOINED)("what joins the texts of a host: %s", (_, messages) => {
  const { sentenceGap: gap, nameGap } = messages;
  const said = (selector: string) =>
    [...container.querySelectorAll(selector)].map((part) => part.textContent);

  it("is between the rules that are broken", () => {
    const board = {
      lines: [
        ...sidesAlong(4, [0, 1, 5, 4, 0]),
        ...sidesAlong(4, [2, 6, 10]),
        ...sidesAlong(4, [6, 7]),
      ],
      crosses: [],
    };
    render(player({ messages, initialBoard: board }));
    const crowded = "The cell tinted red has too many lines.";
    const early = "A loop closes before every cell is visited.";
    expect(said("[role=status]")[1]).toBe(
      `Red shows a broken rule.${gap}${crowded}${gap}${early}`,
    );
  });

  it("is in the room that is kept for all that the status line can say", () => {
    const puzzle = puzzleOf(4, { vertical: [2, null, null] });
    render(player({ messages, puzzle }));
    const { ruleNumberOver, ruleNumberShort, ...texts } = defaultMessages;
    const numbers = `${ruleNumberOver(2)}${gap}${ruleNumberShort(2)}`;
    const sides = 24;
    const rooms = [...find("[data-slot=room]")!.children].map((room) =>
      Array.from(room.children, (part) => part.textContent),
    );
    expect(rooms).toEqual(
      [
        [texts.help, ""],
        [texts.resetDone, ""],
        [texts.checkNone, ""],
        [texts.noHint, ""],
        [texts.checkSome(sides, sides), ""],
        [texts.loopBroken, numbers],
        [
          "",
          [
            texts.ruleBroken,
            texts.ruleCrowded(2),
            texts.ruleEarly,
            numbers,
          ].join(gap),
        ],
      ].map((room) => [...room, texts.tallyNote]),
    );
  });

  it("is nothing before the tally of a colour, whatever stands before that", () => {
    const splitKind = (_: boolean, dark: boolean) =>
      dark ? "Dark=" : "Light=";
    const puzzle = puzzleOf(4, { vertical: [2, null, null] });
    render(player({ messages: { ...messages, splitKind }, puzzle }));
    keys("c", RIGHT);
    // The only spaces are those around the signs.
    expect(said("[role=status]")[0]).toBe(
      "The grid line with the 2 between columns 1 and 2, by colour: ● Dark=0/1 ○ Light=0/1",
    );
  });

  it("is between the two parts of what describes the keys", () => {
    render(player({ messages }));
    const { help, helpSplit } = defaultMessages.speech;
    const id = find(".zebra-playable")!.getAttribute("aria-describedby")!;
    expect(document.getElementById(id)!.textContent).toBe(
      `${help}${gap}${helpSplit}`,
    );
    render(player({ messages, assist: "check" }));
    expect(document.getElementById(id)!.textContent).toBe(help);
  });

  it("is between the name of a hint and its text, as it is read out", async () => {
    render(player({ ...given("line-count"), messages }));
    await press("Hint");
    const read = () => said("[aria-live]").at(-1);
    const text = () => find("[data-slot=hint] p")!.textContent;
    expect(text()).toMatch(/^Look at /);
    expect(read()).toBe(`Exact count${nameGap}${text()}`);
    await press("Show why");
    expect(text()).toMatch(/ an ×\.$/);
    expect(read()).toBe(`Exact count${nameGap}${text()}`);
  });

  it("is in what is read out after a key", () => {
    render(player({ messages }));
    keys(`+${RIGHT}`);
    expect(said("[aria-live]")[0]).toBe(
      `Line drawn right.${gap}Row 1, column 2.${gap}Line left.${gap}Edge of the board up.`,
    );
  });
});
