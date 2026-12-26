import type { Case, Colour, Reason, StepMark, Technique } from "./engine/hint";
import { defaultMessages } from "./messages/en";
import type { Beside, Blocker, Broken, Messages } from "./messages/types";

/*
 * The messages of three hosts for the tests, and what a test needs to see that
 * what is shown or said comes from them. With the texts of the player itself, a
 * text that is written into the code looks like the one that belongs there. That
 * a message is the wrong one for its place is seen only where a test names the
 * key that belongs there.
 *
 * A text goes by its key, the path to it in `Messages`: `solved`,
 * `difficulties.hard`, `speech.dirs.N`, `hints.lessons.line-count.0`.
 */

/**
 * The words that a text of a hint can get and that are no texts: which side,
 * mark, colour, technique or kind it is about. Every other word is the name of
 * something, and that is a message too.
 */
const CODES: Record<
  | Beside
  | Blocker
  | Broken["kind"]
  | Case
  | Colour
  | Reason["kind"]
  | StepMark
  | Technique,
  true
> = {
  above: true,
  below: true,
  left: true,
  right: true,
  frame: true,
  wall: true,
  black: true,
  cross: true,
  line: true,
  dark: true,
  light: true,
  reached: true,
  "needs-all": true,
  "full-cell": true,
  "two-open-sides": true,
  "no-early-loop": true,
  "line-count": true,
  "row-count": true,
  "ways-through": true,
  "two-ways-in": true,
  "line-colours": true,
  "area-colours": true,
  "what-if": true,
  "deep-what-if": true,
  "too-many-lines": true,
  "too-few-sides": true,
  "count-exceeded": true,
  "count-out-of-reach": true,
  "early-loop": true,
};

function stringsIn(value: unknown): string[] {
  if (typeof value === "string") return [value];
  if (typeof value !== "object" || value === null) return [];
  return Object.values(value).flatMap(stringsIn);
}

/** Those among the facts of a text that are not put together of messages alone. */
const strayFacts = (key: string, facts: unknown[]) =>
  stringsIn(facts)
    .filter((text) => !(key.startsWith("hints.") && Object.hasOwn(CODES, text)))
    .filter((text) => fixedIn(text).length > 0);

/** The same texts, each as `change` has it. */
function mapTexts(
  value: unknown,
  change: (key: string, text: unknown) => unknown,
  path: string[] = [],
): unknown {
  if (typeof value !== "object" || value === null) {
    return change(path.join("."), value);
  }
  const inner = Object.entries(value).map(([name, text]) => [
    name,
    mapTexts(text, change, [...path, name]),
  ]);
  return Array.isArray(value)
    ? inner.map(([, text]) => text)
    : Object.fromEntries(inner);
}

const keys: string[] = [];

/** The key of every text that there is. */
export const KEYS: readonly string[] = keys;

/**
 * What a marked text begins with. The first character is a letter that is neither
 * a capital nor a small one and has both, so that a text has no mark any more if
 * the code gives it a capital, which is for the host to decide, or takes one away.
 */
const OPEN = "ǅ⟦";

/** A text of a host may change the case of a name that it has in it. */
const withMarks = (text: string) => text.replace(/[Ǆǆ]/g, "ǅ");

/**
 * The messages of a host in which every text stands between marks, with its key:
 * `ǅ⟦solved¦Solved!⟧`. The name of a place in a sentence has its own marks inside
 * of those of the sentence. A name that a text gets without them would be hidden
 * there, and so would what joins two of them, so it follows after the marks.
 */
export const markedMessages = mapTexts(defaultMessages, (key, text) => {
  keys.push(key);
  if (typeof text !== "function") return `${OPEN}${key}¦${text}⟧`;
  return (...facts: unknown[]) =>
    [
      `${OPEN}${key}¦${withMarks(text(...facts))}⟧`,
      ...strayFacts(key, facts),
    ].join("");
}) as Messages;

/** The keys of the texts that are in a marked text. */
export const keysIn = (text: string): string[] =>
  Array.from(text.matchAll(/ǅ⟦([^⟦¦⟧]*)¦/g), ([, key]) => key);

/**
 * The names of two buttons in one row of How to play. The slash between them is
 * the one sign that is in one piece of text with texts of the host: it has no
 * word in it, and is no part of a sentence.
 */
const TWO_BUTTONS = `${markedMessages.undo} / ${markedMessages.redo}`;

/**
 * What the player shows that is from no message, each as all that there is in its
 * piece of text: numbers, and the signs that it draws itself.
 */
const SIGNS = [
  // A number outside the grid, a round of a what-if on a mark in its picture, and
  // how often Check or Hint was used. An engine of the tests fails with one too.
  /^\d+$/,
  // The tally of a number. On the board its two parts are two pieces.
  /^\d+\/\d*$/,
  // A size in the form.
  /^\d+×\d+$/,
  // On the button that closes a hint or a window.
  /^×$/,
  // On the button for How to play, and on the mark that a what-if supposes.
  /^\?$/,
  // The two kinds of cells beside a number that is split by colour.
  /^[●○]$/,
];

/**
 * What a piece of text has that is from no message, so that no host can change it.
 * Beside a marked text that is everything: words, signs, digits, and also a space
 * between two texts. Only a single space before the first or after the last may
 * stand there. A piece without a marked text has to be empty or one of `SIGNS`.
 *
 * Two things it does not tell. White space that is a piece of its own, between two
 * elements, is let through. And what the code puts inside of a text of the host
 * after that is made is hidden by the marks: `TextLines` takes the text of a hint
 * apart, and its tests compare whole texts for that.
 */
export function fixedIn(text: string): string[] {
  if (text === TWO_BUTTONS) return [];
  const inner = /ǅ⟦[^⟦⟧]*⟧/g;
  let rest = text;
  while (rest.search(inner) >= 0) rest = rest.replace(inner, "\0");
  const around = rest.split("\0");
  if (around.length === 1) {
    const piece = text.trim();
    return piece === "" || SIGNS.some((sign) => sign.test(piece))
      ? []
      : [piece];
  }
  return around.filter((part, i) => {
    const atEdge = i === 0 || i === around.length - 1;
    return part !== "" && !(atEdge && part === " ");
  });
}

/** The attributes that carry a text, those that nothing sets yet as well. */
const NAMES = [
  "aria-label",
  "aria-description",
  "aria-placeholder",
  "aria-roledescription",
  "aria-valuetext",
  "placeholder",
  "title",
  "alt",
  "label",
];

/** How many of the marks in a text are open at its end. */
const openIn = (text: string) =>
  text.split("⟦").length - text.split("⟧").length;

/**
 * All texts of a part of the page but for those of `without`, and those of the
 * attributes too. A text is in one piece also where it goes on over several
 * elements, as that of a hint with several lines does.
 */
export function textsIn(
  part: Element,
  without: ReadonlySet<Node> = new Set(),
): string[] {
  const pieces = [""];
  const names: string[] = [];
  let before: Node | null = null;
  const visit = (node: Node) => {
    if (without.has(node)) return;
    if (node instanceof Element) {
      names.push(...NAMES.flatMap((name) => node.getAttribute(name) ?? []));
      node.childNodes.forEach(visit);
    } else if (node instanceof Text) {
      const goesOn =
        openIn(pieces.at(-1)!) > 0 || node.previousSibling === before;
      if (goesOn) pieces.push(pieces.pop()! + node.data);
      else pieces.push(node.data);
      before = node;
    }
  };
  visit(part);
  return [...pieces, ...names];
}

/**
 * The keys of what a part of the page shows, or has for a screen reader. What
 * only keeps its room is not shown: the status line has all that it can say in
 * there from the start. What is hidden is only there for what it describes.
 */
export function keysShown(part: Element): string[] {
  const hidden = part.querySelectorAll(
    ".invisible, .hidden, [hidden], [aria-hidden=true]",
  );
  const describes = ({ id }: Element) =>
    id !== "" && part.querySelector(`[aria-describedby="${id}"]`) !== null;
  const without = [...hidden].filter((element) => !describes(element));
  return textsIn(part, new Set(without)).flatMap(keysIn);
}

/** What has its name in its own text, if it has no other. */
const OWN_NAME = "a, button, summary, h1, h2, h3, h4, h5";

/** What a screen reader goes to by its name. */
const NAMED = `${OWN_NAME}, dialog, input, nav, select, svg, [data-slot=hint], [role=group], [role=region]`;

/** The text of a part of the page without what is hidden from a screen reader. */
function heardIn(node: Node | null): string {
  if (node instanceof Text) return node.data;
  if (!(node instanceof Element) || node.matches("[aria-hidden=true]")) {
    return "";
  }
  return Array.from(node.childNodes, heardIn).join("");
}

/** The name of an element for a screen reader. */
function nameOf(element: Element, part: Element): string {
  const textOf = (selector: string) => heardIn(part.querySelector(selector));
  const id = element.getAttribute("aria-labelledby");
  if (id !== null) return textOf(`[id="${id}"]`);
  const label = element.getAttribute("aria-label");
  if (label !== null) return label;
  if (element.matches(OWN_NAME)) return heardIn(element);
  const around = element.closest("label");
  if (around) return heardIn(around);
  return element.id && textOf(`label[for="${element.id}"]`);
}

/**
 * Every element of a part of the page that needs a name, with the first key in
 * that. A name is easily lost, since only a screen reader has it.
 */
export const namesIn = (
  part: Element,
): { element: Element; key: string | undefined }[] =>
  Array.from(part.querySelectorAll(NAMED))
    .filter((element) => !element.closest("[aria-hidden=true]"))
    .map((element) => ({ element, key: keysIn(nameOf(element, part))[0] }));

/** Who says a text: `utils/speech.ts`, `hints/words.ts` or the components. */
export type Sayer = "speech" | "hints" | "components";

/** The texts among those of the speech and of the hints that a component shows. */
const SHOWN =
  /^(speech\.(help|helpSplit)|hints\.(techniques(Title|Intro|List|Pictures)|splitLesson|lessons\..*))$/;

export function sayerOf(key: string): Sayer {
  if (SHOWN.test(key)) return "components";
  if (key.startsWith("speech.")) return "speech";
  return key.startsWith("hints.") ? "hints" : "components";
}

/** The keys of the texts that `sayer` has to say and that are not among `said`. */
export function keysMissing(sayer: Sayer, said: Iterable<string>): string[] {
  const all = new Set(said);
  return KEYS.filter((key) => sayerOf(key) === sayer && !all.has(key));
}

/** The texts of the player, with these between them. */
const joinedBy = (
  sentenceGap: string,
  nameGap: string,
  comma: string,
  and: string,
): Messages => ({
  ...defaultMessages,
  sentenceGap,
  nameGap,
  speech: { ...defaultMessages.speech, comma, and },
});

/**
 * The messages of two hosts that put their texts together in another way than the
 * player does in English, where most of what stands between them is a space: one
 * has other signs there, and one has nothing, as a language without spaces may.
 */
export const JOINED: [joints: string, messages: Messages][] = [
  ["other joints", joinedBy(" | ", " ~ ", " / ", " & ")],
  ["empty joints", joinedBy("", "", "", "")],
];
