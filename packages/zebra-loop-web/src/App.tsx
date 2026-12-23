import { useEffect, useRef, useState, type CSSProperties } from "react";
import {
  PuzzleApp,
  type Difficulty,
  type Lang,
  type ZebraLoopEngine,
} from "zebra-loop-player";
import { Notice } from "./Notice";
import {
  dropFromUrl,
  langFromUrl,
  linkFromUrl,
  putLangInUrl,
  putPuzzleInUrl,
  putVersionInUrl,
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
  { language: string; noPuzzle: string; otherVersion: string; close: string }
> = {
  en: {
    language: "Language",
    noPuzzle: "This link does not lead to a puzzle.",
    otherVersion:
      "The generator has changed since this link was made, so this may be a different puzzle.",
    close: "Close",
  },
  ja: {
    language: "言語",
    noPuzzle: "このリンクでは問題を開けません。",
    otherVersion:
      "リンクの作成後に問題の作り方が変わったため、元の問題とは違うかもしれません。",
    close: "閉じる",
  },
};

/** The engine of the page, which also knows the version of its generator. */
export interface AppEngine extends ZebraLoopEngine {
  generatorVersion(): Promise<number>;
}

/** What there is to say about the link that the page was opened with. */
type LinkNotice =
  /** It speaks of a puzzle, but names none. */
  | { kind: "noPuzzle" }
  /** It is from another version of the generator than this one. */
  | { kind: "otherVersion"; version: number };

/**
 * The storage of this tab, which a reload leaves as it is. To read it throws
 * where the browser blocks it; the game is then not kept.
 */
function tabStorage(): Storage | undefined {
  try {
    return window.sessionStorage;
  } catch {
    return undefined;
  }
}

/**
 * The web page around `<PuzzleApp>`. It brings the storage for the game, keeps
 * the parameters of the puzzle and the language in the URL, and lets one change
 * the language.
 */
function App({ engine }: { engine: AppEngine }) {
  const [storage] = useState(tabStorage);
  const [link] = useState(linkFromUrl);
  const [notice, setNotice] = useState<LinkNotice | null>(
    !link.request &&
      (link.invalid.length > 0 ||
        Object.values(link.parts).some((part) => part !== undefined))
      ? { kind: "noPuzzle" }
      : null,
  );
  const [noticeHeight, setNoticeHeight] = useState(0);
  // Changes whenever another puzzle, or none, is on the screen.
  const turnRef = useRef(0);
  const [lang, setLang] = useState(langFromUrl);
  const texts = TEXTS[lang];

  useEffect(() => {
    document.documentElement.lang = lang;
  }, [lang]);

  useEffect(() => {
    if (link.invalid.length > 0) dropFromUrl(link.invalid);
  }, [link]);

  useEffect(() => {
    if (!link.request || link.version === null) return;
    let gone = false;
    engine.generatorVersion().then(
      (version) => {
        if (gone || String(version) === link.version) return;
        setNotice({ kind: "otherVersion", version });
      },
      // The puzzle has failed as well then, and the app says so.
      () => {},
    );
    return () => {
      gone = true;
    };
  }, [engine, link]);

  const onGenerated = async (
    n: number,
    seed: string,
    difficulty: Difficulty,
  ) => {
    setNotice(null);
    putPuzzleInUrl(n, seed, difficulty);
    const turn = ++turnRef.current;
    const version = await engine.generatorVersion().catch(() => null);
    if (version !== null && turn === turnRef.current) putVersionInUrl(version);
  };

  const onCleared = () => {
    turnRef.current++;
    setNotice(null);
    takePuzzleFromUrl();
  };

  const choose = (chosen: Lang) => {
    setLang(chosen);
    putLangInUrl(chosen);
  };

  return (
    <div
      className="mx-auto max-w-2xl px-2 [--zebra-player-max-height:calc(100svh-2.75rem-var(--notice-height))] [@media(max-height:599px)]:max-w-4xl"
      style={{ "--notice-height": `${noticeHeight}px` } as CSSProperties}
    >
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
              className="min-h-10 min-w-10 cursor-pointer touch-manipulation px-2 text-xs text-blue-700 underline aria-pressed:font-semibold aria-pressed:text-gray-900 aria-pressed:no-underline dark:text-blue-400 dark:aria-pressed:text-slate-100"
            >
              {name}
            </button>
          ))}
        </div>
      </header>
      <main className="pb-4">
        {notice && (
          <Notice onHeight={setNoticeHeight}>
            <p
              role="status"
              className={
                notice.kind === "noPuzzle"
                  ? "px-3 py-1 text-center text-sm [word-break:auto-phrase]"
                  : "py-1 pl-3 text-xs [word-break:auto-phrase]"
              }
            >
              {texts[notice.kind]}
            </p>
            {notice.kind === "otherVersion" && (
              <button
                type="button"
                aria-label={texts.close}
                onClick={() => {
                  setNotice(null);
                  // From now on the link is for the puzzle that is shown.
                  putVersionInUrl(notice.version);
                }}
                className="size-10 shrink-0 cursor-pointer touch-manipulation text-xl"
              >
                <span aria-hidden="true">×</span>
              </button>
            )}
          </Notice>
        )}
        <PuzzleApp
          engine={engine}
          initialRequest={link.request}
          initialForm={link.parts}
          storage={storage}
          lang={lang}
          onGenerated={onGenerated}
          onCleared={onCleared}
        />
      </main>
    </div>
  );
}

export default App;
