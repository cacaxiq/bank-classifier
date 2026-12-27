// Which months of "Evolução" do not have everything, and so look cheaper, or
// better, than they were.
import type { Evolution } from '../../api/client';
import { fillText } from '../../format';
import { messages } from '../../messages';
import { isLastDay } from './range';

const copy = messages.evolution.partial;

/** What is missing in a month, and how it is said beside its name. */
export type Partial = {
  /** Days are missing: every figure can be higher. `até 14/03` */
  days?: string;
  /** Purchases of a card are missing: only what was spent can be higher. */
  card: boolean;
  /** Everything there is to know of what was spent. `até 14/03 · cartão desde 02/03` */
  note?: string;
};
const WHOLE: Partial = { card: false };
const SEPARATOR = ' · ';
const joined = (...parts: (string | false | undefined)[]) => parts.filter(Boolean).join(SEPARATOR) || undefined;

/** `14/03`: the month beside it has the year. */
const dayOf = (date: string) => date.slice(5).split('-').reverse().join('/');

/** The ends of what was imported that are inside a month: only they can be cut. */
export function cutEnds(
  { points, first_movement_date: first, last_movement_date: last }: Evolution,
  /** Every month with data, the newest first. */
  withData: readonly string[],
): { first?: string; last?: string } {
  const [from, to] = [points[0]?.month, points.at(-1)?.month];
  return {
    // Inside the data, the month before or after shows that nothing was cut.
    first: first !== undefined && from === withData.at(-1) && !first.endsWith('-01') ? first : undefined,
    last: last !== undefined && to === withData[0] && !isLastDay(last) ? last : undefined,
  };
}

/** The first day of each card that begins inside the range, the oldest first. */
export const cardsBeginning = (points: Evolution['points'], firstDays: readonly (string | undefined)[]): string[] =>
  firstDays
    .filter((day): day is string => day !== undefined)
    .filter((day) => day.slice(0, 7) > (points[0]?.month ?? '') && day.slice(0, 7) <= (points.at(-1)?.month ?? ''))
    .sort();

/** What is missing in each month of the range. */
export function partialMonths(
  { points }: Evolution,
  ends: ReturnType<typeof cutEnds>,
  /** The first day of each card that counts here. */
  firstDays: readonly (string | undefined)[],
): (month: string) => Partial {
  const cards = cardsBeginning(points, firstDays);
  const known = new Map(
    points.map(({ month }): [string, Partial] => {
      const days = joined(
        ends.first?.startsWith(month) && fillText(copy.from, { date: dayOf(ends.first) }),
        ends.last?.startsWith(month) && fillText(copy.until, { date: dayOf(ends.last) }),
      );
      const card = cards.some((day) => day.slice(0, 7) > month);
      const begins = cards.find((day) => day.startsWith(month));
      const another = firstDays.some((day) => day !== undefined && day.slice(0, 7) <= month);
      const note = joined(
        days,
        begins && fillText(copy.cardFrom, { date: dayOf(begins) }),
        card && (another ? copy.withoutOther : copy.withoutCard),
      );
      return [month, { days, card, note }];
    }),
  );
  return (month) => known.get(month) ?? WHOLE;
}
