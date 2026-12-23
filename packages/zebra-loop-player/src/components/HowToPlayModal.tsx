import { useId, useRef, type ComponentType } from "react";
import { TEXTS, browserLang, type Lang, type Texts } from "../i18n";
import { ControlsSection } from "./how-to-play/ControlsSection";
import { RulesSection } from "./how-to-play/RulesSection";
import { TechniquesSection } from "./how-to-play/TechniquesSection";
import { ModalDialog, closeDialog } from "./ModalDialog";

export interface HowToPlayModalProps {
  /** The language of the texts. By default that of the browser. */
  lang?: Lang;
  /** Called once the player has closed the window. */
  onClose: () => void;
}

/** The sections of the window, in their order. Each knows nothing of the rest. */
const SECTIONS: readonly ComponentType<{ texts: Texts; lang: Lang }>[] = [
  RulesSection,
  ControlsSection,
  TechniquesSection,
];

/**
 * The window that explains the puzzle: its rules, the controls of the player and
 * the techniques. It is open for as long as it is rendered.
 */
export function HowToPlayModal({
  lang = browserLang(),
  onClose,
}: HowToPlayModalProps) {
  const texts = TEXTS[lang];
  const titleId = useId();
  const contentRef = useRef<HTMLDivElement>(null);
  return (
    <ModalDialog
      lang={lang}
      labelledBy={titleId}
      initialFocus={contentRef}
      className="max-w-xl"
      onClose={onClose}
    >
      <div className="flex max-h-[min(85dvh,calc(100dvh-4.5rem))] flex-col rounded-lg bg-white text-gray-900 dark:bg-slate-800 dark:text-slate-100">
        <header className="flex items-center justify-between border-b border-gray-300 py-2 pr-2 pl-5 dark:border-slate-600">
          <h2 id={titleId} className="text-lg font-bold">
            {texts.howToPlay}
          </h2>
          <button
            type="button"
            onClick={(event) => closeDialog(event)}
            className="size-10 cursor-pointer touch-manipulation rounded-md text-2xl leading-none text-gray-600 hover:bg-gray-200 dark:text-slate-300 dark:hover:bg-slate-700"
            aria-label={texts.close}
          >
            &times;
          </button>
        </header>
        {/* It has the focus at first, so that the keys scroll it. */}
        <div
          ref={contentRef}
          role="region"
          aria-labelledby={titleId}
          tabIndex={0}
          className="flex flex-col gap-6 overflow-y-auto overscroll-contain rounded-b-lg px-5 py-4 text-sm leading-relaxed focus-visible:outline-2 focus-visible:-outline-offset-2 focus-visible:outline-blue-600 dark:focus-visible:outline-blue-400"
        >
          {SECTIONS.map((Section, i) => (
            <Section key={i} texts={texts} lang={lang} />
          ))}
          <button
            type="button"
            onClick={(event) => closeDialog(event)}
            className="min-h-10 w-full shrink-0 cursor-pointer touch-manipulation rounded-md border border-gray-400 bg-white px-4 font-medium hover:bg-gray-200 dark:border-slate-500 dark:bg-slate-800 dark:hover:bg-slate-700"
          >
            {texts.gotIt}
          </button>
        </div>
      </div>
    </ModalDialog>
  );
}
