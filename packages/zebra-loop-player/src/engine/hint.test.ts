import { describe, expect, expectTypeOf, it } from "vitest";
import { DIFFICULTIES } from "../types";
import {
  LADDER,
  type Area,
  type Boundary,
  type Case,
  type Colour,
  type Conflict,
  type EasyTechnique,
  type Half,
  type Hint,
  type Reason,
  type StepMark,
  type Technique,
} from "./hint";
import { WIRE_HINTS, WIRE_LADDER, WIRE_STEPS } from "./wire.generated";

/*
 * `wire.generated.ts` shows that the types take everything the golden file has.
 * Here is the other direction: whatever the types allow is there in the file.
 */
type SeenHint = (typeof WIRE_HINTS)[number]["hint"];
type SeenStep =
  Extract<SeenHint, { kind: "step" }> | (typeof WIRE_STEPS)[number];
type SeenReason = SeenStep["reason"];
type Seen<K extends Reason["kind"]> = Extract<SeenReason, { kind: K }>;
type SeenWhatIf = Seen<"what-if">;
type SeenConsequence = SeenWhatIf["rounds"][number][number];
type SeenArea = Seen<"area-colours">;
/** The fields of a union, of each member its own. */
type KeysOf<T> = T extends unknown ? keyof T : never;

describe("the types of a hint", () => {
  it("allow nothing that the golden file does not show", () => {
    expectTypeOf<SeenHint["kind"]>().toEqualTypeOf<Hint["kind"]>();
    expectTypeOf<SeenStep["technique"]>().toEqualTypeOf<Technique>();
    expectTypeOf<SeenStep["marks"][number][1]>().toEqualTypeOf<StepMark>();
    expectTypeOf<SeenReason["kind"]>().toEqualTypeOf<Reason["kind"]>();
    expectTypeOf<
      Seen<"line-count" | "row-count" | "line-colours">["case"]
    >().toEqualTypeOf<Case>();
    expectTypeOf<
      (SeenArea["at_dark"] | SeenArea["at_light"])["case"]
    >().toEqualTypeOf<Case | null>();
    expectTypeOf<KeysOf<SeenArea["area"]>>().toEqualTypeOf<KeysOf<Area>>();
    expectTypeOf<
      Extract<Seen<"row-count">["before" | "after"], string>
    >().toEqualTypeOf<Extract<Boundary, string>>();
    expectTypeOf<Seen<"row-count">["column"]>().toEqualTypeOf<boolean>();
    expectTypeOf<Seen<"line-colours">["half"]>().toEqualTypeOf<Half>();
    expectTypeOf<Seen<"line-colours">["colour"]>().toEqualTypeOf<Colour>();
    expectTypeOf<SeenWhatIf["assumed"]>().toEqualTypeOf<StepMark>();
    expectTypeOf<SeenWhatIf["conflict"]["kind"]>().toEqualTypeOf<
      Conflict["kind"]
    >();
    expectTypeOf<SeenConsequence["mark"]>().toEqualTypeOf<StepMark>();
    expectTypeOf<SeenConsequence["technique"]>().toEqualTypeOf<EasyTechnique>();
  });
});

describe("the ladder", () => {
  it("is that of the solver", () => {
    expect(LADDER).toEqual(WIRE_LADDER);
  });

  it("goes up through the difficulties", () => {
    const places = LADDER.map(({ difficulty }) =>
      DIFFICULTIES.indexOf(difficulty),
    );
    expect(places).toEqual(places.toSorted((a, b) => a - b));
    expect(new Set(places).size).toBe(DIFFICULTIES.length);
  });
});
