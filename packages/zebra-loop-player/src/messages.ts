import { HINT_TEXTS, type HintTexts } from "./hints/texts";
import { TEXTS, browserLang, type Lang, type Texts } from "./i18n";

/** Everything the player says, hints included. */
export interface Messages extends Texts {
  hints: HintTexts;
}

/**
 * The messages that come with the player, by language. A host that has its own
 * can start from them.
 */
export const MESSAGES: Record<Lang, Messages> = {
  en: { ...TEXTS.en, hints: HINT_TEXTS.en },
  ja: { ...TEXTS.ja, hints: HINT_TEXTS.ja },
};

/** What a component says. */
export interface Words {
  texts: Messages;
  /** The language that the component marks them with. */
  lang?: Lang;
}

/**
 * What a component says, by its props of these names: the messages of the host,
 * or else those of the language, which by default is that of the browser. Only
 * the host knows what language its own messages are in. Unless it passes that
 * too, the component marks them with none, and the one of the page holds.
 */
export function wordsOf(lang?: Lang, messages?: Messages): Words {
  if (messages) return { texts: messages, lang };
  const own = lang ?? browserLang();
  return { texts: MESSAGES[own], lang: own };
}
