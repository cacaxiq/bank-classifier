// The months of "Evolução": what can be chosen, and what each choice means.
import { formatCount, formatMoney } from '../../format';

/** The most the application compares at once. */
export const MOST_MONTHS = 60;

export type Range = { from: string; to: string };

const numberOf = (month: string) => Number(month.slice(0, 4)) * 12 + Number(month.slice(5)) - 1;
const monthOf = (number: number) => `${String(Math.floor(number / 12)).padStart(4, '0')}-${String((number % 12) + 1).padStart(2, '0')}`;

export const lengthOf = ({ from, to }: Range) => numberOf(to) - numberOf(from) + 1;

/**
 * Every month that can be an end, the newest first: those with data, the
 * empty ones between them and the two in use. A gap of more months than can be
 * compared is left out: no range could cross it, and one wrong date in a file
 * would otherwise make a list of thousands.
 */
export function monthsToChoose(withData: readonly string[], inUse?: Range): string[] {
  const all = withData.flatMap((month, index) => {
    const newer = withData[index - 1];
    const between = newer === undefined ? 0 : numberOf(newer) - numberOf(month) - 1;
    const gap = between > MOST_MONTHS ? 0 : between;
    return [...Array.from({ length: gap }, (_, back) => monthOf(numberOf(newer!) - 1 - back)), month];
  });
  // A range can begin inside a gap that was left out.
  return inUse ? [...new Set([...all, inUse.from, inUse.to])].sort().reverse() : all;
}

/**
 * What an address asks for, when it can be shown. An end outside the data, or
 * more months than can be compared, was typed by hand: it is as if no month
 * was there, and the default range is a valid one.
 */
export function rangeWithin(withData: readonly string[], { from, to }: { from?: string; to?: string }): { from?: string; to?: string } {
  const [last, first] = [withData[0], withData.at(-1)];
  if (first === undefined || last === undefined) {
    return {};
  }
  const outside = [from, to].some((month) => month !== undefined && (month < first || month > last));
  // Without the other end, it goes to the most recent.
  const tooLong = from !== undefined && lengthOf({ from, to: to ?? last }) > MOST_MONTHS;
  return outside || tooLong ? {} : { from, to };
}

/** With one end changed, the other moves to the same month when it would be on the wrong side of it. */
export function withEnd({ from, to }: Range, end: keyof Range, month: string): Range {
  return end === 'from'
    ? { from: month, to: to < month ? month : to }
    : { from: from > month ? month : from, to: month };
}

/** Whether the date is the last of its month. */
export function isLastDay(date: string): boolean {
  const [year, month, day] = date.split('-').map(Number);
  // The day before the first of the next month.
  const last = new Date(Date.UTC(2000, month!, 0));
  last.setUTCFullYear(year!, month!, 0);
  return day === last.getUTCDate();
}

/** A difference in cents: `+12,00 €`, `-5,50 €`, `0,00 €`. */
export const formatDifference = (cents: number) => `${cents > 0 ? '+' : ''}${formatMoney(cents)}`;

/** A difference in basis points as a whole percentage: `+10%`, `-3%`, `0%`. */
export function formatVariation(basisPoints: number): string {
  // Halves go away from zero, up and down alike.
  const percent = Math.round(Math.abs(basisPoints) / 100);
  const sign = percent === 0 ? '' : basisPoints > 0 ? '+' : '-';
  return `${sign}${formatCount(percent)}%`;
}
