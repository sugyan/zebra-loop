// @vitest-environment happy-dom
import { StrictMode, act, type ReactNode } from "react";
import { createRoot, type Root } from "react-dom/client";
import {
  afterEach,
  beforeEach,
  describe,
  expect,
  it,
  onTestFinished,
  vi,
} from "vitest";
import type { Hint } from "../engine/hint";
import type { GenerateResult, ZebraLoopEngine } from "../engine/types";
import { easy8, tutorial6 } from "../fixtures";
import type { Lang } from "../messages";
import type { Difficulty } from "../types";
import { encodePuzzle } from "../utils/encoding";
import type { GameStorage } from "../utils/storage";
import { PuzzleApp, type PuzzleAppProps } from "./PuzzleApp";

// Lets React know that the updates below are wrapped in act().
(
  globalThis as { IS_REACT_ACT_ENVIRONMENT?: boolean }
).IS_REACT_ACT_ENVIRONMENT = true;

/** An engine that answers when the test says so. */
function engineOf() {
  const answers: {
    resolve: (result: GenerateResult) => void;
    reject: (error: unknown) => void;
  }[] = [];
  const asked: Parameters<ZebraLoopEngine["generatePuzzle"]>[] = [];
  const signals: AbortSignal[] = [];
  const generatePuzzle: ZebraLoopEngine["generatePuzzle"] = (
    n,
    seed,
    difficulty,
    options,
  ) => {
    asked.push([n, seed, difficulty]);
    signals.push(options!.signal!);
    return new Promise((resolve, reject) => {
      answers.push({ resolve, reject });
    });
  };
  const engine: ZebraLoopEngine = {
    generatePuzzle,
    requestHint: () => Promise.resolve(null),
    randomSeed: () => 99n,
  };
  return {
    engine,
    /** What it was asked for, a list per puzzle, and the signals it got. */
    asked,
    signals,
    /** Answers the latest request that is open. */
    answer: (result: Partial<GenerateResult> = {}) =>
      act(async () =>
        answers.pop()!.resolve({ ...tutorial6, difficulty: "easy", ...result }),
      ),
    fail: (error: unknown) => act(async () => answers.pop()!.reject(error)),
  };
}

/** A storage in memory, and what it holds. */
function storageOf(entries: Record<string, string> = {}) {
  const items = new Map(Object.entries(entries));
  const storage: GameStorage = {
    getItem: (key) => items.get(key) ?? null,
    setItem: (key, value) => void items.set(key, value),
    removeItem: (key) => void items.delete(key),
  };
  return { items, storage };
}

let container: HTMLDivElement;
let root: Root | null = null;

function render(node: ReactNode) {
  if (!root) {
    container = document.createElement("div");
    document.body.appendChild(container);
    root = createRoot(container);
  }
  act(() => root!.render(node));
}

function unmount() {
  act(() => root?.unmount());
  root = null;
}

afterEach(() => {
  unmount();
  container.remove();
});

const open = (engine: ZebraLoopEngine, props: Partial<PuzzleAppProps> = {}) =>
  render(<PuzzleApp engine={engine} lang="en" {...props} />);

const text = () => container.textContent;
const button = (name: string) =>
  [...container.querySelectorAll("button")].find(
    (b) => (b.getAttribute("aria-label") ?? b.textContent) === name,
  )!;
const press = (name: string) => act(() => button(name).click());
/** The field that a label names. */
function field(label: string) {
  const { htmlFor } = [...container.querySelectorAll("label")].find(
    (l) => l.textContent === label,
  )!;
  return document.getElementById(htmlFor) as
    HTMLInputElement | HTMLSelectElement;
}
/** Fills in a field of the form as a player would. */
function fill(label: string, value: string) {
  const element = field(label);
  const select = element instanceof HTMLSelectElement;
  const prototype = (select ? HTMLSelectElement : HTMLInputElement).prototype;
  // React hears only of values that its own setter did not see.
  Object.getOwnPropertyDescriptor(prototype, "value")!.set!.call(
    element,
    value,
  );
  act(() => {
    element.dispatchEvent(
      new Event(select ? "change" : "input", { bubbles: true }),
    );
  });
}
const form = () => ({
  size: field("Size").value,
  difficulty: field("Difficulty").value,
  seed: field("Seed").value,
});
const boardSize = () =>
  Math.sqrt(container.querySelectorAll(".zebra-player [data-cell]").length);
const alert = () =>
  container.querySelector("[role=alert]")?.textContent ?? null;
/** Taps the side between the first two cells, which sets a cross. */
function markBoard() {
  const svg = container.querySelector(".zebra-player .zebra-board")!;
  const [left, top, width, height] = svg
    .getAttribute("viewBox")!
    .split(" ")
    .map(Number);
  svg.getBoundingClientRect = () => new DOMRect(0, 0, width, height);
  for (const type of ["pointerdown", "pointerup"]) {
    act(() => {
      svg.dispatchEvent(
        new PointerEvent(type, {
          bubbles: true,
          pointerId: 1,
          clientX: 100 - left,
          clientY: 50 - top,
        }),
      );
    });
  }
}

describe("the title", () => {
  it("stands over the form and in the player", async () => {
    const { engine, answer } = engineOf();
    open(engine);
    const titles = () =>
      [...container.querySelectorAll("h1")].map((title) => title.textContent);
    expect(titles()).toEqual(["Zebra Loop"]);
    press("Generate");
    await answer();
    expect(titles()).toEqual(["Zebra Loop"]);
  });

  it("can be left out of both, and nothing else goes with it", async () => {
    const { engine, answer } = engineOf();
    open(engine);
    const withTitle = text();
    open(engine, { showTitle: false });
    expect(container.querySelector("h1")).toBeNull();
    expect(`Zebra Loop${text()}`).toBe(withTitle);
    press("Generate");
    await answer();
    expect(container.querySelector("h1")).toBeNull();
    expect(container.querySelector("header")!.textContent).toBe(
      "Easy?New puzzle",
    );
  });
});

describe("the form", () => {
  it("offers five sizes and the five difficulties, from the easiest puzzle", () => {
    open(engineOf().engine);
    expect(form()).toEqual({ size: "6", difficulty: "easy", seed: "" });
    const options = (label: string) =>
      [...field(label).querySelectorAll("option")].map((o) => o.textContent);
    expect(options("Size")).toEqual(["6×6", "7×7", "8×8", "9×9", "10×10"]);
    expect(options("Difficulty")).toEqual([
      "Easy",
      "Medium",
      "Hard",
      "Expert",
      "Master",
    ]);
    expect(field("Seed").getAttribute("placeholder")).toBe("random");
    expect(text()).not.toContain("Last seed");
  });

  it("needs no submit event, which a sandboxed frame does not send", () => {
    const { engine, asked } = engineOf();
    open(engine);
    const submitted = vi.fn();
    container.addEventListener("submit", submitted);
    press("Generate");
    expect(asked).toHaveLength(1);
    expect(submitted).not.toHaveBeenCalled();
  });

  it("asks the engine with a random seed when none is typed", () => {
    const { engine, asked } = engineOf();
    open(engine);
    press("Generate");
    expect(asked).toEqual([[6, 99n, "easy"]]);
  });

  it.each([6, 7, 8, 9, 10])("brings the size to the engine: %i", (n) => {
    const { engine, asked } = engineOf();
    open(engine);
    fill("Size", String(n));
    press("Generate");
    expect(asked).toEqual([[n, 99n, "easy"]]);
  });

  it.each<Difficulty>(["easy", "medium", "hard", "expert", "master"])(
    "brings the difficulty to the engine: %s",
    (difficulty) => {
      const { engine, asked } = engineOf();
      open(engine);
      fill("Difficulty", difficulty);
      press("Generate");
      expect(asked).toEqual([[6, 99n, difficulty]]);
    },
  );

  it("takes a typed seed, beyond what a number holds, and tells the host", async () => {
    const { engine, asked, answer } = engineOf();
    const onGenerated = vi.fn();
    open(engine, { onGenerated });
    fill("Seed", " 18446744073709551615 ");
    fill("Difficulty", "hard");
    press("Generate");
    expect(asked).toEqual([[6, 18446744073709551615n, "hard"]]);
    expect(onGenerated).not.toHaveBeenCalled();
    await answer({ difficulty: "medium" });
    // What was asked for, so that the same request gives the same puzzle.
    expect(onGenerated.mock.calls).toEqual([
      [6, "18446744073709551615", "hard"],
    ]);
  });

  it.each(["12a", "-1", "1.5", "18446744073709551616"])(
    "refuses the seed %s in plain words, until it is changed",
    (seed) => {
      const { engine, asked } = engineOf();
      open(engine);
      fill("Seed", seed);
      press("Generate");
      expect(asked).toEqual([]);
      expect(alert()).toBe(
        "A seed is a whole number from 0 to 18446744073709551615. Leave the field empty for a random one.",
      );
      expect(field("Seed").getAttribute("aria-invalid")).toBe("true");
      const described = field("Seed").getAttribute("aria-describedby")!;
      expect(document.getElementById(described)!.textContent).toBe(alert());
      fill("Seed", "12");
      expect(alert()).toBeNull();
      expect(field("Seed").getAttribute("aria-invalid")).toBe("false");
      press("Generate");
      expect(asked).toEqual([[6, 12n, "easy"]]);
    },
  );
});

describe("while the engine works", () => {
  it("the button says so and takes no second request", async () => {
    const { engine, asked, answer } = engineOf();
    open(engine);
    press("Generate");
    expect(button("Generating…").disabled).toBe(true);
    act(() => {
      container
        .querySelector("form")!
        .dispatchEvent(
          new Event("submit", { bubbles: true, cancelable: true }),
        );
    });
    expect(asked).toHaveLength(1);
    await answer();
    expect(boardSize()).toBe(6);
  });

  it("an answer after the app is gone reaches nobody", async () => {
    const { engine, answer } = engineOf();
    const onGenerated = vi.fn();
    open(engine, { onGenerated });
    press("Generate");
    unmount();
    await answer();
    expect(onGenerated).not.toHaveBeenCalled();
  });
});

describe("a puzzle that is long in the making", () => {
  beforeEach(() => {
    vi.useFakeTimers();
    onTestFinished(() => void vi.useRealTimers());
  });
  const wait = (ms: number) => act(() => vi.advanceTimersByTime(ms));

  it("can be cancelled after a second, and not before", async () => {
    const { engine, signals, answer } = engineOf();
    open(engine);
    press("Generate");
    wait(999);
    expect(button("Cancel")).toBeUndefined();
    expect(button("Generating…").disabled).toBe(true);
    wait(1);
    expect(button("Cancel").disabled).toBe(false);
    // It stands in the place of the button that waits, and a line says why.
    expect(button("Generating…")).toBeUndefined();
    expect(container.querySelectorAll("form button")).toHaveLength(1);
    expect(container.querySelector("[role=status]")!.textContent).toBe(
      "Generating…",
    );
    await answer();
    expect(boardSize()).toBe(6);
    expect(signals[0].aborted).toBe(false);
    // The next one begins its own second.
    press("New puzzle");
    press("Generate");
    expect(button("Cancel")).toBeUndefined();
    wait(1000);
    expect(button("Cancel")).toBeDefined();
  });

  it("gives the form back as it was, and Generate works at once", async () => {
    const { engine, asked, signals, answer } = engineOf();
    const onGenerated = vi.fn();
    const onCleared = vi.fn();
    open(engine, { onGenerated, onCleared });
    fill("Seed", "5");
    press("Generate");
    await answer();
    press("New puzzle");
    onGenerated.mockClear();
    onCleared.mockClear();
    fill("Size", "10");
    fill("Difficulty", "master");
    fill("Seed", "7");
    const before = container.innerHTML;
    press("Generate");
    wait(1000);
    expect(signals[1].aborted).toBe(false);
    press("Cancel");
    expect(signals[1].aborted).toBe(true);
    // The seed of the puzzle before included: that of this one was never used.
    expect(container.innerHTML).toBe(before);
    expect(text()).toContain("Last seed: 5");
    expect(document.activeElement).toBe(button("Generate"));
    press("Generate");
    expect(signals[2].aborted).toBe(false);
    expect(asked.slice(1)).toEqual([
      [10, 7n, "master"],
      [10, 7n, "master"],
    ]);
    expect(onGenerated).not.toHaveBeenCalled();
    expect(onCleared).not.toHaveBeenCalled();
    await answer({ ...easy8 });
    expect(boardSize()).toBe(8);
    expect(onGenerated).toHaveBeenCalledTimes(1);
  });

  it.each(["an answer", "the error of the abort"])(
    "drops %s that still comes after Cancel",
    async (kind) => {
      const { engine, answer, fail } = engineOf();
      const onGenerated = vi.fn();
      open(engine, { onGenerated });
      press("Generate");
      wait(1000);
      press("Cancel");
      const before = container.innerHTML;
      if (kind === "an answer") await answer();
      else await fail(new DOMException("aborted", "AbortError"));
      expect(container.innerHTML).toBe(before);
      expect(alert()).toBeNull();
      expect(onGenerated).not.toHaveBeenCalled();
    },
  );

  it("can be cancelled when it is the initial request, and Enter sends nothing", () => {
    const { engine, asked, signals } = engineOf();
    open(engine, { initialRequest: { n: 8, seed: 7n, difficulty: "hard" } });
    wait(1000);
    const event = new Event("submit", { bubbles: true, cancelable: true });
    act(() => void container.querySelector("form")!.dispatchEvent(event));
    // Without this the browser would load the page anew.
    expect(event.defaultPrevented).toBe(true);
    expect(asked).toHaveLength(1);
    press("Cancel");
    expect(signals[0].aborted).toBe(true);
    expect(form()).toEqual({ size: "8", difficulty: "hard", seed: "7" });
    expect(alert()).toBeNull();
  });

  it("is given up when the app goes away, and only then", async () => {
    const { engine, signals, answer } = engineOf();
    open(engine);
    press("Generate");
    await answer();
    unmount();
    expect(signals[0].aborted).toBe(false);
    open(engine);
    press("Generate");
    unmount();
    expect(signals[1].aborted).toBe(true);
    expect(vi.getTimerCount()).toBe(0);
  });
});

describe("an engine that fails", () => {
  it("is reported in plain words, with its own under them, and can be asked again", async () => {
    const { engine, asked, answer, fail } = engineOf();
    const onGenerated = vi.fn();
    open(engine, { onGenerated });
    press("Generate");
    await fail(new Error("no puzzle in 500 attempts"));
    expect(alert()).toBe(
      "The puzzle could not be generated. Try again, or reload the page.",
    );
    expect(text()).toContain("no puzzle in 500 attempts");
    // The seed that was drawn can be reported or tried again.
    expect(text()).toContain("Last seed: 99");
    expect(button("Generate").disabled).toBe(false);
    expect(onGenerated).not.toHaveBeenCalled();
    press("Generate");
    expect(alert()).toBeNull();
    await answer();
    expect(asked).toHaveLength(2);
    expect(boardSize()).toBe(6);
  });

  it("may throw what is no error, or throw instead of rejecting", async () => {
    const { engine, fail } = engineOf();
    open(engine);
    press("Generate");
    await fail("offline");
    expect(text()).toContain("offline");
    const generatePuzzle = () => {
      throw new Error("not ready");
    };
    open({ ...engine, generatePuzzle });
    await act(async () => button("Generate").click());
    expect(text()).toContain("not ready");
  });
});

describe("an engine that has no random seed", () => {
  it("is reported like one that fails, and a typed seed still works", async () => {
    const { engine, asked, answer } = engineOf();
    const randomSeed = () => {
      throw new Error("no randomness");
    };
    open({ ...engine, randomSeed });
    fill("Seed", "x");
    press("Generate");
    fill("Seed", "");
    press("Generate");
    expect(asked).toEqual([]);
    expect(alert()).toMatch(/^The puzzle could not be generated/);
    expect(text()).toContain("no randomness");
    expect(text()).not.toContain("Last seed");
    expect(button("Generate").disabled).toBe(false);
    fill("Seed", "3");
    press("Generate");
    expect(alert()).toBeNull();
    await answer();
    expect(asked).toEqual([[6, 3n, "easy"]]);
    expect(boardSize()).toBe(6);
  });
});

describe("the focus", () => {
  const focused = () => document.activeElement;
  const board = () => container.querySelector(".zebra-playable");
  const undoByKey = () =>
    act(() => {
      focused()!.dispatchEvent(
        new KeyboardEvent("keydown", {
          key: "z",
          ctrlKey: true,
          bubbles: true,
        }),
      );
    });

  it("goes to the board with the puzzle, where the keys work, and back to the form", async () => {
    const { engine, answer } = engineOf();
    open(engine);
    expect(focused()).toBe(document.body);
    act(() => field("Seed").focus());
    const focus = vi.spyOn(SVGElement.prototype, "focus");
    onTestFinished(() => focus.mockRestore());
    press("Generate");
    await answer();
    expect(focused()).toBe(board());
    expect(focus.mock.calls).toEqual([[{ preventScroll: true }]]);
    markBoard();
    undoByKey();
    expect(container.querySelectorAll(".zebra-cross")).toHaveLength(0);
    press("New puzzle");
    expect(focused()).toBe(field("Size"));
  });

  it("goes to the board of an initial request too", async () => {
    const { engine, answer } = engineOf();
    open(engine, { initialRequest: { n: 6, seed: 7n } });
    await answer();
    expect(focused()).toBe(board());
    // Without a ring, as nobody has used a key.
    expect(board()!.hasAttribute("data-quiet")).toBe(true);
    press("New puzzle");
    press("Generate");
    await answer();
    expect(focused()).toBe(board());
    expect(board()!.hasAttribute("data-quiet")).toBe(false);
  });

  it("waits until How to play is closed", async () => {
    const { engine, answer } = engineOf();
    open(engine);
    press("Generate");
    press("How to play");
    await answer();
    expect(container.querySelector("dialog")!.contains(focused())).toBe(true);
    press("Close");
    expect(focused()).toBe(board());
  });

  it("stays with what has it outside of the app, and where it is after a failure", async () => {
    const outside = document.createElement("input");
    document.body.append(outside);
    onTestFinished(() => outside.remove());
    const { engine, answer, fail } = engineOf();
    open(engine);
    press("Generate");
    outside.focus();
    await answer();
    expect(focused()).toBe(outside);
    press("New puzzle");
    expect(focused()).toBe(outside);
    act(() => field("Seed").focus());
    press("Generate");
    await fail(new Error("no"));
    expect(focused()).toBe(field("Seed"));
  });
});

describe("a generated puzzle", () => {
  it("comes with the difficulty that it has, not the one asked for, and its seed", async () => {
    const { engine, answer } = engineOf();
    open(engine);
    fill("Difficulty", "expert");
    press("Generate");
    await answer({ ...easy8, difficulty: "medium" });
    expect(boardSize()).toBe(8);
    const header = container.querySelector("[data-slot=header]")!;
    expect(header.textContent).toBe("Zebra LoopMedium?New puzzle");
    expect(container.querySelector("[data-slot=footer]")!.textContent).toBe(
      "Seed: 99",
    );
  });

  it.each<[Lang, string]>([
    ["en", "No master puzzle was found for this seed; this one is hard."],
    [
      "ja",
      "このシードでは「マスター」の問題が見つかりませんでした。この問題は「むずかしい」です。",
    ],
  ])(
    "says that it is not of the difficulty asked for, until it is left: %s",
    async (lang, note) => {
      const { engine, answer } = engineOf();
      open(engine, {
        lang,
        initialRequest: { n: 6, seed: 7n, difficulty: "master" },
      });
      await answer({ exact: false, difficulty: "hard" });
      const notes = () =>
        [...container.querySelectorAll("[data-slot=notice] [role=status]")].map(
          (element) => element.textContent,
        );
      expect(notes()).toEqual([note]);
      const header = container.querySelector("[data-slot=header]")!;
      expect(header.textContent).toContain(
        lang === "en" ? "Hard" : "むずかしい",
      );
      markBoard();
      press(lang === "en" ? "Check" : "チェック");
      expect(notes()).toEqual([note]);
      press(lang === "en" ? "Undo" : "元に戻す");
      press(lang === "en" ? "New puzzle" : "新しい問題");
      expect(notes()).toEqual([]);
      // The next one is what it should be.
      press(lang === "en" ? "Generate" : "問題を作る");
      await answer({ exact: true, difficulty: "master" });
      expect(notes()).toEqual([]);
    },
  );

  it.each([
    ["says nothing of it", { difficulty: "hard" }, "master"],
    ["says that it is exact", { exact: true, difficulty: "hard" }, "master"],
    ["was asked for any", { exact: false, difficulty: "hard" }, undefined],
  ] as const)(
    "has no note about the difficulty if the engine %s",
    async (_, result, difficulty) => {
      const { engine, answer } = engineOf();
      open(engine, { initialRequest: { n: 6, seed: 7n, difficulty } });
      await answer(result);
      expect(boardSize()).toBe(6);
      expect(text()).not.toContain("was found for this seed");
    },
  );

  it("is left for a form that asks for a new one, and the host is told", async () => {
    const { engine, asked, answer } = engineOf();
    const onCleared = vi.fn();
    open(engine, { onCleared });
    fill("Size", "10");
    fill("Seed", "5");
    press("Generate");
    await answer();
    expect(onCleared).not.toHaveBeenCalled();
    press("New puzzle");
    expect(onCleared).toHaveBeenCalledTimes(1);
    expect(form()).toEqual({ size: "10", difficulty: "easy", seed: "" });
    expect(text()).toContain("Last seed: 5");
    press("Generate");
    expect(asked[1]).toEqual([10, 99n, "easy"]);
  });

  it("is not left before the player agrees to lose the marks", async () => {
    const { engine, answer } = engineOf();
    const onCleared = vi.fn();
    open(engine, { onCleared });
    press("Generate");
    await answer();
    markBoard();
    expect(container.querySelectorAll(".zebra-cross")).toHaveLength(1);
    press("New puzzle");
    const inDialog = (name: string) =>
      [...container.querySelectorAll<HTMLElement>("dialog button")].find(
        (b) => b.textContent === name,
      )!;
    act(() => inDialog("Cancel").click());
    expect([boardSize(), onCleared.mock.calls.length]).toEqual([6, 0]);
    press("New puzzle");
    act(() => inDialog("New puzzle").click());
    expect([boardSize(), onCleared.mock.calls.length]).toEqual([0, 1]);
  });

  it("has the switch for the automatic crosses as it was for the one before", async () => {
    const { engine, answer } = engineOf();
    open(engine);
    press("Generate");
    await answer();
    const toggle = () =>
      container.querySelector<HTMLInputElement>("[role=switch]")!;
    expect(toggle().checked).toBe(true);
    act(() => toggle().click());
    expect(toggle().checked).toBe(false);
    press("New puzzle");
    press("Generate");
    await answer({ ...easy8 });
    expect(toggle().checked).toBe(false);
    act(() => toggle().click());
    press("New puzzle");
    press("Generate");
    await answer();
    expect(toggle().checked).toBe(true);
  });

  it("stays as it is when the language changes", async () => {
    const { engine, asked, answer } = engineOf();
    open(engine);
    press("Generate");
    await answer();
    markBoard();
    open(engine, { lang: "ja" });
    expect(container.querySelectorAll(".zebra-cross")).toHaveLength(1);
    expect(text()).toContain("シード：99");
    expect(container.querySelector("[data-slot=header]")!.textContent).toBe(
      "Zebra Loopやさしい?新しい問題",
    );
    expect(asked).toHaveLength(1);
  });

  it("tells the host when it is solved, also a second time", async () => {
    const onComplete = vi.fn();
    const { engine, answer } = engineOf();
    // All but the line to the right of the first cell, where the cursor starts.
    const lines = tutorial6.solution.lines.filter((side) => side !== 0);
    expect(lines).toHaveLength(tutorial6.solution.lines.length - 1);
    const { storage } = storageOf({
      [`zebra-loop:board:${encodePuzzle(tutorial6.puzzle)}`]: JSON.stringify({
        lines,
        crosses: [],
      }),
    });
    open(engine, { initialRequest: { n: 6, seed: 5n }, storage, onComplete });
    await answer();
    expect(onComplete).not.toHaveBeenCalled();
    const draw = () =>
      act(() => {
        container.querySelector(".zebra-playable")!.dispatchEvent(
          new KeyboardEvent("keydown", {
            key: "ArrowRight",
            shiftKey: true,
            bubbles: true,
          }),
        );
      });
    draw();
    expect(text()).toContain("Solved!");
    expect(onComplete).toHaveBeenCalledTimes(1);
    press("Undo");
    press("Redo");
    expect(onComplete).toHaveBeenCalledTimes(2);
  });

  it("stands even if the host fails to record it", async () => {
    const reported = vi.fn();
    vi.stubGlobal("reportError", reported);
    onTestFinished(() => {
      vi.unstubAllGlobals();
    });
    const { engine, answer } = engineOf();
    const onGenerated = () => {
      throw new Error("host");
    };
    open(engine, { onGenerated });
    press("Generate");
    await answer();
    expect(boardSize()).toBe(6);
    expect(reported).toHaveBeenCalledTimes(1);
  });
});

describe("the next puzzle", () => {
  beforeEach(() => {
    vi.useFakeTimers();
    onTestFinished(() => void vi.useRealTimers());
  });
  const wait = (ms: number) => act(() => vi.advanceTimersByTime(ms));
  const solved = () => container.querySelector("[data-solved]") !== null;
  /** Opens the app with a puzzle that is solved. */
  async function openSolved(
    props: Partial<PuzzleAppProps> = {},
    result: Partial<GenerateResult> = { difficulty: "hard" },
  ) {
    const made = engineOf();
    const { items, storage } = storageOf({
      [`zebra-loop:board:${encodePuzzle(tutorial6.puzzle)}`]: JSON.stringify({
        lines: tutorial6.solution.lines,
        crosses: [],
      }),
    });
    const initialRequest = { n: 6, seed: 5n };
    open(made.engine, { storage, initialRequest, ...props });
    await made.answer(result);
    expect(solved()).toBe(true);
    return { ...made, items };
  }

  it("asks again for the difficulty that the one before has missed", async () => {
    const initialRequest = { n: 6, seed: 5n, difficulty: "master" } as const;
    const missed = { difficulty: "hard", exact: false } as const;
    const { asked } = await openSolved({ initialRequest }, missed);
    press("Next puzzle");
    expect(asked[1]).toEqual([6, 99n, "master"]);
  });

  it("has the size and the difficulty of the one before, and a new seed", async () => {
    const onGenerated = vi.fn();
    const onCleared = vi.fn();
    const { asked, answer, items } = await openSolved({
      onGenerated,
      onCleared,
    });
    press("Next puzzle");
    expect(asked[1]).toEqual([6, 99n, "hard"]);
    // The solved one stays until it is there, and says that it is on its way.
    expect(solved()).toBe(true);
    expect(button("Generating…").getAttribute("aria-busy")).toBe("true");
    press("Generating…");
    expect(asked).toHaveLength(2);
    // The engine may make the same puzzle again. It starts clean all the same.
    await answer({ difficulty: "hard" });
    expect(boardSize()).toBe(6);
    expect(solved()).toBe(false);
    expect(container.querySelectorAll(".zebra-segment")).toHaveLength(0);
    expect(items.size).toBe(0);
    expect(text()).toContain("Seed: 99");
    expect(document.activeElement).toBe(
      container.querySelector(".zebra-playable"),
    );
    expect(onGenerated.mock.calls).toEqual([[6, "99", "hard"]]);
    expect(onCleared).not.toHaveBeenCalled();
    // The form follows.
    press("New puzzle");
    expect(form()).toEqual({ size: "6", difficulty: "hard", seed: "" });
  });

  it("leaves the screen to the form when it takes long, with Cancel", async () => {
    const onGenerated = vi.fn();
    const onCleared = vi.fn();
    const { signals, answer, items } = await openSolved({
      onGenerated,
      onCleared,
    });
    press("Next puzzle");
    wait(999);
    expect(solved()).toBe(true);
    wait(1);
    expect(boardSize()).toBe(0);
    expect(button("Cancel")).toBeDefined();
    expect(items.size).toBe(0);
    expect(onCleared).toHaveBeenCalledTimes(1);
    press("Cancel");
    expect(signals[1].aborted).toBe(true);
    expect(form()).toEqual({ size: "6", difficulty: "hard", seed: "" });
    press("Generate");
    wait(1000);
    await answer({ ...easy8 });
    expect(boardSize()).toBe(8);
    expect(onGenerated.mock.calls).toEqual([[6, "99", "hard"]]);
    expect(onCleared).toHaveBeenCalledTimes(1);
  });

  it("comes also when it takes long", async () => {
    const { answer } = await openSolved();
    press("Next puzzle");
    wait(1000);
    await answer({ ...easy8 });
    expect(boardSize()).toBe(8);
  });

  it("is reported in the form when it fails", async () => {
    const onCleared = vi.fn();
    const { fail } = await openSolved({ onCleared });
    press("Next puzzle");
    await fail(new Error("no memory"));
    expect(boardSize()).toBe(0);
    expect(alert()).toMatch(/^The puzzle could not be generated/);
    expect(text()).toContain("no memory");
    expect(text()).toContain("Last seed: 99");
    expect(onCleared).toHaveBeenCalledTimes(1);
    expect(button("Generate").disabled).toBe(false);
    unmount();

    const again = await openSolved({ onCleared });
    again.engine.randomSeed = () => {
      throw new Error("no luck");
    };
    press("Next puzzle");
    expect(boardSize()).toBe(0);
    expect(alert()).toMatch(/^The puzzle could not be generated/);
    expect(text()).toContain("no luck");
  });

  it("is given up for the form", async () => {
    const { signals, answer } = await openSolved();
    press("Next puzzle");
    press("New puzzle");
    expect(signals[1].aborted).toBe(true);
    expect(button("Generate").disabled).toBe(false);
    await answer();
    expect(boardSize()).toBe(0);
  });
});

describe("initialRequest", () => {
  const request = { n: 8, seed: 7n, difficulty: "hard" } as const;

  it("is generated right away, without a word to the host", async () => {
    const { engine, asked, answer } = engineOf();
    const onGenerated = vi.fn();
    open(engine, { onGenerated, initialRequest: request });
    expect(asked).toEqual([[8, 7n, "hard"]]);
    expect(button("Generating…").disabled).toBe(true);
    expect(form()).toEqual({ size: "8", difficulty: "hard", seed: "7" });
    await answer({ ...easy8 });
    expect(boardSize()).toBe(8);
    expect(text()).toContain("Seed: 7");
    expect(onGenerated).not.toHaveBeenCalled();
    // The next one comes from the form.
    press("New puzzle");
    press("Generate");
    await answer();
    expect(onGenerated.mock.calls).toEqual([[8, "99", "hard"]]);
  });

  it("is read once", async () => {
    const { engine, asked, answer } = engineOf();
    open(engine, { initialRequest: request });
    open(engine, { initialRequest: { ...request } });
    await answer();
    open(engine, { initialRequest: { n: 10, seed: 8n } });
    expect(asked).toHaveLength(1);
    press("New puzzle");
    expect(boardSize()).toBe(0);
    expect(asked).toHaveLength(1);
  });

  it("may leave the difficulty open, and be of a size the form has not", () => {
    const { engine, asked } = engineOf();
    open(engine, { initialRequest: { n: 12, seed: 7n } });
    expect(asked).toEqual([[12, 7n, undefined]]);
    expect(form()).toEqual({ size: "6", difficulty: "easy", seed: "7" });
  });

  it("gives the form with its values when the engine fails", async () => {
    const { engine, fail } = engineOf();
    open(engine, { initialRequest: request });
    await fail(new Error("no"));
    expect(alert()).toMatch(/^The puzzle could not be generated/);
    expect(form()).toEqual({ size: "8", difficulty: "hard", seed: "7" });
  });

  it("gives one puzzle under StrictMode", async () => {
    const { engine, answer } = engineOf();
    render(
      <StrictMode>
        <PuzzleApp engine={engine} lang="en" initialRequest={request} />
      </StrictMode>,
    );
    await answer({ ...easy8 });
    expect(boardSize()).toBe(8);
    markBoard();
    // The answer to the request of the first mount changes nothing.
    await answer();
    expect(boardSize()).toBe(8);
    expect(container.querySelectorAll(".zebra-cross")).toHaveLength(1);
  });
});

describe("initialForm", () => {
  it("fills the form with what it has, and generates nothing", () => {
    const { engine, asked } = engineOf();
    open(engine, { initialForm: { n: 10, difficulty: "hard" } });
    expect(form()).toEqual({ size: "10", difficulty: "hard", seed: "" });
    unmount();
    open(engine, { initialForm: { n: 5, seed: 0n } });
    expect(form()).toEqual({ size: "6", difficulty: "easy", seed: "0" });
    expect(text()).not.toContain("Last seed");
    expect(asked).toEqual([]);
    press("Generate");
    expect(asked).toEqual([[6, 0n, "easy"]]);
  });

  it("is not read beside an initial request", () => {
    open(engineOf().engine, {
      initialRequest: { n: 8, seed: 7n },
      initialForm: { n: 10, seed: 8n, difficulty: "hard" },
    });
    expect(form()).toEqual({ size: "8", difficulty: "easy", seed: "7" });
  });
});

describe("the storage", () => {
  const KEY = `zebra-loop:board:${encodePuzzle(tutorial6.puzzle)}`;
  const request = { n: 6, seed: 1n };

  /** A storage in memory, which can be looked into. */
  /** Opens the app anew, as a reload does, with the puzzle on the screen. */
  async function reload(
    storage: GameStorage | undefined,
    result: Partial<GenerateResult> = {},
  ) {
    unmount();
    container?.remove();
    const { engine, answer } = engineOf();
    open(engine, { storage, initialRequest: request });
    await answer(result);
  }
  const marks = () =>
    container.querySelectorAll(".zebra-segment, .zebra-cross:not(.zebra-auto)")
      .length;
  /** Presses keys on the board; `+` stands for Shift. */
  const keys = (...names: string[]) => {
    for (const name of names) {
      const init = { key: name.replace("+", ""), shiftKey: name[0] === "+" };
      act(() => {
        container
          .querySelector(".zebra-playable")!
          .dispatchEvent(
            new KeyboardEvent("keydown", { bubbles: true, ...init }),
          );
      });
    }
  };
  const answerQuestion = () =>
    act(() =>
      [...container.querySelectorAll("dialog button")]
        .at(-1)!
        .dispatchEvent(new MouseEvent("click", { bubbles: true })),
    );

  it("brings the marks back after a reload, and only the marks", async () => {
    const { items, storage } = storageOf();
    await reload(storage);
    expect(items.size).toBe(0);
    keys("+ArrowRight", "x", "ArrowRight");
    press("Check");
    expect([...items]).toEqual([[KEY, '{"lines":[0],"crosses":[1]}']]);
    await reload(storage);
    expect(marks()).toBe(2);
    expect(button("Undo").disabled).toBe(true);
    expect(text()).not.toContain("Used");
    // Each change is kept, also one of Undo.
    keys("x", "ArrowRight");
    press("Undo");
    keys("ArrowRight", "+ArrowDown");
    expect(items.get(KEY)).toBe('{"lines":[0,31],"crosses":[1]}');
    // A request from the form finds the marks of an equal puzzle too.
    unmount();
    const { engine, answer } = engineOf();
    open(engine, { storage });
    press("Generate");
    await answer(structuredClone({ puzzle: tutorial6.puzzle }));
    expect(marks()).toBe(3);
  });

  it("holds nothing for a board that is empty again", async () => {
    const { items, storage } = storageOf();
    await reload(storage);
    markBoard();
    expect(items.size).toBe(1);
    press("Undo");
    expect(items.size).toBe(0);
    press("Redo");
    expect(items.size).toBe(1);
    press("Reset");
    answerQuestion();
    expect(items.size).toBe(0);
    await reload(storage);
    expect(marks()).toBe(0);
  });

  it("starts clean after a puzzle was left, though the next is the same", async () => {
    const { items, storage } = storageOf();
    const { engine, answer } = engineOf();
    open(engine, { storage, initialRequest: request });
    await answer();
    markBoard();
    press("New puzzle");
    expect(items.size).toBe(1);
    answerQuestion();
    expect(items.size).toBe(0);
    press("Generate");
    await answer();
    expect(marks()).toBe(0);
  });

  it("keeps the marks of each puzzle apart", async () => {
    const { items, storage } = storageOf();
    await reload(storage);
    markBoard();
    // The same board with one clue less is another puzzle.
    const { puzzle } = tutorial6;
    const other = { ...puzzle, walls: [] };
    await reload(storage, { puzzle: other });
    expect(marks()).toBe(0);
    keys("+ArrowRight", "+ArrowRight");
    expect(items.size).toBe(2);
    await reload(storage);
    expect(marks()).toBe(1);
    await reload(storage, { puzzle: other });
    expect(marks()).toBe(2);
  });

  it("brings back a completed puzzle as completed", async () => {
    const { lines } = tutorial6.solution;
    const { storage } = storageOf({
      [KEY]: JSON.stringify({ lines, crosses: [] }),
    });
    await reload(storage);
    expect(text()).toContain("Solved!");
  });

  it("keeps the switch for the automatic crosses while it is off", async () => {
    const { items, storage } = storageOf();
    const turned = () =>
      container.querySelector<HTMLInputElement>("[role=switch]")!;
    await reload(storage);
    expect(turned().checked).toBe(true);
    act(() => turned().click());
    expect([...items]).toEqual([["zebra-loop:auto-crosses", "off"]]);
    await reload(storage);
    expect(turned().checked).toBe(false);
    act(() => turned().click());
    expect(items.size).toBe(0);
  });

  it.each([
    "",
    "{",
    "null",
    "7",
    '"lines"',
    "[1,2]",
    '{"lines":"0","crosses":{}}',
    '{"lines":[39,-1,1000,null]}',
  ])("with garbage in it is one without the game: %j", async (garbage) => {
    const { items, storage } = storageOf({
      [KEY]: garbage,
      "zebra-loop:auto-crosses": garbage,
    });
    await reload(storage);
    expect([boardSize(), marks(), alert()]).toEqual([6, 0, null]);
    expect(
      container.querySelector<HTMLInputElement>("[role=switch]")!.checked,
    ).toBe(true);
    markBoard();
    expect(items.get(KEY)).toBe('{"lines":[],"crosses":[0]}');
  });

  it.each(["getItem", "setItem", "removeItem"] as const)(
    "that throws at %s does not stop the game",
    async (method) => {
      const { storage } = storageOf();
      const reported = vi.fn();
      vi.stubGlobal("reportError", reported);
      onTestFinished(() => {
        vi.unstubAllGlobals();
      });
      const broken = vi.fn(() => {
        throw new DOMException("no", "QuotaExceededError");
      });
      const { engine, answer } = engineOf();
      open(engine, {
        storage: { ...storage, [method]: broken },
        initialRequest: request,
      });
      await answer();
      markBoard();
      expect(marks()).toBe(1);
      act(() =>
        container.querySelector<HTMLInputElement>("[role=switch]")!.click(),
      );
      press("Undo");
      expect(marks()).toBe(0);
      markBoard();
      press("New puzzle");
      answerQuestion();
      expect(form().size).toBe("6");
      expect(broken).toHaveBeenCalled();
      expect(reported).not.toHaveBeenCalled();
      expect(alert()).toBeNull();
    },
  );

  it("that is full does not bring an older board back", async () => {
    const { items, storage } = storageOf();
    const setItem = vi.fn(storage.setItem);
    await reload({ ...storage, setItem });
    keys("+ArrowRight");
    expect(items.get(KEY)).toBe('{"lines":[0],"crosses":[]}');
    setItem.mockImplementationOnce(() => {
      throw new DOMException("full", "QuotaExceededError");
    });
    keys("+ArrowRight");
    expect(marks()).toBe(2);
    expect(items.size).toBe(0);
    await reload(storage);
    expect(marks()).toBe(0);
    // Once there is room again, the next change is kept.
    keys("+ArrowRight");
    expect(items.size).toBe(1);
  });

  it("is none unless the host gives one", async () => {
    const used = vi.spyOn(Storage.prototype, "setItem");
    onTestFinished(() => used.mockRestore());
    await reload(undefined);
    markBoard();
    expect(used).not.toHaveBeenCalled();
    await reload(undefined);
    expect(marks()).toBe(0);
  });

  it("works with that of the browser", async () => {
    onTestFinished(() => sessionStorage.clear());
    await reload(sessionStorage);
    markBoard();
    expect(sessionStorage.length).toBe(1);
    await reload(sessionStorage);
    expect(marks()).toBe(1);
  });
});

describe("How to play", () => {
  const window = () => container.querySelector("dialog[open] h2")?.textContent;

  it("opens from the form and from the player, and closes", async () => {
    const { engine, answer } = engineOf();
    open(engine);
    press("How to play");
    expect(window()).toBe("How to play");
    press("Close");
    expect(window()).toBeUndefined();
    press("Generate");
    await answer();
    markBoard();
    press("How to play");
    expect(window()).toBe("How to play");
    press("Got it");
    expect(window()).toBeUndefined();
    expect(container.querySelectorAll(".zebra-cross")).toHaveLength(1);
  });

  it("opens at the technique of an open hint, and leaves the hint as it is", async () => {
    const { engine, answer } = engineOf();
    const { n } = tutorial6.puzzle;
    // The corner in the upper left.
    const hint: Hint = {
      kind: "step",
      technique: "two-open-sides",
      reason: { kind: "two-open-sides", cell: 0 },
      marks: [
        [0, "line"],
        [n * (n - 1), "line"],
      ],
    };
    open({ ...engine, requestHint: () => Promise.resolve(hint) });
    press("Generate");
    await answer();
    await act(async () => press("Hint"));
    press("Show why");
    const panel = () => container.querySelector("[data-slot=hint]")?.outerHTML;
    const before = panel();
    expect(before).toContain('data-stage="whole"');
    const scrolled = vi.spyOn(Element.prototype, "scrollBy");
    onTestFinished(() => scrolled.mockRestore());
    for (const name of ["About “Two open sides”", "How to play"]) {
      press(name);
      expect(window()).toBe("How to play");
      expect(scrolled).toHaveBeenCalledTimes(1);
      scrolled.mockClear();
      press("Got it");
      expect(window()).toBeUndefined();
      expect(panel()).toBe(before);
    }
  });
});

describe("the language", () => {
  it.each<[Lang, string[]]>([
    [
      "en",
      ["Size", "Difficulty", "Seed", "How to play", "Generate", "Generating…"],
    ],
    ["ja", ["サイズ", "難易度", "シード", "遊び方", "問題を作る", "作成中…"]],
  ])("holds for the form: %s", async (lang, names) => {
    const { engine, fail } = engineOf();
    open(engine, { lang });
    expect(container.querySelector(".zebra-app")!.getAttribute("lang")).toBe(
      lang,
    );
    const generate = names[4];
    for (const name of names.slice(0, 5)) expect(text()).toContain(name);
    press(generate);
    expect(text()).toContain(names[5]);
    await fail(new Error("x"));
    press(names[3]);
    expect(container.querySelector("dialog")!.lang).toBe(lang);
  });

  it("changes what is on the screen already, an error too", async () => {
    const { engine, fail } = engineOf();
    open(engine);
    press("Generate");
    await fail(new Error("x"));
    open(engine, { lang: "ja" });
    expect(alert()).toBe(
      "問題を作れませんでした。もう一度試すか、ページを読み込み直してください。",
    );
  });

  it("is that of the browser unless the host sets one", () => {
    const language = vi.spyOn(navigator, "language", "get");
    onTestFinished(() => language.mockRestore());
    language.mockReturnValue("ja");
    open(engineOf().engine, { lang: undefined });
    expect(text()).toContain("問題を作る");
  });
});
