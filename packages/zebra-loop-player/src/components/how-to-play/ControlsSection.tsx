import type { Texts } from "../../i18n";

/** What each control does, and what the marks on the board mean. */
export function ControlsSection({ texts }: { texts: Texts }) {
  const { controls } = texts;
  const items: [name: string, text: string][] = [
    [controls.line, controls.lineText],
    [controls.erase, controls.eraseText],
    [controls.cross, controls.crossText],
    [controls.autoCross, controls.autoCrossText],
    [controls.tally, controls.tallyText],
    [controls.red, controls.redText],
    [`${texts.undo} / ${texts.redo}`, controls.undoText],
    [texts.reset, controls.resetText],
    [texts.check, controls.checkText],
    [texts.hint, controls.hintText],
    [controls.keys, controls.keysText],
    [controls.moveKeys, controls.moveKeysText],
    [controls.lineKeys, controls.lineKeysText],
    [controls.crossKeys, controls.crossKeysText],
    [controls.escapeKeys, controls.escapeKeysText],
    [controls.undoKeys, controls.undoKeysText],
  ];
  return (
    <section>
      <h3 className="mb-2 text-base font-semibold">{controls.title}</h3>
      <dl className="flex flex-col gap-2.5">
        {items.map(([name, text]) => (
          <div key={name}>
            <dt className="font-semibold">{name}</dt>
            <dd>{text}</dd>
          </div>
        ))}
      </dl>
    </section>
  );
}
