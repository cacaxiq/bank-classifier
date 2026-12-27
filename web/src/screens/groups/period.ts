// The three ways of saying of which months the groups are.
import type { GroupsOf } from './address';

export const PERIODS = ['month', 'range', 'all'] as const;
export type Period = (typeof PERIODS)[number];
type Months = Pick<GroupsOf, 'from' | 'to'>;

/** `asRange`: she asked for a range, and its ends are still the same month. */
export function periodOf({ from, to }: Months, asRange: boolean): Period {
  if (from === undefined && to === undefined) {
    return 'all';
  }
  return from === to && !asRange ? 'month' : 'range';
}

/** Both ends of what is chosen; one that is missing goes to the end of the data. */
export function endsOf(
  { from, to }: Months,
  /** Those with data, the newest first. */
  months: readonly string[],
): { from: string; to: string } | undefined {
  const [newest, oldest] = [months[0], months.at(-1)];
  const [first, last] = [from ?? oldest, to ?? newest];
  if (first === undefined || last === undefined) {
    return undefined;
  }
  return first > last ? { from: from ?? last, to: to ?? first } : { from: first, to: last };
}

/**
 * The months to show when she changes the way: a range starts at what is
 * already shown, so that nothing changes until she moves an end; a month is
 * the last one of what is shown that has movements.
 */
export function monthsFor(period: Period, shown: Months, months: readonly string[]): Months {
  const ends = endsOf(shown, months);
  if (period === 'all' || !ends) {
    return { from: undefined, to: undefined };
  }
  if (period === 'range') {
    return ends;
  }
  const month = months.find((one) => one >= ends.from && one <= ends.to) ?? months[0]!;
  return { from: month, to: month };
}
