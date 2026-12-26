/// <reference types="node" />
import { readFileSync } from "node:fs";
import { describe, expect, it } from "vitest";

// An import of it would be empty: the style sheets are left out of the tests.
const css = readFileSync(new URL("./app.css", import.meta.url), "utf8");

/*
 * The colours of the board in its two looks, as the style sheet has them. The
 * contrast is that of WCAG 2: 1 for two equal colours, 21 for black on white.
 */

type Rgb = [number, number, number];
type Look = "light" | "dark";
const LOOKS: Look[] = ["light", "dark"];

/** Per look, the value of each colour by the name after `--zebra-`. */
const values: Record<Look, Map<string, string>> = {
  light: new Map(),
  dark: new Map(),
};
const [, inLight, inDark] =
  css.match(/\n {2}\.zebra-board \{(.*?)@variant dark \{(.*?)\n {4}\}/s) ?? [];
for (const [look, block] of [
  ["light", inLight],
  ["dark", inDark],
] as const) {
  for (const [, own, name, value] of block.matchAll(
    /--_zebra-([\w-]+): var\(--zebra-([\w-]+), (.+)\);/g,
  )) {
    if (own !== name) throw new Error(`--_zebra-${own} takes --zebra-${name}`);
    values[look].set(name, value);
  }
}

/** The rule of a mark in the text, which is not on the board: both its looks. */
const [ofKind] = css.match(/\n {2}\.zebra-kind \{.*?\n {2}\}/s) ?? [""];

/** A colour over what lies under it. */
function paint(value: string, under: Rgb): Rgb {
  if (value === "transparent") return under;
  const hex = /^#(..)(..)(..)$/.exec(value);
  const rgb = /^rgb\((\d+) (\d+) (\d+) \/ ([\d.]+)\)$/.exec(value);
  if (!hex && !rgb) throw new Error(`cannot read the colour ${value}`);
  const parts = hex
    ? hex.slice(1).map((digits) => parseInt(digits, 16))
    : rgb!.slice(1, 4).map(Number);
  const alpha = hex ? 1 : Number(rgb![4]);
  return parts.map((part, i) => part * alpha + under[i] * (1 - alpha)) as Rgb;
}

function luminance(colour: Rgb): number {
  const [r, g, b] = colour.map((part) => {
    const c = part / 255;
    return c <= 0.04045 ? c / 12.92 : ((c + 0.055) / 1.055) ** 2.4;
  });
  return 0.2126 * r + 0.7152 * g + 0.0722 * b;
}

function contrast(a: Rgb, b: Rgb): number {
  const [low, high] = [luminance(a), luminance(b)].sort((x, y) => x - y);
  return (high + 0.05) / (low + 0.05);
}

/** The lightness of CIELAB, in which equal steps look equally large. */
function lightness(colour: Rgb): number {
  const y = luminance(colour);
  return y > 0.008856 ? 116 * Math.cbrt(y) - 16 : 903.3 * y;
}

/** The hue in degrees: red is 0, green 120 and blue 240. */
function hue([r, g, b]: Rgb): number {
  const max = Math.max(r, g, b);
  const range = max - Math.min(r, g, b);
  const sixths =
    max === r
      ? (g - b) / range
      : max === g
        ? (b - r) / range + 2
        : (r - g) / range + 4;
  return (sixths * 60 + 360) % 360;
}

const WHITE: Rgb = [255, 255, 255];
/**
 * What the board may stand on, where the numbers are: a white page or dialog
 * and the stone-100 of the demo page; the slate-900 of a dark page and the
 * slate-800 of a dark dialog.
 */
const PAGES: Record<Look, [name: string, colour: Rgb][]> = {
  light: [
    ["a white page", WHITE],
    ["the demo page", [245, 245, 244]],
  ],
  dark: [
    ["a dark page", [15, 23, 43]],
    ["a dark dialog", [29, 41, 61]],
  ],
};

/** A colour of the board, which has none but the cells under it. */
function colour(look: Look, name: string): Rgb {
  const value = values[look].get(name);
  if (value === undefined) throw new Error(`no --zebra-${name} in ${look}`);
  const under =
    name === "dark" || name === "light" ? colour(look, "background") : WHITE;
  return paint(value, under);
}
const cells = (look: Look): [name: string, colour: Rgb][] => [
  ["a dark cell", colour(look, "dark")],
  ["a light cell", colour(look, "light")],
];

/** The cells with the tints of a hint: one for all, or one for each colour. */
const litCells = (look: Look): [name: string, colour: Rgb][] =>
  (
    [
      ["a lit dark cell", "hint-cell", "dark"],
      ["a lit light cell", "hint-cell", "light"],
      ["a dark cell lit as one", "hint-dark", "dark"],
      ["a light cell lit as one", "hint-light", "light"],
    ] as const
  ).map(([name, tint, cell]) => [
    name,
    paint(values[look].get(tint)!, colour(look, cell)),
  ]);

/** The red of a rule in the style sheet that mixes it with something else. */
function tintOf(name: string, into: string): (look: Look) => string {
  const [, percent] = css.match(
    new RegExp(
      `\\n  \\.${name}[^{;]*\\{\\s*(?:fill|stroke): color-mix\\(\\s*` +
        `in srgb,\\s*var\\(--_zebra-warning\\) (\\d+)%,\\s*${into}\\s*\\);`,
    ),
  )!;
  return (look) =>
    `rgb(${colour(look, "warning").join(" ")} / ${Number(percent) / 100})`;
}

/** Every pair with less contrast than `least`, in words. */
function tooClose(
  look: Look,
  names: string[],
  on: [name: string, colour: Rgb][],
  least: number,
): string[] {
  return names.flatMap((name) =>
    on.flatMap(([ground, under]) => {
      const ratio = contrast(colour(look, name), under);
      return ratio < least
        ? [
            `--zebra-${name} on ${ground} in the ${look} look: ${ratio.toFixed(2)}, not ${least}`,
          ]
        : [];
    }),
  );
}

it("has every colour of the board in both looks, and paints with no other", () => {
  const names = [...values.light.keys()];
  expect(names.length).toBeGreaterThan(15);
  expect([...values.dark.keys()]).toEqual(names);
  const used = new Set(
    [...css.matchAll(/var\(--_zebra-([\w-]+)\)/g)].map(([, name]) => name),
  );
  expect([...used].sort()).toEqual([...names].sort());
  // Anything else would keep its colour in the other look.
  const rest = css
    .slice(css.indexOf(inDark) + inDark.length)
    .replace(ofKind, "");
  expect(rest.match(/#[0-9a-f]{3,8}\b|(rgb|hsl|oklch)\(/gi)).toBeNull();
});

it("has the colour of a marker on its mark in the text, outside of the board", () => {
  const colours = [...ofKind.matchAll(/--_zebra-inspect: var\((.+)\);/g)];
  expect(colours.map(([, value]) => value)).toEqual(
    LOOKS.map((look) => `--zebra-inspect, ${values[look].get("inspect")}`),
  );
  expect(ofKind).toContain("\n    color: var(--_zebra-inspect);");
});

it("has the colour of the marks of a hint on nothing else that a hint lights up", () => {
  const edged = [...css.matchAll(/\n {2}([.@:][^{}]*?) \{([^}]*)/g)]
    .filter(([, , rule]) => rule.includes("var(--_zebra-hint)"))
    .map(([, selector]) => selector);
  expect(edged).toEqual([".zebra-ghosts", ".zebra-ghost-label[data-assumed]"]);
});

it("has the colour of a broken rule on every part that is marked as broken", () => {
  const red = [...css.matchAll(/\n {2}([.@:][^{}]*?) \{([^}]*)/g)]
    .filter(([, , rule]) => rule.includes("var(--_zebra-warning)"))
    .flatMap(([, selectors]) => selectors.split(/,\s*/))
    .filter((selector) => selector.includes("[data-broken]"));
  expect(red).toEqual([
    ".zebra-lit-cell[data-broken]",
    ".zebra-line[data-broken]",
    ".zebra-lit-line[data-broken]",
    ".zebra-lit-chain[data-broken]",
    ".zebra-lit-frame[data-broken]",
    ".zebra-lit-end[data-broken]",
    ".zebra-lit[data-broken] .zebra-lit-count",
  ]);
});

it("has the values that the README gives", () => {
  const readme = readFileSync(
    new URL("../../README.md", import.meta.url),
    "utf8",
  );
  const rows = [
    ...readme.matchAll(/^\| `--zebra-([\w-]+)` +\| `(.+?)` +\| `(.+?)` +\|/gm),
  ].map(([, ...row]) => row);
  const byName = (a: string[], b: string[]) => (a[0] < b[0] ? -1 : 1);
  expect(rows.sort(byName)).toEqual(
    [...values.light]
      .map(([name, value]) => [name, value, values.dark.get(name)!])
      .sort(byName),
  );
});

describe.each(LOOKS)("in the %s look", (look) => {
  it("has numbers that can be read", () => {
    expect(
      tooClose(look, ["count", "warning", "inspect"], PAGES[look], 4.5),
    ).toEqual([]);
  });

  it("has marks that stand out from both kinds of cell", () => {
    const marks = [
      "line",
      "line-solved",
      "cross",
      "warning",
      "frame",
      "cursor",
      "inspect",
    ];
    expect(tooClose(look, marks, cells(look), 3)).toEqual([]);
    // The ticks of the frame and the ring of the focus lie outside of it.
    expect(tooClose(look, ["frame", "line"], PAGES[look], 3)).toEqual([]);
  });

  it("has a hint that stands out from the cells, lit or not", () => {
    const all = [...cells(look), ...litCells(look)];
    expect(tooClose(look, ["hint"], all, 3)).toEqual([]);
    // A ghost has its edge and its filling, and a label on them.
    const fill: [string, Rgb][] = [["the filling", colour(look, "hint-fill")]];
    expect(tooClose(look, ["hint"], fill, 3)).toEqual([]);
    expect(tooClose(look, ["count"], fill, 4)).toEqual([]);
    const edge: [string, Rgb][] = [["the edge", colour(look, "hint")]];
    expect(tooClose(look, ["background"], edge, 4.5)).toEqual([]);
  });

  it("has a glow that shows on the cells and on what else is lit, under the marks of a hint", () => {
    expect(tooClose(look, ["hint-glow"], cells(look), 1.3)).toEqual([]);
    const fill: [string, Rgb][] = [["the filling", colour(look, "hint-fill")]];
    expect(tooClose(look, ["hint-glow"], fill, 1.2)).toEqual([]);
    const glow: [string, Rgb][] = [["the glow", colour(look, "hint-glow")]];
    expect(tooClose(look, ["hint"], glow, 2)).toEqual([]);
    const apart = hue(colour(look, "hint-glow")) - hue(colour(look, "hint"));
    expect(Math.abs(apart)).toBeLessThan(10);
  });

  it("has lines and crosses that can be told on a lit cell", () => {
    const marks = ["line", "cross", "warning"];
    expect(tooClose(look, marks, litCells(look), 2.2)).toEqual([]);
  });

  it("has a number that can be read on the red of a rule that breaks", () => {
    const [, name] = css.match(
      /\.zebra-lit\[data-broken\] \.zebra-count \{\s*fill: var\(--_zebra-([\w-]+)\);/,
    )!;
    const red: [string, Rgb][] = [["the warning", colour(look, "warning")]];
    expect(tooClose(look, [name], red, 4.5)).toEqual([]);
  });

  it("has a red inside of a frame and of a band where a rule breaks, that trials show on", () => {
    const cell = tintOf("zebra-crowded", "transparent");
    const band = tintOf("zebra-lit-inside", "var\\(--_zebra-background\\)");
    const red: [string, Rgb][] = [
      ...cells(look).map(([name, under]): [string, Rgb] => [
        `the red on ${name}`,
        paint(cell(look), under),
      ]),
      ["the band", paint(band(look), colour(look, "background"))],
    ];
    for (const [name, value] of red) {
      const fromRed = Math.min(hue(value), 360 - hue(value));
      expect(fromRed, name).toBeLessThan(15);
      expect(Math.max(...value) - Math.min(...value), name).toBeGreaterThan(50);
    }
    expect(tooClose(look, ["hint"], red, 2.4)).toEqual([]);
    expect(tooClose(look, ["line"], red, 2.2)).toEqual([]);
    // The rim round it is seen on the cells and against the inside.
    expect(tooClose(look, ["warning"], [...red, ...cells(look)], 1.8)).toEqual(
      [],
    );
  });

  it("has a red tint for a crowded cell, lit or not, that its lines show on", () => {
    const [r, g, b] = colour(look, "warning");
    const tint = tintOf("zebra-crowded", "transparent")(look);
    for (const [ground, under] of [...cells(look), ...litCells(look)]) {
      const crowded = paint(tint, under);
      const fromRed = Math.min(hue(crowded), 360 - hue(crowded));
      expect(fromRed, ground).toBeLessThan(25);
      expect(Math.max(...crowded) - Math.min(...crowded)).toBeGreaterThan(50);
      // The lines have a rim beside.
      expect(contrast([r, g, b], crowded), ground).toBeGreaterThan(1.6);
    }
  });

  it("has lit cells that are yellow, and keep their two colours apart", () => {
    const [, , dark, light] = litCells(look).map(([name, value]) => {
      const [r, , b] = value;
      expect(r - b, name).toBeGreaterThan(40);
      return lightness(value);
    });
    // Further apart than the two kinds of cell are without a hint.
    const [plainDark, plainLight] = cells(look).map(([, c]) => lightness(c));
    expect(light - dark).toBeGreaterThan(1.5 * (plainLight - plainDark));
  });

  it("has a hint of a hue of its own", () => {
    const own = hue(colour(look, "hint"));
    for (const name of ["warning", "line", "line-solved", "cursor"]) {
      const apart = Math.abs(own - hue(colour(look, name)));
      expect(Math.min(apart, 360 - apart), name).toBeGreaterThan(35);
    }
  });

  it("has a colour for a split number that is no other of the board", () => {
    const own = hue(colour(look, "inspect"));
    for (const name of [
      "warning",
      "line",
      "line-solved",
      "cursor",
      "hint",
      "hint-fill",
      "hint-glow",
    ]) {
      const apart = Math.abs(own - hue(colour(look, name)));
      expect(Math.min(apart, 360 - apart), name).toBeGreaterThan(25);
    }
    // A marker lies on the background, whatever is under it.
    const ground: [string, Rgb][] = [
      ["the background", colour(look, "background")],
    ];
    expect(tooClose(look, ["inspect"], ground, 4.5)).toEqual([]);
  });

  it("keeps an automatic cross and a met count behind the others", () => {
    for (const [ground, under] of cells(look)) {
      const [auto, own] = ["cross-auto", "cross"].map((name) =>
        contrast(colour(look, name), under),
      );
      expect(auto, `an automatic cross on ${ground}`).toBeLessThan(own / 1.5);
    }
    for (const [ground, under] of PAGES[look]) {
      const [met, count] = ["count-met", "count"].map((name) =>
        contrast(colour(look, name), under),
      );
      expect(met, `a met count on ${ground}`).toBeLessThan(count / 1.5);
      // It is still read: the counts of colours and of rows work with it.
      expect(met, `a met count on ${ground}`).toBeGreaterThanOrEqual(3);
    }
  });

  it("has dark cells that are darker than the light ones, and darker black cells", () => {
    const [black, dark, light] = ["black", "dark", "light"].map((name) =>
      lightness(colour(look, name)),
    );
    expect(dark).toBeLessThan(light);
    // Twice the step from a light cell to a dark one.
    expect(dark - black).toBeGreaterThan(2 * 8);
    expect(
      contrast(colour(look, "black"), colour(look, "dark")),
      "a black cell beside a dark one",
    ).toBeGreaterThan(1.5);
    for (const [ground, under] of PAGES[look]) {
      expect(black, `a black cell on ${ground}`).toBeLessThan(lightness(under));
    }
  });

  it("has red for the warning only, and green for the solved loop", () => {
    const red = [...values[look].keys()].filter((name) => {
      const value = colour(look, name);
      const fromRed = Math.min(hue(value), 360 - hue(value));
      return Math.max(...value) - Math.min(...value) > 60 && fromRed < 40;
    });
    expect(red).toEqual(["warning"]);
    expect(hue(colour(look, "line-solved"))).toBeGreaterThan(120);
    expect(hue(colour(look, "line-solved"))).toBeLessThan(160);
  });
});

describe("the dark look beside the light one", () => {
  it("has cells as far apart", () => {
    const step = (look: Look) =>
      lightness(colour(look, "light")) - lightness(colour(look, "dark"));
    expect(step("light")).toBeGreaterThan(8);
    expect(step("dark")).toBeGreaterThanOrEqual(step("light"));
  });

  it("has automatic crosses and met counts that are seen as well", () => {
    const least = (look: Look, name: string, on: [string, Rgb][]) =>
      Math.min(...on.map(([, under]) => contrast(colour(look, name), under)));
    for (const cell of [0, 1]) {
      const auto = (look: Look) =>
        least(look, "cross-auto", [cells(look)[cell]]);
      expect(auto("dark"), cells("dark")[cell][0]).toBeGreaterThanOrEqual(
        auto("light"),
      );
    }
    expect(least("dark", "count-met", PAGES.dark)).toBeGreaterThanOrEqual(
      least("light", "count-met", PAGES.light),
    );
  });

  it("has a line in a black cell that tells it from a hole", () => {
    expect(
      contrast(colour("dark", "black-edge"), colour("dark", "black")),
    ).toBeGreaterThan(2);
    expect(values.light.get("black-edge")).toBe("transparent");
  });
});
