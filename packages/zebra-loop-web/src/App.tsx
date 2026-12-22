import { useEffect, useState } from "react";
import { PuzzleApp, type Lang } from "zebra-loop-player";
import { FixtureEngine } from "./engine/fixture-engine";
import {
  dropFromUrl,
  langFromUrl,
  linkFromUrl,
  putLangInUrl,
  putPuzzleInUrl,
  takePuzzleFromUrl,
} from "./url";
import "zebra-loop-player/styles.css";

const LANGUAGES: { lang: Lang; name: string }[] = [
  { lang: "en", name: "English" },
  { lang: "ja", name: "日本語" },
];

/** What the page says around the app. */
const TEXTS: Record<
  Lang,
  { language: string; noPuzzle: string; standIn: string }
> = {
  en: {
    language: "Language",
    noPuzzle: "The link does not lead to a puzzle. Choose one here.",
    standIn:
      "This demo does not generate puzzles yet: it has one fixed puzzle per size, whatever the seed and the difficulty, and no hints.",
  },
  ja: {
    language: "言語",
    noPuzzle: "このリンクでは問題を開けません。ここで選んでください。",
    standIn:
      "このデモはまだ問題を自動で作れないため、シードや難易度に関係なく、サイズごとに決まった1問が出ます（ヒントもありません）。",
  },
};

/**
 * The web page around `<PuzzleApp>`. It brings the engine, keeps the parameters
 * of the puzzle and the language in the URL, and lets one change the language.
 */
function App() {
  const [engine] = useState(() => new FixtureEngine());
  const [link] = useState(linkFromUrl);
  // Whether to say that the link, though it speaks of a puzzle, names none.
  const [noPuzzle, setNoPuzzle] = useState(
    !link.request &&
      (link.invalid.length > 0 ||
        Object.values(link.parts).some((part) => part !== undefined)),
  );
  const [lang, setLang] = useState(langFromUrl);
  const texts = TEXTS[lang];

  useEffect(() => {
    document.documentElement.lang = lang;
  }, [lang]);

  useEffect(() => {
    if (link.invalid.length > 0) dropFromUrl(link.invalid);
  }, [link]);

  const choose = (chosen: Lang) => {
    setLang(chosen);
    putLangInUrl(chosen);
  };

  return (
    <div className="mx-auto max-w-2xl px-2 [--zebra-player-max-height:calc(100svh-2.75rem)] [@media(max-height:599px)]:max-w-4xl">
      {/* The player gets what this leaves of the height of the window, but for
          a little space under it. */}
      <header className="flex h-10 justify-end">
        <div role="group" aria-label={texts.language} className="flex">
          {LANGUAGES.map(({ lang: other, name }) => (
            <button
              key={other}
              type="button"
              lang={other}
              aria-pressed={other === lang}
              onClick={() => choose(other)}
              className="min-h-10 min-w-10 cursor-pointer touch-manipulation px-2 text-xs text-blue-700 underline aria-pressed:font-semibold aria-pressed:text-gray-900 aria-pressed:no-underline"
            >
              {name}
            </button>
          ))}
        </div>
      </header>
      <main>
        {noPuzzle && (
          <p
            role="status"
            className="mx-auto mb-3 max-w-md rounded-md bg-amber-100 px-3 py-2 text-center text-sm"
          >
            {texts.noPuzzle}
          </p>
        )}
        <PuzzleApp
          engine={engine}
          initialRequest={link.request}
          initialForm={link.parts}
          lang={lang}
          onGenerated={(n, seed, difficulty) => {
            putPuzzleInUrl(n, seed, difficulty);
            setNoPuzzle(false);
          }}
          onCleared={takePuzzleFromUrl}
        />
      </main>
      <footer className="mx-auto mt-6 max-w-md pb-4 text-center text-xs [word-break:auto-phrase] text-gray-600">
        {texts.standIn}
      </footer>
    </div>
  );
}

export default App;
