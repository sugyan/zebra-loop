import { useId, useState } from "react";
import { LADDER, type Technique } from "../../engine/hint";
import { EXAMPLES } from "../../hints/examples";
import { hintPicture } from "../../hints/picture";
import { HINT_TEXTS } from "../../hints/texts";
import { sentenceText, techniqueName } from "../../hints/words";
import type { Lang, Texts } from "../../i18n";
import { DIFFICULTIES, type Assist } from "../../types";
import { derive } from "../../utils/derive";
import { marksOf } from "../../utils/marks";
import { ignoreHeldKey } from "../../utils/press";
import { BoardView } from "../BoardView";
import { TextLines } from "../TextLines";
import { SectionTitle } from "./SectionTitle";

/** A window that is no phone, whichever way that is held. */
const WIDE = "(min-width: 40rem) and (min-height: 600px)";

/**
 * The techniques that the hints name, by the lowest difficulty that may need
 * them. The easy ones are open to everybody. The others are folded on a phone,
 * where they would make the window very long, but for the one that the window
 * opens at.
 */
export function TechniquesSection({
  texts,
  lang,
  titleId,
  technique: wanted,
  assist,
  onTechnique,
}: {
  texts: Texts;
  lang: Lang;
  titleId: string;
  technique?: Technique;
  assist: Assist;
  /** Leads to the lesson of a technique. */
  onTechnique: (technique: Technique) => void;
}) {
  const [open] = useState(() => window.matchMedia(WIDE).matches);
  const lessonId = (technique: Technique) => `${titleId}-${technique}`;
  const { techniquesTitle, techniquesIntro, techniquesPictures } =
    HINT_TEXTS[lang];
  return (
    <section>
      <SectionTitle id={titleId}>{techniquesTitle}</SectionTitle>
      <p>{techniquesIntro}</p>
      <TechniquesList
        texts={texts}
        lang={lang}
        lessonId={lessonId}
        onTechnique={onTechnique}
      />
      {/* Under the list, so that on a phone the list begins in the window. */}
      <p className="mt-3">{techniquesPictures}</p>
      {DIFFICULTIES.map((difficulty, i) => (
        <div key={difficulty} className="mt-4">
          <h4 className="mb-1.5 border-b border-gray-300 pb-0.5 text-xs font-bold text-gray-600 dark:border-slate-600 dark:text-slate-400">
            {texts.difficulties[difficulty]}
          </h4>
          {LADDER.filter((rung) => rung.difficulty === difficulty).map(
            ({ technique }) =>
              i === 0 ? (
                <div
                  key={technique}
                  id={lessonId(technique)}
                  data-technique={technique}
                >
                  <h5 tabIndex={-1} className={`${lessonTitle} py-1.5`}>
                    {techniqueName(technique, lang)}
                  </h5>
                  <Lesson
                    technique={technique}
                    assist={assist}
                    texts={texts}
                    lang={lang}
                  />
                </div>
              ) : (
                <details
                  key={technique}
                  id={lessonId(technique)}
                  data-technique={technique}
                  open={open || technique === wanted}
                >
                  <summary
                    // A name in the list gives it the focus while Enter is down.
                    onKeyDown={ignoreHeldKey}
                    className={`${lessonTitle} cursor-pointer touch-manipulation py-2.5`}
                  >
                    {techniqueName(technique, lang)}
                  </summary>
                  <Lesson
                    technique={technique}
                    assist={assist}
                    texts={texts}
                    lang={lang}
                  />
                </details>
              ),
          )}
        </div>
      ))}
    </section>
  );
}

const ring =
  "rounded-sm focus-visible:outline-2 focus-visible:-outline-offset-2 focus-visible:outline-blue-600 dark:focus-visible:outline-blue-400";
const lessonTitle = `${ring} font-semibold`;

/**
 * The names of all techniques, by difficulty. Each leads to its lesson. On a
 * phone the names go on under their difficulty where a row is full: a column of
 * its own would take the list more rows than half of a small window has.
 */
function TechniquesList({
  texts,
  lang,
  lessonId,
  onTechnique,
}: {
  texts: Texts;
  lang: Lang;
  /** The id of the lesson of a technique. */
  lessonId: (technique: Technique) => string;
  onTechnique: (technique: Technique) => void;
}) {
  const listId = useId();
  return (
    <nav
      aria-label={HINT_TEXTS[lang].techniquesList}
      className="mt-2 -mx-1 text-[13px]"
    >
      {DIFFICULTIES.map((difficulty) => (
        <div
          key={difficulty}
          role="group"
          aria-labelledby={`${listId}-${difficulty}`}
          className="flex flex-wrap items-center gap-x-1"
        >
          <span
            id={`${listId}-${difficulty}`}
            className="pl-1 text-xs font-bold text-gray-600 sm:w-20 dark:text-slate-400"
          >
            {texts.difficulties[difficulty]}
          </span>
          {LADDER.filter((rung) => rung.difficulty === difficulty).map(
            ({ technique }) => (
              <a
                key={technique}
                href={`#${lessonId(technique)}`}
                // The address of the page is that of the host.
                onClick={(event) => {
                  event.preventDefault();
                  onTechnique(technique);
                }}
                className={`${ring} flex min-h-10 min-w-10 touch-manipulation items-center px-1 text-blue-700 underline hover:text-blue-900 dark:text-blue-400 dark:hover:text-blue-300`}
              >
                {techniqueName(technique, lang)}
              </a>
            ),
          )}
        </div>
      ))}
    </nav>
  );
}

/**
 * What a technique is, with a picture and what a hint would say of it. Where a
 * number can be split, the lesson that teaches the same count says so.
 */
function Lesson({
  technique,
  assist,
  texts,
  lang,
}: {
  technique: Technique;
  assist: Assist;
  texts: Texts;
  lang: Lang;
}) {
  const { puzzle, board, step } = EXAMPLES[technique];
  const marks = marksOf(puzzle, board);
  const { lessons, splitLesson } = HINT_TEXTS[lang];
  const paragraphs = [...lessons[technique]];
  if (technique === "line-colours" && assist === "hint") {
    paragraphs.push(splitLesson);
  }
  return (
    <div className="pb-3">
      {paragraphs.map((paragraph, i) => (
        <p key={i} className={i === 0 ? undefined : "mt-1.5"}>
          {paragraph}
        </p>
      ))}
      <figure className="mt-2 flex flex-col items-center gap-x-4 gap-y-1 sm:flex-row">
        {/* A what-if has numbers on its marks, which have to be readable. */}
        <div className={`shrink-0 ${puzzle.n > 4 ? "w-64" : "w-44"}`}>
          <BoardView
            puzzle={puzzle}
            board={board}
            derived={derive(puzzle, marks, { autoCrosses: false })}
            highlight={hintPicture({ kind: "step", ...step }, puzzle, board)}
            label={texts.board(puzzle.n)}
          />
        </div>
        <figcaption className="text-xs leading-snug text-gray-600 dark:text-slate-400">
          <TextLines text={sentenceText(step, puzzle, board, lang)} />
        </figcaption>
      </figure>
    </div>
  );
}
