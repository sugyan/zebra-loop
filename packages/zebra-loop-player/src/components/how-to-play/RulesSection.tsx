import { black8, tutorial6 } from "../../fixtures";
import type { Texts } from "../../messages/types";
import type { Puzzle, Solution } from "../../types";
import { BoardView } from "../BoardView";
import { SectionTitle } from "./SectionTitle";

/** The rules, with a puzzle before and after it is solved. */
export function RulesSection({
  texts,
  titleId,
}: {
  texts: Texts;
  titleId: string;
}) {
  const { rules } = texts;
  const { puzzle, solution } = tutorial6;
  return (
    <section>
      <SectionTitle id={titleId}>{rules.title}</SectionTitle>
      <ul className="flex list-disc flex-col gap-1.5 pl-5">
        {[rules.loop, rules.wall, rules.count, rules.noCount, rules.unique].map(
          (rule) => (
            <li key={rule}>{rule}</li>
          ),
        )}
      </ul>
      <div className="mt-4 grid justify-items-center gap-4 sm:grid-cols-2">
        <Picture
          puzzle={puzzle}
          caption={rules.example}
          label={texts.board(puzzle.n)}
        />
        <Picture
          puzzle={puzzle}
          loop={solution}
          caption={rules.exampleSolved}
          label={texts.board(puzzle.n)}
        />
      </div>
      <p className="mt-5 mb-3">{rules.black}</p>
      <div className="grid justify-items-center">
        <Picture
          puzzle={black8.puzzle}
          loop={black8.solution}
          caption={rules.blackExample}
          label={texts.board(black8.puzzle.n)}
          small
        />
      </div>
      <p className="mt-5">{rules.checkerboard}</p>
    </section>
  );
}

interface PictureProps {
  puzzle: Puzzle;
  loop?: Solution;
  caption: string;
  /** The accessible name of the board. */
  label: string;
  small?: boolean;
}

function Picture({ puzzle, loop, caption, label, small }: PictureProps) {
  return (
    <figure
      className={`flex w-full flex-col items-center gap-1 ${small ? "max-w-52" : "max-w-64"}`}
    >
      <BoardView puzzle={puzzle} loop={loop} label={label} />
      <figcaption className="text-center text-xs leading-snug text-gray-600 dark:text-slate-400">
        {caption}
      </figcaption>
    </figure>
  );
}
