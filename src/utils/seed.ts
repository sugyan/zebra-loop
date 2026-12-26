/** The largest seed: the generator takes any 64-bit number. */
export const MAX_SEED = 2n ** 64n - 1n;

/**
 * The seed that a text names, typed or from a URL; `null` if it is no whole
 * number that the generator takes. Full-width digits, as a Japanese keyboard
 * may give them, count as digits.
 */
export function parseSeed(text: string): bigint | null {
  const digits = text.normalize("NFKC").trim();
  if (!/^[0-9]+$/.test(digits)) return null;
  const seed = BigInt(digits);
  return seed <= MAX_SEED ? seed : null;
}
