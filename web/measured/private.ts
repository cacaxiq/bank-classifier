// What a person put into the product, looked for in what the product wrote.

/** Which of these texts are there, whatever the case. Amounts and other numbers only as a whole number. */
export function foundIn(written: string, texts: readonly string[]): string[] {
  const all = written.toLowerCase();
  return texts.filter((text) => {
    const wanted = text.toLowerCase();
    if (!/^[\d.,\s\u00a0]+$/.test(wanted)) {
      return all.includes(wanted);
    }
    // `1.20` is not in `17:03:01.205` nor in `2026.1.20`.
    const escaped = wanted.replace(/[.]/g, '\\.');
    return new RegExp(`(?<![\\d.,:])${escaped}(?![\\d.,:])`).test(all);
  });
}

/** Each amount as a file, a form or a screen can write it. */
export const amountsAsWritten = (cents: readonly number[]): string[] => [
  ...new Set(
    cents.flatMap((amount) => {
      const [whole, rest] = (Math.abs(amount) / 100).toFixed(2).split('.') as [string, string];
      const inGroups = (sign: string) => whole.replace(/\B(?=(\d{3})+$)/g, sign);
      return [`${whole}.${rest}`, `${whole},${rest}`, `${inGroups('.')},${rest}`, `${inGroups(' ')},${rest}`, `${inGroups('\u00a0')},${rest}`];
    }),
  ),
];
