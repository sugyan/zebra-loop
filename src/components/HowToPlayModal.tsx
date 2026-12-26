import { useEffect, useId, useRef, type ComponentType } from "react";
import type { Technique } from "../engine/hint";
import { wordsOf, type Lang } from "../messages";
import type { Messages } from "../messages/types";
import type { Assist } from "../types";
import { ControlsSection } from "./how-to-play/ControlsSection";
import { RulesSection } from "./how-to-play/RulesSection";
import { TechniquesSection } from "./how-to-play/TechniquesSection";
import { ModalDialog, closeDialog } from "./ModalDialog";

export interface HowToPlayModalProps {
  /** The language of the texts. By default that of the browser. */
  lang?: Lang;
  /** The texts, for a host that has its own. By default those of `lang`. */
  messages?: Messages;
  /**
   * The technique whose lesson the window opens at, unfolded. By default it opens
   * at its beginning.
   */
  technique?: Technique;
  /**
   * The help that the host allows, as for `<Player>`, `"hint"` by default. What
   * is not there is left out of the window: Check with `"none"`, and Hint and
   * the split of a number unless it is `"hint"`.
   */
  assist?: Assist;
  /** Called once the player has closed the window. */
  onClose: () => void;
}

interface SectionProps {
  texts: Messages;
  /** The id of its heading, which the contents lead to. */
  titleId: string;
  technique?: Technique;
  assist: Assist;
  /** Brings the lesson of a technique into view, unfolded, with the focus. */
  onTechnique: (technique: Technique) => void;
}

/** The sections of the window, in their order. Each knows nothing of the rest. */
const SECTIONS: readonly {
  title: (texts: Messages) => string;
  Section: ComponentType<SectionProps>;
}[] = [
  { title: (texts) => texts.rules.title, Section: RulesSection },
  { title: (texts) => texts.controls.title, Section: ControlsSection },
  {
    title: (texts) => texts.hints.techniquesTitle,
    Section: TechniquesSection,
  },
];

/**
 * The space between the contents and what they lead to, in px. A lesson has its
 * own, and just over it stands the line under a difficulty.
 */
const SPACE = 8;

/**
 * The window that explains the puzzle: its rules, the controls of the player and
 * the techniques. It is open for as long as it is rendered.
 */
export function HowToPlayModal({
  lang: hostLang,
  messages,
  technique,
  assist = "hint",
  onClose,
}: HowToPlayModalProps) {
  const { texts, lang } = wordsOf(hostLang, messages);
  const titleId = useId();
  const contentRef = useRef<HTMLDivElement>(null);
  const contentsRef = useRef<HTMLElement>(null);

  /** Scrolls to a part of the content, and gives it back. It takes no time. */
  const bringIntoView = (selector: string, space: number) => {
    const [content, contents] = [contentRef.current, contentsRef.current];
    const part = content?.querySelector<HTMLElement>(selector);
    if (!content || !contents || !part) return;
    // The contents stay in place over what scrolls.
    const { bottom } = contents.getBoundingClientRect();
    content.scrollBy({
      top: part.getBoundingClientRect().top - bottom - space,
      behavior: "instant",
    });
    return part;
  };

  const lessonOf = (technique: Technique) => `[data-technique="${technique}"]`;

  // The effect of the dialog, which opens it, has run before.
  useEffect(() => {
    if (technique) bringIntoView(lessonOf(technique), 0);
  }, [technique]);

  const goToLesson = (technique: Technique) => {
    const lesson = contentRef.current?.querySelector(lessonOf(technique));
    // Before it is brought into view: folded, the last ones are too near the end.
    if (lesson?.matches("details")) lesson.setAttribute("open", "");
    bringIntoView(lessonOf(technique), 0)
      ?.querySelector<HTMLElement>("h5, summary")
      ?.focus({ preventScroll: true });
  };

  const titleIdOf = (section: number) => `${titleId}-${section}`;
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
          className="flex flex-col scroll-pt-14 gap-6 overflow-y-auto overscroll-contain rounded-b-lg px-5 pb-4 text-sm leading-relaxed focus-visible:outline-2 focus-visible:-outline-offset-2 focus-visible:outline-blue-600 dark:focus-visible:outline-blue-400"
        >
          <nav
            ref={contentsRef}
            aria-label={texts.contents}
            className="sticky top-0 z-10 -mx-5 -mb-3 flex shrink-0 flex-wrap gap-x-2 border-b border-gray-300 bg-white px-3 dark:border-slate-600 dark:bg-slate-800"
          >
            {SECTIONS.map(({ title }, i) => (
              <a
                key={i}
                href={`#${titleIdOf(i)}`}
                // The address of the page is that of the host.
                onClick={(event) => {
                  event.preventDefault();
                  bringIntoView(`[id="${titleIdOf(i)}"]`, SPACE)?.focus({
                    preventScroll: true,
                  });
                }}
                className="flex min-h-10 touch-manipulation items-center rounded-sm px-2 text-blue-700 underline hover:text-blue-900 focus-visible:outline-2 focus-visible:-outline-offset-2 focus-visible:outline-blue-600 dark:text-blue-400 dark:hover:text-blue-300 dark:focus-visible:outline-blue-400"
              >
                {title(texts)}
              </a>
            ))}
          </nav>
          {SECTIONS.map(({ Section }, i) => (
            <Section
              key={i}
              texts={texts}
              titleId={titleIdOf(i)}
              technique={technique}
              assist={assist}
              onTechnique={goToLesson}
            />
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
