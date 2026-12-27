// Which month the report shows, and where its buttons lead.

const isMonth = (text: string | null): text is string => text !== null && /^\d{4}-(0[1-9]|1[0-2])$/.test(text);

/** The month of an address, or nothing when it has none that can be read. */
export function monthOf(address: URLSearchParams): string | undefined {
  const text = address.get('month');
  return isMonth(text) ? text : undefined;
}

/**
 * The month to show: the one asked for, with or without movements, or the most
 * recent with data. With `orLatest`, one without movements gives way to it:
 * another account was chosen, and nobody asked for an empty month.
 */
export function chooseMonth(
  /** Those with data, the newest first. */
  months: readonly string[],
  asked: string | undefined,
  orLatest: boolean,
): string | undefined {
  return asked === undefined || (orLatest && !months.includes(asked)) ? months[0] : asked;
}

/** The nearest months with data on each side. */
export function monthsBeside(months: readonly string[], month: string | undefined) {
  if (month === undefined) {
    return {};
  }
  return {
    previous: months.find((one) => one < month),
    next: months.findLast((one) => one > month),
  };
}

/** Those with data and the one shown, which can have none: the newest first. */
export const monthsToChoose = (months: readonly string[], shown: string | undefined): string[] =>
  shown === undefined || months.includes(shown) ? [...months] : [...months, shown].sort().reverse();
