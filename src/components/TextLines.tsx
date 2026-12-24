import { Fragment } from "react";

/** The number of a round at the start of its line: in a circle, or "10.". */
const ROUND = /^(?:[\u2460-\u2473]|\d+\.) /;

/**
 * The text of a hint, line by line. That of a what-if has several lines, one for
 * each round among them. These hang on their numbers, so that a round that wraps
 * is still seen as one.
 *
 * Every line is a block, and the line breaks stay between them, where they show
 * nothing: the text of the element is the sentence, letter by letter, and so is
 * what one copies.
 */
export function TextLines({ text }: { text: string }) {
  const lines = text.split("\n");
  if (lines.length === 1) return text;
  return lines.map((line, i) => {
    const number = ROUND.exec(line)?.[0];
    return (
      <Fragment key={i}>
        {i > 0 && "\n"}
        <span
          data-round={number && ""}
          className={`block ${i > 0 ? "mt-0.5" : ""} ${number ? "pl-[1.6em] -indent-[1.6em]" : ""}`}
        >
          {number ? (
            <>
              <span className="inline-block w-[1.6em] indent-0 whitespace-pre">
                {number}
              </span>
              {line.slice(number.length)}
            </>
          ) : (
            line
          )}
        </span>
      </Fragment>
    );
  });
}
