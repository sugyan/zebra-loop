/// <reference types="node" />
import { readFileSync, readdirSync } from "node:fs";
import ts from "typescript";
import { describe, expect, it } from "vitest";

/*
 * Every utility that sets a colour, in the components of this package and in
 * the demo page, needs its counterpart for the dark look: the same variants
 * with `dark` among them, and the same property, in the same list of classes.
 */

/** The few that are right in both looks. */
const RIGHT_IN_BOTH: {
  /** The utilities, and a part of the list of classes that they are in. */
  utilities: string[];
  within: string;
  why: string;
}[] = [
  {
    utilities: ["bg-white"],
    within: "size-5 rounded-full",
    why: "the knob of the switch is white on a blue or a grey track",
  },
  {
    utilities: ["text-white", "bg-green-700"],
    within: "rounded-full bg-green-700",
    why: "white on green is a badge that brings its own background",
  },
  {
    utilities: ["text-white"],
    within: "bg-blue-700",
    why: "white on a blue button, in either blue",
  },
  {
    utilities: [
      "text-white",
      "bg-red-700",
      "border-red-700",
      "hover:bg-red-800",
    ],
    within: "bg-red-700",
    why: "white on a red button, and a brighter red glares on a dark dialog",
  },
];

const PROPERTIES =
  "bg|text|decoration|placeholder|caret|accent|fill|stroke|from|via|to|" +
  "(?:border|divide)(?:-[xytrblse])?|outline|ring-offset|(?:inset-)?ring|" +
  "(?:inset-|text-|drop-)?shadow";
/** A colour: one of the palette, black or white, or one in brackets. */
const COLOUR = new RegExp(
  `^(${PROPERTIES})-(?:[a-z]+-(?:50|[1-9]00|950)|black|white|` +
    `\\[(?:#|rgb|hsl|oklch|color|var|[A-Z]).*\\])(?:/.+)?$`,
);

interface Utility {
  text: string;
  /** Its variants in a fixed order, and what it sets. */
  key: string;
  dark: boolean;
}

/** The parts of a class between its colons, those in brackets left whole. */
function partsOf(text: string): string[] {
  return text.match(/(?:\[[^\]]*\]|[^:[\]])+/g) ?? [];
}

function coloursIn(classes: string): Utility[] {
  return classes.split(/\s+/).flatMap((text) => {
    const variants = partsOf(text);
    const property = COLOUR.exec(variants.pop() ?? "")?.[1];
    // The colours of the system that forced colours leave are of either look.
    if (property === undefined || variants.includes("forced-colors")) return [];
    const others = variants.filter((variant) => variant !== "dark").sort();
    return [
      {
        text,
        key: [...others, property].join(":"),
        dark: variants.includes("dark"),
      },
    ];
  });
}

/** Every text in a source, which is where its lists of classes are. */
function textsIn(name: string, source: string): string[] {
  if (name.endsWith(".html")) {
    return [...source.matchAll(/class="([^"]*)"/g)].map(([, text]) => text);
  }
  const texts: string[] = [];
  const visit = (node: ts.Node) => {
    if (ts.isStringLiteral(node) || ts.isNoSubstitutionTemplateLiteral(node)) {
      texts.push(node.text);
    } else if (ts.isTemplateExpression(node)) {
      const parts = node.templateSpans.map(({ literal }) => literal.text);
      texts.push([node.head.text, ...parts].join(" "));
    }
    ts.forEachChild(node, visit);
  };
  visit(
    ts.createSourceFile(
      name,
      source,
      ts.ScriptTarget.Latest,
      true,
      ts.ScriptKind.TSX,
    ),
  );
  return texts;
}

/** The utilities of a list of classes that have no counterpart. */
function unpaired(classes: string): Utility[] {
  const colours = coloursIn(classes);
  const dark = new Set(
    colours.filter((colour) => colour.dark).map(({ key }) => key),
  );
  return colours.filter((colour) => !colour.dark && !dark.has(colour.key));
}

const PACKAGES = new URL("../../../", import.meta.url);
const files = ["zebra-loop-player/src/", "zebra-loop-web/src/"]
  .flatMap((directory) =>
    readdirSync(new URL(directory, PACKAGES), {
      recursive: true,
      encoding: "utf8",
    }).map((file) => directory + file),
  )
  .filter((file) => /\.tsx?$/.test(file) && !/\.test\.tsx?$/.test(file))
  .concat("zebra-loop-web/index.html");
const lists = files.flatMap((file) =>
  textsIn(file, readFileSync(new URL(file, PACKAGES), "utf8")).map(
    (classes) => ({ file, classes }),
  ),
);
const isException = (classes: string, { text }: Utility) =>
  RIGHT_IN_BOTH.some(
    ({ utilities, within }) =>
      utilities.includes(text) && classes.includes(within),
  );

describe("the utilities that set a colour", () => {
  it("are found", () => {
    const found = lists.flatMap(({ classes }) => coloursIn(classes));
    expect(found.filter((colour) => !colour.dark).length).toBeGreaterThan(50);
    expect(unpaired("text-xs border flex shadow-sm bg-transparent")).toEqual(
      [],
    );
    for (const [classes, missing] of [
      ["bg-white dark:text-white", ["bg-white"]],
      ["hover:bg-red-50 dark:bg-red-900", ["hover:bg-red-50"]],
      ["backdrop:bg-black/50 dark:backdrop:bg-black/60", []],
      ["border-x-[#abc] bg-[var(--x)]", ["border-x-[#abc]", "bg-[var(--x)]"]],
      [
        "group-hover:enabled:text-gray-50 dark:enabled:group-hover:text-b",
        ["group-hover:enabled:text-gray-50"],
      ],
      ["[&:hover]:bg-white [&:hover]:dark:bg-black", []],
    ] as const) {
      expect(unpaired(classes).map(({ text }) => text)).toEqual(missing);
    }
  });

  it("each have a counterpart for the dark look", () => {
    const missing = lists.flatMap(({ file, classes }) =>
      unpaired(classes)
        .filter((colour) => !isException(classes, colour))
        .map(({ text }) => `${file}: ${text} in "${classes}"`),
    );
    expect(missing).toEqual([]);
  });

  it("are on the list of those that are right in both looks only where they need it", () => {
    const needed = lists.flatMap(({ classes }) =>
      unpaired(classes).map((colour) => ({ classes, text: colour.text })),
    );
    for (const { utilities, within } of RIGHT_IN_BOTH) {
      for (const utility of utilities) {
        expect(
          needed.some(
            ({ classes, text }) => text === utility && classes.includes(within),
          ),
          `${utility} within "${within}"`,
        ).toBe(true);
      }
    }
  });
});
