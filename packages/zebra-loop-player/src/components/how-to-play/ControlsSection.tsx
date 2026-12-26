import type { Texts } from "../../i18n";
import { useCoarsePointer } from "../StatusLine";
import { SectionTitle } from "./SectionTitle";

/**
 * What each control does, and what the marks on the board mean. The keyboard has
 * a part of its own, which is folded where the main pointer is a finger: few
 * have a keyboard there.
 */
export function ControlsSection({
  texts,
  titleId,
}: {
  texts: Texts;
  titleId: string;
}) {
  const { controls } = texts;
  const coarse = useCoarsePointer();
  const items: Item[] = [
    [controls.line, controls.lineText],
    [controls.erase, controls.eraseText],
    [controls.cross, controls.crossText],
    [controls.autoCross, controls.autoCrossText],
    [controls.tally, controls.tallyText],
    [controls.split, controls.splitText],
    [controls.red, controls.redText],
    [`${texts.undo} / ${texts.redo}`, controls.undoText],
    [texts.reset, controls.resetText],
    [texts.check, controls.checkText],
    [texts.hint, controls.hintText],
  ];
  const keys: Item[] = [
    [controls.moveKeys, controls.moveKeysText],
    [controls.lineKeys, controls.lineKeysText],
    [controls.crossKeys, controls.crossKeysText],
    [controls.splitKeys, controls.splitKeysText],
    [controls.escapeKeys, controls.escapeKeysText],
    [controls.undoKeys, controls.undoKeysText],
  ];
  return (
    <section>
      <SectionTitle id={titleId}>{controls.title}</SectionTitle>
      <Items items={items} />
      <details data-part="keyboard" className="mt-1" open={!coarse}>
        <summary className="cursor-pointer touch-manipulation py-2.5 font-semibold">
          {controls.keys}
        </summary>
        <p className="mb-2.5">{controls.keysText}</p>
        <Items items={keys} />
      </details>
    </section>
  );
}

type Item = [name: string, text: string];

function Items({ items }: { items: readonly Item[] }) {
  return (
    <dl className="flex flex-col gap-2.5">
      {items.map(([name, text]) => (
        <div key={name}>
          <dt className="font-semibold">{name}</dt>
          <dd>{text}</dd>
        </div>
      ))}
    </dl>
  );
}
