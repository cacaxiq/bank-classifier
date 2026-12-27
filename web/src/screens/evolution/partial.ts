// Which months of "Evolução" do not have everything, and so look cheaper, or
// better, than they were. Which accounts stopped before the others is told by
// the application; here it is only put beside each month.
import type { Account, Evolution } from '../../api/client';
import { fillText } from '../../format';
import { messages } from '../../messages';
import { isLastDay } from './range';

const copy = messages.evolution.partial;

/** What is missing in a month, and how it is said beside its name. */
export type Partial = {
  /** Movements of every kind are missing: every figure can be higher. */
  everything: boolean;
  /** Purchases of a card are missing: only what was spent can be higher. */
  purchases: boolean;
  /** Everything there is to know of the month. `até 14/03 · cartão desde 02/03` */
  note?: string;
  /** The same without what is of a card: what came in is whole without it. */
  noteOfIncome?: string;
};
/** When a card starts and stops: only one with movements has the two days. */
export type Card = Pick<Account, 'first_movement_date' | 'last_movement_date'>;

const WHOLE: Partial = { everything: false, purchases: false };
const SEPARATOR = ' · ';
const joined = (...parts: (string | false | undefined)[]) => parts.filter(Boolean).join(SEPARATOR) || undefined;

/** `14/03`: the month beside it has the year. */
const dayOf = (date: string) => date.slice(5).split('-').reverse().join('/');
const monthOf = (date: string) => date.slice(0, 7);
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

const isDay = (day: string | undefined): day is string => day !== undefined;

/**
 * The first day of each card that begins inside the range after a month that
 * may lack its purchases, the oldest first. One that takes the place of
 * another has nothing before it to tell apart.
 */
export const cardsBeginning = ({ points, months_before_card: before }: Evolution, cards: readonly Card[]): string[] =>
  cards
    .map(({ first_movement_date }) => first_movement_date)
    .filter(isDay)
    .filter((day) => {
      const at = points.findIndex(({ month }) => month === monthOf(day));
      return at > 0 && before.includes(points[at - 1]!.month);
    })
    .sort();

/** What is missing in each month of the range. */
export function partialMonths(
  evolution: Evolution,
  ends: ReturnType<typeof cutEnds>,
  /** Those whose purchases count here. */
  cards: readonly Card[],
): (month: string) => Partial {
  const { points, accounts_behind: behind, months_before_card: before, months_without_checking: noChecking } = evolution;
  const beginning = cardsBeginning(evolution, cards);
  const firstDays = cards
    .map(({ first_movement_date }) => first_movement_date)
    .filter(isDay)
    // It is where everything begins, and that is already said.
    .filter((day) => day !== ends.first)
    .sort();
  /** Those of this type in doubt in the month: still with movements in it, or stopped before. */
  const stopped = (type: Account['type'], month: string) => {
    const inDoubt = behind.filter((one) => one.account_type === type && month >= one.in_doubt_from);
    const until = inDoubt.filter(({ last_movement_date }) => monthOf(last_movement_date) === month);
    return {
      until: until.map(({ last_movement_date }) =>
        fillText(copy.accountUntil[type], { date: dayOf(last_movement_date) }),
      ),
      gone: until.length < inDoubt.length,
    };
  };
  const known = new Map(
    points.map(({ month }): [string, Partial] => {
      const days = joined(
        ends.first?.startsWith(month) && fillText(copy.from, { date: dayOf(ends.first) }),
        ends.last?.startsWith(month) && fillText(copy.until, { date: dayOf(ends.last) }),
      );
      const checking = stopped('checking', month);
      // None of them says more than one of them.
      const gone = noChecking.includes(month)
        ? copy.withoutAnyChecking
        : checking.gone && copy.withoutChecking;
      const noteOfIncome = joined(days, ...checking.until, gone);

      const begins = firstDays.findLast((day) => monthOf(day) === month);
      const card = stopped('credit_card', month);
      const inDoubt = before.includes(month);
      const hereBegins = cards.some(({ first_movement_date: first }) => first?.startsWith(month));
      // In the month where one begins, the doubt is of its first days, or of another that is still to begin.
      const without =
        card.gone || (inDoubt && (!hereBegins || beginning.some((day) => monthOf(day) > month)));
      const another = cards.some(
        ({ first_movement_date: first, last_movement_date: last }) =>
          first !== undefined && monthOf(first) <= month && (last === undefined || monthOf(last) >= month),
      );
      const note = joined(
        noteOfIncome,
        // Without a doubt in it or before it there is nothing to tell apart.
        begins !== undefined &&
          (inDoubt || beginning.includes(begins)) &&
          fillText(copy.cardFrom, { date: dayOf(begins) }),
        ...card.until,
        without && (another ? copy.withoutOther : copy.withoutCard),
      );
      return [
        month,
        {
          everything: noteOfIncome !== undefined,
          purchases: inDoubt || without || card.until.length > 0,
          note,
          noteOfIncome,
        },
      ];
    }),
  );
  return (month) => known.get(month) ?? WHOLE;
}
