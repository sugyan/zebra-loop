import { useEffect, useState } from "react";
import { PuzzleApp, type Lang } from "zebra-loop-player";
import { FixtureEngine } from "./engine/fixture-engine";
import {
  langFromUrl,
  putLangInUrl,
  putPuzzleInUrl,
  requestFromUrl,
  takePuzzleFromUrl,
} from "./url";
import "zebra-loop-player/styles.css";

const LANGUAGES: { lang: Lang; name: string }[] = [
  { lang: "en", name: "English" },
  { lang: "ja", name: "日本語" },
];

/** What the page says around the app. */
const TEXTS: Record<Lang, { language: string; standIn: string }> = {
  en: {
    language: "Language",
    standIn:
      "This demo does not generate puzzles yet: it has one fixed puzzle per size, whatever the seed and the difficulty, and no hints.",
  },
  ja: {
    language: "言語",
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
  const [initialRequest] = useState(requestFromUrl);
  const [lang, setLang] = useState(langFromUrl);
  const texts = TEXTS[lang];

  useEffect(() => {
    document.documentElement.lang = lang;
  }, [lang]);

  const choose = (chosen: Lang) => {
    setLang(chosen);
    putLangInUrl(chosen);
  };

  return (
    <div className="mx-auto max-w-2xl px-2">
      <header className="flex justify-end">
        <div role="group" aria-label={texts.language} className="flex">
          {LANGUAGES.map(({ lang: other, name }) => (
            <button
              key={other}
              type="button"
              lang={other}
              aria-pressed={other === lang}
              onClick={() => choose(other)}
              className="min-h-7 cursor-pointer touch-manipulation px-2 text-xs text-blue-700 underline aria-pressed:font-semibold aria-pressed:text-gray-900 aria-pressed:no-underline"
            >
              {name}
            </button>
          ))}
        </div>
      </header>
      <main>
        <PuzzleApp
          engine={engine}
          initialRequest={initialRequest}
          lang={lang}
          onGenerated={putPuzzleInUrl}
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
