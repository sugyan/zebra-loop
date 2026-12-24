// @vitest-environment happy-dom
import { act, StrictMode } from "react";
import { createRoot, type Root } from "react-dom/client";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import type { Hint } from "../engine/hint";
import type { ZebraLoopEngine } from "../engine/types";
import { Grid } from "../grid";
import { HINT_TEXTS } from "../hints/texts";
import { hintWords } from "../hints/words";
import { TEXTS, type Lang } from "../i18n";
import type { GameAction } from "../state/types";
import { WIRE, comb4, puzzleOf, type GivenHint } from "../test-boards";
import type { Board, Puzzle, Solution } from "../types";
import { marksOf, boardOf } from "../utils/marks";
import { WIRE_HINTS } from "../engine/wire.generated";
import { HINT_SETTLE_MS } from "./HintPanel";
import { Player, type PlayerProps } from "./Player";

/*
 * The hints in the player, with an engine that replays the golden file of the
 * wire format.
 */

// Lets React know that the updates below are wrapped in act().
(
  globalThis as { IS_REACT_ACT_ENVIRONMENT?: boolean }
).IS_REACT_ACT_ENVIRONMENT = true;

let container: HTMLDivElement;
let root: Root;

// The button of a hint takes no press for a moment after it has turned into
// another one. The presses below come after that moment, unless they say so.
beforeEach(() => {
  vi.useFakeTimers({ toFake: ["setTimeout", "clearTimeout"] });
});

afterEach(() => {
  act(() => root.unmount());
  container.remove();
  vi.useRealTimers();
});

interface Given extends GivenHint {
  solution: Solution;
}

const GIVEN: Given[] = WIRE_HINTS.map((call, i) => ({
  ...WIRE[i],
  solution: structuredClone(call.arguments.solution) as unknown as Solution,
}));
const given = (kind: string) =>
  GIVEN.find(
    ({ hint }) =>
      hint.kind === kind || (hint.kind === "step" && hint.technique === kind),
  )!;

const same = (puzzle: Puzzle, a: Board, b: Board) =>
  JSON.stringify(boardOf(marksOf(puzzle, a))) ===
  JSON.stringify(boardOf(marksOf(puzzle, b)));

const requestHint = vi.fn<ZebraLoopEngine["requestHint"]>();
/** Answers as the golden file does for the board, or has no hint. */
function replay(puzzle: Puzzle, _: Solution, board: Board) {
  const found = GIVEN.find(
    (one) =>
      JSON.stringify(one.puzzle) === JSON.stringify(puzzle) &&
      same(puzzle, one.board, board),
  );
  return Promise.resolve(found?.hint ?? null);
}
const engine: ZebraLoopEngine = {
  generatePuzzle: () => Promise.reject(new Error("not used")),
  requestHint,
  randomSeed: () => 0n,
};

let actions: GameAction[];

function show(props: Omit<PlayerProps, "engine"> & { strict?: boolean }) {
  const { strict = false, ...rest } = props;
  const player = (
    <Player
      engine={engine}
      lang="en"
      onAction={(action) => actions.push(action)}
      {...rest}
    />
  );
  act(() => root.render(strict ? <StrictMode>{player}</StrictMode> : player));
}

/** Opens the player on the board that a hint was given for. */
function open(
  { puzzle, solution, board }: Given,
  props: Partial<PlayerProps> & { strict?: boolean } = {},
) {
  requestHint.mockReset();
  requestHint.mockImplementation(replay);
  actions = [];
  container = document.createElement("div");
  document.body.appendChild(container);
  root = createRoot(container);
  show({ puzzle, solution, initialBoard: board, ...props });
}

const find = <E extends Element>(selector: string) =>
  container.querySelector<E>(selector);
const all = (selector: string) => [...container.querySelectorAll(selector)];
const sides = (selector: string) =>
  all(selector)
    .map((element) => Number(element.getAttribute("data-side")))
    .sort((a, b) => a - b);
const panel = () => find<HTMLElement>("[data-slot=hint]");
const told = () =>
  panel() && [
    panel()!.querySelector("h2")!.textContent,
    panel()!.querySelector("p")!.textContent,
  ];
const buttons = (within: Element | null) =>
  [...(within?.querySelectorAll("button") ?? [])].map(
    (button) => button.getAttribute("aria-label") ?? button.textContent,
  );
function button(name: string): HTMLButtonElement {
  const found = [...container.querySelectorAll("button")].find(
    (b) => (b.getAttribute("aria-label") ?? b.textContent) === name,
  );
  if (!found) throw new Error(`no "${name}" button`);
  return found;
}
/** Lets as much time pass as the button of a hint needs to take a press. */
const settle = () => act(async () => vi.advanceTimersByTime(HINT_SETTLE_MS));
/**
 * Presses a button, and lets the engine answer. A press that is `atOnce` comes
 * right after the one before it.
 */
const press = async (name: string, detail = 1, atOnce = false) => {
  if (!atOnce) await settle();
  await act(async () => {
    button(name).dispatchEvent(
      new MouseEvent("click", { bubbles: true, detail }),
    );
  });
};
/**
 * Presses Enter on a button that has the focus. As in a browser that is a click,
 * also for each repeat, unless something keeps the key from it.
 */
const pressKey = async (name: string, init: KeyboardEventInit = {}) => {
  if (!init.repeat) await settle();
  await act(async () => {
    const target = button(name);
    target.focus();
    const event = new KeyboardEvent("keydown", {
      key: "Enter",
      bubbles: true,
      cancelable: true,
      ...init,
    });
    if (target.dispatchEvent(event)) {
      target.dispatchEvent(new MouseEvent("click", { bubbles: true }));
    }
  });
};
/** Presses Escape where the focus is, and tells whether the page has used it. */
async function escape(init: KeyboardEventInit = {}): Promise<boolean> {
  const event = new KeyboardEvent("keydown", {
    key: "Escape",
    bubbles: true,
    cancelable: true,
    ...init,
  });
  await act(async () => document.activeElement!.dispatchEvent(event));
  return event.defaultPrevented;
}
const status = () => find("[data-slot=notes] [role=status]")!.textContent;
const marksOnBoard = () => ({
  lines: sides(".zebra-segment"),
  crosses: sides("[data-layer=marks] .zebra-cross:not(.zebra-auto)"),
});
const ghosts = () => sides("[data-layer=ghosts] path[data-side]");
const used = () => {
  const id = button("Hint").getAttribute("aria-describedby");
  return id && document.getElementById(id)!.textContent;
};
const wordsOf = ({ hint, puzzle, board }: GivenHint, lang: Lang = "en") =>
  hintWords(hint, puzzle, board, HINT_TEXTS[lang]);

describe("a hint that is no step", () => {
  it.each(["mistakes", "reveal"])(
    "has a name that is plain text: %s",
    async (kind) => {
      const onShowHowToPlay = vi.fn();
      const one = given(kind);
      open(one, { onShowHowToPlay });
      await press("Hint");
      expect(told()![0]).toBe(wordsOf(one).name);
      expect(panel()!.querySelector("h2 button")).toBeNull();
      await press("How to play");
      expect(onShowHowToPlay.mock.calls).toEqual([[undefined]]);
    },
  );
});

describe("a step", () => {
  const step = given("two-ways-in");
  const { name, pointer, sentence } = wordsOf(step);

  it("shows its place first, and nothing of what follows", async () => {
    open(step);
    await press("Hint");
    expect(told()).toEqual([name, pointer]);
    expect(buttons(panel())).toEqual(["Show why", "Close"]);
    expect(all("[data-layer=lit-cells] rect")).toHaveLength(6);
    expect(ghosts()).toEqual([]);
    expect(find(".zebra-lit-frame")).toBeNull();
    expect(actions).toEqual([]);
  });

  it("shows the mark that a what-if assumes already at its place, and sets none of its trials", async () => {
    const whatIf = given("what-if");
    if (whatIf.hint.kind !== "step") throw whatIf;
    const { reason, marks } = whatIf.hint;
    if (reason.kind !== "what-if") throw reason;
    const trials = () =>
      sides("[data-layer=ghosts] path[data-side][data-trial]");
    const assumed = () => sides("[data-assumed]");
    open(whatIf);
    await press("Hint");
    expect(panel()!.dataset.stage).toBe("place");
    expect(sides(".zebra-lit-spot")).toEqual([reason.side]);
    expect([ghosts(), trials(), assumed()]).toEqual([
      [reason.side],
      [reason.side],
      [reason.side],
    ]);
    await press("Show why");
    expect(sides(".zebra-lit-spot")).toEqual([reason.side]);
    expect(assumed()).toEqual([reason.side]);
    expect(ghosts().length).toBeGreaterThan(1);
    expect(trials()).toEqual(ghosts());
    await press("Apply");
    expect(actions).toEqual([
      {
        type: "APPLY_HINT",
        marks: marks.map(([side, mark]) => ({ side, mark })),
      },
    ]);
  });

  it("then shows its reason, with its marks as ghosts", async () => {
    open(step);
    await press("Hint");
    await press("Show why");
    expect(told()).toEqual([name, sentence]);
    expect(buttons(panel())).toEqual(["Apply", "Close"]);
    expect(ghosts()).toEqual([2, 25]);
    expect(find(".zebra-lit-frame")).not.toBeNull();
    expect(marksOnBoard().lines).not.toContain(2);
    expect(actions).toEqual([]);
  });

  it("has a line for each round of a what-if, in one paragraph with the whole sentence", async () => {
    const whatIf = given("what-if");
    const { sentence } = wordsOf(whatIf);
    const lines = sentence.split("\n");
    expect(lines.length).toBeGreaterThan(3);
    open(whatIf);
    await press("Hint");
    await press("Show why");
    expect(told()![1]).toBe(sentence);
    const [text, ...more] = panel()!.querySelectorAll("p");
    expect(more).toEqual([]);
    expect([...text.children].map((line) => line.textContent)).toEqual(lines);
    const rounds = [...text.querySelectorAll("[data-round]")];
    expect(rounds.map((line) => line.textContent)).toEqual(lines.slice(1, -2));
    expect(rounds.map((line) => line.firstElementChild!.textContent)).toEqual(
      ["① ", "② ", "③ ", "④ "].slice(0, rounds.length),
    );
  });

  it("has a name that leads to its lesson, at both stages", async () => {
    const onShowHowToPlay = vi.fn();
    open(step, { onShowHowToPlay });
    const about = `About “${name}”`;
    await press("Hint");
    expect(buttons(panel())).toEqual([about, "Show why", "Close"]);
    // It is still the heading, and says no more to the eye.
    expect(button(about).parentElement!.localName).toBe("h2");
    expect(told()).toEqual([name, pointer]);
    await press(about);
    expect(onShowHowToPlay.mock.calls).toEqual([["two-ways-in"]]);
    expect(told()).toEqual([name, pointer]);

    await press("Show why");
    await press(about);
    // So does the button in the header.
    await press("How to play");
    expect(onShowHowToPlay.mock.calls).toEqual(Array(3).fill(["two-ways-in"]));
    expect(told()).toEqual([name, sentence]);
    expect(actions).toEqual([]);
  });

  it("gives the focus back to what had it before, also after its lesson", async () => {
    // As the window does: it takes the focus, and gives it back.
    const elsewhere = document.body.appendChild(
      document.createElement("button"),
    );
    open(step, { onShowHowToPlay: () => elsewhere.focus() });
    button("Hint").focus();
    await press("Hint");
    const about = button(`About “${name}”`);
    about.focus();
    await press(`About “${name}”`);
    expect(document.activeElement).toBe(elsewhere);
    act(() => about.focus());
    elsewhere.remove();
    expect(await escape()).toBe(true);
    expect(panel()).toBeNull();
    expect(document.activeElement).toBe(button("Hint"));
  });

  it("sets its marks in one step of the history", async () => {
    open(step);
    await press("Hint");
    await press("Show why");
    await press("Apply");
    expect(actions).toEqual([
      {
        type: "APPLY_HINT",
        marks: [
          { side: 2, mark: "line" },
          { side: 25, mark: "line" },
        ],
      },
    ]);
    expect(panel()).toBeNull();
    expect(marksOnBoard().lines).toEqual(
      [...step.board.lines, 2, 25].sort((a, b) => a - b),
    );
    await press("Undo");
    expect(marksOnBoard()).toEqual(step.board);
    expect(panel()).toBeNull();
  });

  it("is not applied by presses that come right after its reason", async () => {
    open(step);
    await press("Hint");
    await press("Show why");
    expect(button("Apply").hasAttribute("data-settling")).toBe(true);
    // The rest of a double click, of a row of taps, and a click that a browser
    // counts as the first one.
    for (const detail of [2, 3, 1]) await press("Apply", detail, true);
    expect(actions).toEqual([]);
    expect(told()).toEqual([name, sentence]);
    await act(async () => vi.advanceTimersByTime(HINT_SETTLE_MS - 1));
    await press("Apply", 1, true);
    expect(actions).toEqual([]);
    await act(async () => vi.advanceTimersByTime(1));
    expect(button("Apply").hasAttribute("data-settling")).toBe(false);
    // However the browser counts it by then.
    await press("Apply", 4, true);
    expect(actions).toHaveLength(1);
  });

  it("can be asked for its reason as soon as it is there", async () => {
    open(step);
    await press("Hint");
    expect(button("Show why").hasAttribute("data-settling")).toBe(false);
    await press("Show why", 1, true);
    expect(told()).toEqual([name, sentence]);
  });

  it("shows no more than its place after a double click on Hint", async () => {
    open(step);
    await press("Hint", 1);
    await press("Hint", 2);
    expect(told()).toEqual([name, pointer]);
    // Another click is another press, also as the third one of a row.
    await press("Hint", 3);
    expect(told()).toEqual([name, sentence]);
    expect(used()).toBe("Used 1 time");
  });

  it("goes one stage on for a key, however long it is held down", async () => {
    open(step);
    await pressKey("Hint");
    await pressKey("Hint", { repeat: true });
    expect(told()).toEqual([name, pointer]);
    await pressKey("Show why");
    expect(document.activeElement).toBe(button("Apply"));
    await pressKey("Apply", { repeat: true });
    await pressKey("Apply", { repeat: true });
    expect(told()).toEqual([name, sentence]);
    expect(actions).toEqual([]);
    // Pressed anew it does what the button says by then.
    await pressKey("Apply");
    expect(actions).toHaveLength(1);
    expect(used()).toBe("Used 1 time");
  });

  it("can be closed at both stages, which leaves the board alone", async () => {
    open(step);
    for (const stage of ["place", "whole"]) {
      await press("Hint");
      if (stage === "whole") await press("Show why");
      expect(panel()!.dataset.stage).toBe(stage);
      await press("Close");
      expect(panel()).toBeNull();
      expect(find("[data-layer=lit-cells]")).toBeNull();
      expect(ghosts()).toEqual([]);
    }
    expect(actions).toEqual([]);
    expect(used()).toBe("Used 2 times");
  });

  it("goes on to its reason when Hint is pressed again, and counts once", async () => {
    const onHintRequest = vi.fn();
    open(step, { onHintRequest });
    await press("Hint");
    await press("Hint");
    expect(told()).toEqual([name, sentence]);
    await press("Hint");
    expect(told()).toEqual([name, sentence]);
    expect(requestHint).toHaveBeenCalledTimes(1);
    expect(onHintRequest).toHaveBeenCalledTimes(1);
    expect(used()).toBe("Used 1 time");
  });

  it("is told in the language of the player, also when that changes", async () => {
    open(step, { lang: "ja" });
    await press("ヒント");
    const words = wordsOf(step, "ja");
    expect(told()).toEqual([words.name, words.pointer]);
    await press("理由を見る");
    expect(told()).toEqual([words.name, words.sentence]);
    expect(buttons(panel())).toEqual(["書き込む", "閉じる"]);
    show({ ...step, initialBoard: step.board, lang: "en" });
    expect(told()).toEqual([name, sentence]);
  });

  it("is read out at both stages", async () => {
    open(step);
    const live = () =>
      all("[aria-live=polite]")
        .map((region) => region.textContent)
        .filter((text) => text !== "");
    expect(live()).toEqual([]);
    await press("Hint");
    expect(live()).toEqual([`${name}: ${pointer}`]);
    await press("Show why");
    expect(live()).toEqual([`${name}: ${sentence}`]);
  });
});

describe("every hint of the golden file", () => {
  it.each(
    GIVEN.filter(({ hint }) => hint.kind !== "solved").map((one, i) => ({
      name: one.hint.kind === "step" ? one.hint.technique : one.hint.kind,
      i,
      one,
    })),
  )("can be asked for, read and applied: $name ($i)", async ({ one }) => {
    // Where the automatic crosses are on, a full cell needs no hint.
    const full = one === given("full-cell");
    open(one, { autoCrosses: !full, strict: true });
    await press("Hint");
    const { name, pointer, sentence } = wordsOf(one);
    if (one.hint.kind === "step") {
      expect(told()).toEqual([name, pointer]);
      await press("Show why");
    }
    expect(told()).toEqual([name, sentence]);
    await press(one.hint.kind === "mistakes" ? "Remove" : "Apply");
    expect(panel()).toBeNull();
    const { lines, crosses } = marksOnBoard();
    const loop = new Set(one.solution.lines);
    expect(lines.filter((side) => !loop.has(side))).toEqual([]);
    expect(crosses.filter((side) => loop.has(side))).toEqual([]);
    expect({ lines, crosses }).not.toEqual(one.board);
  });
});

describe("mistakes", () => {
  const mistakes = given("mistakes");

  it("are counted and marked on the board, with nothing else given away", async () => {
    open(mistakes);
    expect(all("[data-layer=marks] [data-side][data-wrong]")).toEqual([]);
    await press("Hint");
    const { name, sentence } = wordsOf(mistakes);
    expect(told()).toEqual([name, sentence]);
    expect(sentence).toContain("1 line and 1 × on the board are wrong");
    expect(sides("[data-layer=marks] [data-side][data-wrong]")).toEqual([0, 2]);
    expect(ghosts()).toEqual([]);
    expect(buttons(panel())).toEqual(["Remove", "Close"]);
    // It is no use of Check.
    expect(button("Check").getAttribute("aria-describedby")).toBeNull();
    await press("Close");
    expect(all("[data-side][data-wrong]")).toEqual([]);
  });

  it("are taken off in one step of the history", async () => {
    open(mistakes);
    await press("Hint");
    await press("Remove");
    expect(actions).toEqual([{ type: "ERASE_MARKS", sides: [0, 2] }]);
    expect(marksOnBoard()).toEqual({ lines: [1], crosses: [] });
    expect(panel()).toBeNull();
    await press("Undo");
    expect(marksOnBoard()).toEqual({ lines: [1, 2], crosses: [0] });
  });
});

describe("a revealed mark", () => {
  it("says that no technique leads on, and offers the one mark", async () => {
    const reveal = given("reveal");
    open(reveal);
    await press("Hint");
    expect(told()![1]).toBe(wordsOf(reveal).sentence);
    expect(ghosts()).toEqual([5]);
    expect(buttons(panel())).toEqual(["Apply", "Close"]);
    await press("Apply");
    expect(actions).toEqual([
      { type: "APPLY_HINT", marks: [{ side: 5, mark: "line" }] },
    ]);
  });
});

/** Answers with a mistake in each, some of which look like a hint. */
const ODD_ANSWERS: Record<string, unknown> = (() => {
  const step = (reason: { kind: string } & object, marks = [[3, "line"]]) => ({
    kind: "step",
    technique: reason.kind,
    marks,
    reason,
  });
  const fullCell = (cell: number) => ({ kind: "full-cell", cell });
  const whatIf = (parts: object) => ({
    kind: "what-if",
    side: 3,
    assumed: "cross",
    rounds: [],
    conflict: { kind: "too-many-lines", cell: 0, lines: 3 },
    ...parts,
  });
  const crossings = { need: 1, drawn: 0, open: 1, case: null };
  return {
    "a side below 0": { kind: "reveal", side: -1, mark: "line" },
    "a mark of another kind": { kind: "reveal", side: 3, mark: "dot" },
    "a step with such a mark": step(fullCell(0), [[3, "dot"]]),
    "an unknown technique": { ...step(fullCell(0)), technique: "xyz" },
    "a cell off the board": step(fullCell(999)),
    "a cell below 0": step(fullCell(-7)),
    "a round off the board": step(
      whatIf({
        rounds: [[{ side: 999, mark: "line", technique: "full-cell" }]],
      }),
    ),
    "a round without a side": step(whatIf({ rounds: [[{ mark: "line" }]] })),
    "a part with a cell missing": step({
      kind: "two-ways-in",
      sides: [1, 2],
      part: [null, 5],
    } as { kind: string }),
    "a chain with a cell missing": step({
      kind: "no-early-loop",
      side: 3,
      ends: [1, 2],
      chain: [undefined, 3],
    } as { kind: string }),
    "an area that is no list": step({
      kind: "area-colours",
      area: { cells: "abc" },
      dark: 1,
      light: 1,
      at_dark: { ...crossings, case: "needs-all" },
      at_light: crossings,
    } as { kind: string }),
    "a mistake where nothing is": { kind: "mistakes", sides: [7] },
    "a board that is not solved": { kind: "solved" },
    "a grid line off the board": step(
      whatIf({
        conflict: {
          kind: "count-exceeded",
          line: { vertical: true, index: 99 },
          count: 2,
          drawn: 3,
        },
      }),
    ),
    "a text": "hello",
    "a number": 5,
    "a list": [],
    nothing: undefined,
  };
})();

describe("an engine without a hint", () => {
  const step = given("line-count");

  it.each<[string, () => unknown]>([
    ["answers null", () => Promise.resolve(null)],
    ["fails", () => Promise.reject(new Error("no engine"))],
    [
      "throws",
      () => {
        throw new Error("no engine");
      },
    ],
    ["answers with something else", () => Promise.resolve({ kind: "joke" })],
    [
      "knows a technique more",
      () =>
        Promise.resolve({
          ...step.hint,
          technique: "crystal-ball",
          reason: { kind: "crystal-ball" },
        }),
    ],
    [
      "leaves a part of a reason out",
      () => Promise.resolve({ ...step.hint, reason: { kind: "full-cell" } }),
    ],
    [
      "has a mark off the board",
      () => Promise.resolve({ ...step.hint, marks: [[400, "line"]] }),
    ],
    ...Object.entries(ODD_ANSWERS).map(
      ([name, answer]) =>
        [`answers with ${name}`, () => Promise.resolve(answer)] satisfies [
          string,
          () => unknown,
        ],
    ),
  ])("gets one line, and the game goes on: it %s", async (_, answer) => {
    open(step);
    requestHint.mockImplementation(
      answer as unknown as ZebraLoopEngine["requestHint"],
    );
    await press("Hint");
    expect(panel()).toBeNull();
    expect(status()).toBe("There is no hint for this board.");
    expect(button("Hint").getAttribute("aria-busy")).toBe("false");
    // It can be asked again, and that counts again.
    requestHint.mockImplementation(replay);
    await press("Hint");
    expect(panel()).not.toBeNull();
    expect(used()).toBe("Used 2 times");
  });
});

describe("while the engine is at work", () => {
  const step = given("line-count");

  /** Opens the board with an engine that answers when it is told to. */
  function openSlow(props: Partial<PlayerProps> = {}) {
    open(step, props);
    const answers: ((hint: Hint | null) => Promise<void>)[] = [];
    requestHint.mockImplementation(
      () =>
        new Promise((resolve) => {
          answers.push((hint) => act(async () => resolve(hint)));
        }),
    );
    return answers;
  }

  it("shows that on the button, which takes no second press", async () => {
    const answers = openSlow();
    expect(button("Hint").getAttribute("aria-busy")).toBe("false");
    await press("Hint");
    expect(button("Hint").getAttribute("aria-busy")).toBe("true");
    expect(button("Hint").disabled).toBe(false);
    expect(find(".zebra-busy")).not.toBeNull();
    await press("Hint");
    expect(answers).toHaveLength(1);
    expect(used()).toBe("Used 1 time");
    await answers[0](step.hint);
    expect(panel()).not.toBeNull();
    expect(button("Hint").getAttribute("aria-busy")).toBe("false");
  });

  it("drops the answer for a board that has changed", async () => {
    const answers = openSlow();
    await press("Hint");
    await press("Reset");
    await act(async () => {
      [...find("dialog[open]")!.querySelectorAll("button")]
        .find((b) => b.textContent === "Reset")!
        .click();
    });
    expect(button("Hint").getAttribute("aria-busy")).toBe("false");
    await answers[0](step.hint);
    expect(panel()).toBeNull();
    // Also when the board is the same again by then.
    await press("Undo");
    expect(marksOnBoard()).toEqual(step.board);
    expect(panel()).toBeNull();
  });

  it("drops the first answer when a second one was asked for", async () => {
    const answers = openSlow();
    await press("Hint");
    await toggleAutoCrosses();
    await toggleAutoCrosses();
    await press("Hint");
    await answers[0](given("full-cell").hint);
    expect(panel()).toBeNull();
    await answers[1](step.hint);
    expect(told()![0]).toBe("Exact count");
  });

  it("drops the answer after the player has gone or has another puzzle", async () => {
    const answers = openSlow();
    const reported = vi.spyOn(console, "error").mockImplementation(() => {});
    await press("Hint");
    show(comb4);
    await answers[0](step.hint);
    expect(panel()).toBeNull();
    await press("Hint");
    act(() => root.render(null));
    await answers[1](step.hint);
    expect(container.innerHTML).toBe("");
    expect(reported).not.toHaveBeenCalled();
    reported.mockRestore();
  });

  it("shows nothing to a player whose host has left Hint out meanwhile", async () => {
    const answers = openSlow();
    await press("Hint");
    const { puzzle, solution, board } = step;
    show({ puzzle, solution, initialBoard: board, assist: "check" });
    await answers[0](step.hint);
    expect(panel()).toBeNull();
    expect(find("[data-layer=lit]")).toBeNull();
  });
});

const toggleAutoCrosses = () =>
  act(async () => find<HTMLInputElement>("[role=switch]")!.click());

describe("an open hint", () => {
  const step = given("two-ways-in");

  it("closes when the board changes under it", async () => {
    open(step);
    await press("Hint");
    await key("ArrowRight", { shiftKey: true });
    expect(actions).toEqual([{ type: "STROKE", cells: [0, 1] }]);
    expect(panel()).toBeNull();
    await press("Undo");
    expect(panel()).toBeNull();
  });

  it("stays when the board does not change", async () => {
    open(step);
    await press("Hint");
    // The cursor moves, and a line is refused by the frame.
    await key("ArrowRight");
    await key("ArrowUp", { shiftKey: true });
    expect(panel()).not.toBeNull();
    show({ ...step, initialBoard: step.board });
    expect(panel()).not.toBeNull();
  });

  it("gives way to Check and to the switch", async () => {
    open(step);
    await press("Hint");
    await press("Check");
    expect(panel()).toBeNull();
    expect(status()).toBe(TEXTS.en.checkNone);
    await press("Hint");
    expect(panel()).not.toBeNull();
    await toggleAutoCrosses();
    expect(panel()).toBeNull();
  });

  it("closes with the puzzle", async () => {
    open(step);
    await press("Hint");
    show(comb4);
    expect(panel()).toBeNull();
    expect(used()).toBeNull();
  });

  it("stands in the place of the notes, which keep their room", async () => {
    open(step);
    const notes = find<HTMLElement>("[data-slot=notes]")!;
    const [lines] = notes.children;
    const said = lines.textContent;
    expect(isInvisible(lines)).toBe(false);
    await press("Hint");
    expect([...notes.children]).toEqual([lines, panel()]);
    expect(isInvisible(lines)).toBe(true);
    expect(lines.textContent).toBe(said);
    await press("Close");
    expect(isInvisible(lines)).toBe(false);
  });

  it("stands under the buttons, with only the switch under it", async () => {
    open(step);
    await press("Hint");
    const after = (one: Element) => (other: Element) =>
      (one.compareDocumentPosition(other) &
        Node.DOCUMENT_POSITION_FOLLOWING) !==
      0;
    const order = [
      find(".zebra-playable")!,
      ...["Undo", "Redo", "Reset", "Check", "Hint"].map(button),
      panel()!,
      find("[role=switch]")!,
    ];
    order.slice(1).forEach((part, i) => {
      expect(after(order[i])(part), part.textContent!).toBe(true);
    });
  });

  it("leaves the help in the place of the notes, and no answer of Check", async () => {
    open(step);
    const help = status();
    await press("Check");
    expect(status()).toBe(TEXTS.en.checkNone);
    await press("Hint");
    await press("Close");
    expect(status()).toBe(help);
  });

  it("closes on Escape from the board, which keeps the focus", async () => {
    open(step);
    const board = find<SVGSVGElement>(".zebra-playable")!;
    board.focus();
    // Without a hint the key belongs to the page.
    expect(await escape()).toBe(false);
    await press("Hint");
    expect(await escape()).toBe(true);
    expect(panel()).toBeNull();
    expect(document.activeElement).toBe(board);
    expect(actions).toEqual([]);
  });

  it("closes on Escape from the panel, and gives the focus back", async () => {
    open(step);
    const board = find<SVGSVGElement>(".zebra-playable")!;
    for (const before of [board, button("Hint")]) {
      for (const stage of ["place", "whole"]) {
        await press("Hint");
        before.focus();
        button("Show why").focus();
        if (stage === "whole") await press("Show why");
        button("Close").focus();
        expect(await escape()).toBe(true);
        expect(panel(), stage).toBeNull();
        expect(document.activeElement).toBe(before);
      }
    }
    expect(actions).toEqual([]);
  });

  it("gives the focus to the board on Escape if nothing had it before", async () => {
    open(step);
    await press("Hint");
    (document.activeElement as HTMLElement | null)?.blur();
    button("Show why").focus();
    await escape();
    expect(document.activeElement).toBe(find(".zebra-playable"));
  });

  it("stays for the Escape that ends the wait for a cross", async () => {
    open(step);
    find<SVGSVGElement>(".zebra-playable")!.focus();
    await press("Hint");
    await key("x");
    expect(find(".zebra-arrow")).not.toBeNull();
    await escape();
    expect(find(".zebra-arrow")).toBeNull();
    expect(panel()).not.toBeNull();
    await escape({ repeat: true });
    expect(panel()).not.toBeNull();
    await escape();
    expect(panel()).toBeNull();
  });

  it("keeps an Escape that it has used, for as long as that is held", async () => {
    open(step);
    const letGo = () =>
      act(async () => {
        document.activeElement!.dispatchEvent(
          new KeyboardEvent("keyup", { key: "Escape", bubbles: true }),
        );
      });
    // From the board, from the panel, and the one that ends the wait for a
    // cross: a dialog of the host would close with a repeat that it gets.
    for (const from of ["board", "panel", "wait"]) {
      find<SVGSVGElement>(".zebra-playable")!.focus();
      await press("Hint");
      if (from === "panel") button("Close").focus();
      if (from === "wait") await key("x");
      expect(await escape(), from).toBe(true);
      expect(await escape({ repeat: true }), from).toBe(true);
      expect(await escape({ repeat: true }), from).toBe(true);
      await letGo();
      if (from === "wait") {
        expect(panel()).not.toBeNull();
        await press("Close");
      }
      expect(panel(), from).toBeNull();
      // Without a hint the key is the host's, held or not.
      expect(await escape(), from).toBe(false);
      expect(await escape({ repeat: true }), from).toBe(false);
      await letGo();
    }
  });

  it("leaves the focus to the board when it goes", async () => {
    open(step);
    const board = find<SVGSVGElement>(".zebra-playable")!;
    for (const name of ["Close", "Apply"]) {
      await press("Hint");
      if (name === "Apply") await press("Show why");
      button(name).focus();
      await press(name);
      expect(document.activeElement).toBe(board);
    }
    // A focus that is elsewhere stays there.
    await press("Undo");
    await press("Hint");
    button("Hint").focus();
    await press("Close");
    expect(document.activeElement).toBe(button("Hint"));
  });

  const isInvisible = (element: Element) =>
    element.classList.contains("invisible");
  const key = (key: string, init: KeyboardEventInit = {}) =>
    act(async () => {
      find(".zebra-playable")!.dispatchEvent(
        new KeyboardEvent("keydown", { key, bubbles: true, ...init }),
      );
    });
});

describe("the board that the engine gets", () => {
  // A line through the first two cells of a row, and down from the second.
  const grid = new Grid(4);
  const puzzle = puzzleOf(4);
  const lines = [grid.vSide(0, 0), grid.hSide(0, 1)];
  const cross = grid.vSide(2, 2);
  const auto = [grid.vSide(0, 1)];
  const board = { lines, crosses: [cross] };
  const asked = () => requestHint.mock.calls.at(-1)![2];
  const start = { hint: { kind: "solved" } as const, puzzle, board };
  const solution = { n: 4, lines: [...lines, grid.vSide(3, 0)] };

  it("has the automatic crosses, as the player sees them", async () => {
    open({ ...start, solution });
    await press("Hint");
    expect(sides(".zebra-auto")).toEqual(auto);
    expect(asked()).toEqual({
      lines,
      crosses: [...auto, cross].sort((a, b) => a - b),
    });
  });

  it("has only the marks of the player while the switch is off", async () => {
    open({ ...start, solution }, { autoCrosses: false });
    await press("Hint");
    expect(asked()).toEqual(board);
  });

  it("has no automatic cross where the loop runs, which is no mistake of the player", async () => {
    open({ ...start, solution: { n: 4, lines: [lines[0], ...auto] } });
    await press("Hint");
    expect(sides(".zebra-auto")).toEqual(auto);
    expect(asked()).toEqual(board);
  });
});
