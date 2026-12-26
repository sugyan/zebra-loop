import { en } from "./en";
import { ja } from "./ja";
import type { Messages } from "./types";

/** The languages of the player. */
export type Lang = "en" | "ja";

/** The language of the browser where the player speaks it, else English. */
export function browserLang(): Lang {
  const language = typeof navigator === "undefined" ? "" : navigator.language;
  return language?.toLowerCase().startsWith("ja") ? "ja" : "en";
}

/**
 * The messages that come with the player, by language. A host that has its own
 * can start from them.
 */
export const MESSAGES: Record<Lang, Messages> = { en, ja };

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
