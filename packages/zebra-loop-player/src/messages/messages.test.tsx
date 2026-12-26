// @vitest-environment happy-dom
import { act, type ReactNode } from "react";
import { createRoot, type Root } from "react-dom/client";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { HINT_SETTLE_MS } from "../components/HintPanel";
import { WIRE_HINTS } from "../engine/wire.generated";
import { tutorial6 } from "../fixtures";
// From the entry of the package, as a host that has texts of its own.
import {
  HowToPlayModal,
  Player,
  PuzzleApp,
  defaultMessages,
  type Messages,
  type PlayerProps,
  type Solution,
  type ZebraLoopEngine,
} from "../index";
import { WIRE } from "../test-boards";

// Lets React know that the updates below are wrapped in act().
(
  globalThis as { IS_REACT_ACT_ENVIRONMENT?: boolean }
).IS_REACT_ACT_ENVIRONMENT = true;

function mark(value: unknown): unknown {
  if (typeof value === "function") {
    return (...facts: unknown[]) => mark(value(...facts));
  }
  if (Array.isArray(value)) return value.map(mark);
  if (typeof value === "object" && value !== null) {
    return Object.fromEntries(
      Object.entries(value).map(([key, text]) => [key, mark(text)]),
    );
  }
  return `⟦${value}⟧`;
}

/**
 * The English messages, each between two marks, as those of a host. A word on
 * the screen without the marks is one that no host can change.
 */
const marked = mark(defaultMessages) as Messages;

/** A step with the board that it is for, from the golden file of the hints. */
const index = WIRE.findIndex(
  ({ hint }) => hint.kind === "step" && hint.technique === "line-count",
);
const { puzzle, board, hint } = WIRE[index];
const solution = structuredClone(
  WIRE_HINTS[index].arguments.solution,
) as unknown as Solution;

const engine: ZebraLoopEngine = {
  generatePuzzle: () => Promise.resolve({ ...tutorial6, difficulty: "hard" }),
  requestHint: () => Promise.resolve(hint),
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
const NAMES = ["aria-label", "placeholder", "title", "alt"];

/** Expects a text on the screen, and no word that is not a message. */
function expectOnly(shown: string) {
  expect(container.textContent).toContain(shown);
  const texts = [
    container.textContent,
    ...NAMES.flatMap((name) =>
      Array.from(container.querySelectorAll(`[${name}]`), (element) =>
        element.getAttribute(name),
      ),
    ),
  ];
  const words = texts.flatMap((text) => {
    // A sentence can have the name of a place in it, which is a message too.
    let rest = text ?? "";
    while (/⟦[^⟦⟧]*⟧/.test(rest)) rest = rest.replace(/⟦[^⟦⟧]*⟧/g, " ");
    return rest.match(/\p{L}+/gu) ?? [];
  });
  expect(words).toEqual([]);
}

async function press(name: string) {
  await act(async () => vi.advanceTimersByTime(HINT_SETTLE_MS));
  const button = [...container.querySelectorAll("button")].findLast(
    (b) => (b.getAttribute("aria-label") ?? b.textContent) === name,
  );
  if (!button) throw new Error(`no "${name}" button`);
  await act(async () => button.click());
}

const player = (props: Partial<PlayerProps> = {}) => (
  <Player
    puzzle={puzzle}
    solution={solution}
    initialBoard={board}
    engine={engine}
    difficulty="hard"
    onNewPuzzle={() => {}}
    onShowHowToPlay={() => {}}
    {...props}
  />
);

describe("the messages of a host", () => {
  it("are all that the player says", async () => {
    render(player({ messages: marked }));
    expectOnly("⟦Hard⟧");
    await press("⟦Hint⟧");
    expectOnly("⟦Exact count⟧");
    await press("⟦Show why⟧");
    expectOnly("⟦Apply⟧");
    await press("⟦Check⟧");
    expectOnly("⟦Nothing on the board is wrong so far.⟧");
    // A number that is split by colour, by key: the grid line right of the
    // cell of the cursor, or the one under it.
    const key = (name: string) =>
      act(() => {
        find(".zebra-playable")!.dispatchEvent(
          new KeyboardEvent("keydown", { key: name, bubbles: true }),
        );
      });
    for (const arrow of ["ArrowRight", "ArrowDown"]) {
      if (find(".zebra-place")) break;
      key("c");
      key(arrow);
    }
    expect(find(".zebra-place")).not.toBeNull();
    expectOnly(", by colour:⟧");
    await press("⟦Reset⟧");
    expectOnly("⟦Reset the board?⟧");
    await press("⟦Cancel⟧");
    await press("⟦New puzzle⟧");
    expectOnly("⟦Start a new puzzle?⟧");
  });

  it("are all that the app says", async () => {
    render(<PuzzleApp engine={engine} messages={marked} />);
    expectOnly("⟦Size⟧");
    await press("⟦Generate⟧");
    expectOnly("⟦Seed: 7⟧");
    await press("⟦How to play⟧");
    expectOnly(`⟦${defaultMessages.rules.title}⟧`);
  });

  it("are all that How to play says", () => {
    render(<HowToPlayModal messages={marked} onClose={() => {}} />);
    expectOnly(`⟦${defaultMessages.hints.techniquesTitle}⟧`);
  });

  it("are marked with no language, which only the host knows", () => {
    render(
      <div lang="fr">
        {player({ messages: marked })}
        <HowToPlayModal messages={marked} onClose={() => {}} />
      </div>,
    );
    expect(find(".zebra-player")!.closest("[lang]")).toBe(find("[lang=fr]"));
    expect(find("dialog")!.closest("[lang]")).toBe(find("[lang=fr]"));
  });

  it("can change during a game, with a hint open", async () => {
    render(player());
    await press("Hint");
    await press("Show why");
    // A mark before the first word keeps it from a capital letter.
    const sentence = () =>
      find("[data-slot=hint] p")!
        .textContent.replace(/[⟦⟧]/g, "")
        .toLowerCase();
    const before = sentence();
    render(player({ messages: marked }));
    expect(sentence()).toBe(before);
    expectOnly("⟦Apply⟧");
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
