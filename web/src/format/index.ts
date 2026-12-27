import { messages } from '../messages';

// The only place that turns stored values into the text the person reads. The
// browser's own pt-PT format is not used: it does not group four digits.

const NO_BREAK_SPACE = '\u00a0';

function grouped(digits: string): string {
  return digits.replace(/\B(?=(\d{3})+$)/g, NO_BREAK_SPACE);
}

/** Cents as euros: `1 234,56 €`, `-45,10 €`. */
export function formatMoney(cents: number): string {
  const digits = String(Math.abs(cents)).padStart(3, '0');
  const sign = cents < 0 ? '-' : '';
  return `${sign}${grouped(digits.slice(0, -2))},${digits.slice(-2)}${NO_BREAK_SPACE}€`;
}

/** A number of things: `1 036`. */
export function formatCount(count: number): string {
  return grouped(String(count));
}

type Values = Readonly<Record<string, string>>;

/** Puts the values in the places a text of the catalogue marks: `{row}`. */
export function fillText(text: string, values: Values): string {
  return text.replace(/\{(\w+)\}/g, (place, name: string) => values[name] ?? place);
}

/** The singular or the plural of a text, with its `{count}`. */
export function formatCounted(
  count: number,
  forms: { readonly one: string; readonly other: string },
  values: Values = {},
): string {
  return fillText(count === 1 ? forms.one : forms.other, { ...values, count: formatCount(count) });
}

/** A part that is not of a whole with others, in basis points: `34%`, `<1%`, `120%`. */
export function formatShare(basisPoints: number): string {
  const percent = Math.round(basisPoints / 100);
  return percent === 0 && basisPoints > 0 ? '<1%' : `${percent}%`;
}

/**
 * The shares of one whole, in basis points, as whole percentages that add up
 * to 100: each is rounded down, and what is left goes to those that lost
 * most. One above zero that gets nothing is `<1%`. Undefined when the whole
 * is zero, and there are no shares.
 */
export function formatShares(basisPoints: readonly number[]): string[] | undefined {
  if (basisPoints.every((share) => share === 0)) {
    return undefined;
  }
  const down = basisPoints.map((share) => Math.floor(share / 100));
  const sum = (numbers: readonly number[]) => numbers.reduce((total, number) => total + number, 0);
  const left = Math.round(sum(basisPoints) / 100) - sum(down);
  const lost = (index: number) => basisPoints[index]! - down[index]! * 100;
  // The first of equals: the order of the lines is the one of the totals.
  const raised = new Set([...down.keys()].sort((a, b) => lost(b) - lost(a)).slice(0, left));
  return down.map((percent, index) => {
    const whole = raised.has(index) ? percent + 1 : percent;
    return whole === 0 && basisPoints[index]! > 0 ? '<1%' : `${whole}%`;
  });
}

/** The size of a file, rounded up: `38 kB`, `1,3 MB`. */
export function formatFileSize(bytes: number): string {
  const kilobytes = Math.ceil(bytes / 1024);
  if (kilobytes < 1024) {
    return `${kilobytes}${NO_BREAK_SPACE}kB`;
  }
  const tenths = String(Math.ceil((bytes * 10) / 1024 ** 2));
  return `${grouped(tenths.slice(0, -1))},${tenths.slice(-1)}${NO_BREAK_SPACE}MB`;
}

/** A stored date, `2026-03-05`, as `05/03/2026`. */
export function formatDate(date: string): string {
  return date.split('-').reverse().join('/');
}

/** A stored moment, `2026-03-05T09:07:00Z`, as `05/03/2026 09:07` where she is. */
export function formatDateTime(moment: string): string {
  const local = new Date(moment);
  const two = (number: number) => String(number).padStart(2, '0');
  const day = [two(local.getDate()), two(local.getMonth() + 1), String(local.getFullYear())].join('/');
  return `${day}${NO_BREAK_SPACE}${two(local.getHours())}:${two(local.getMinutes())}`;
}

/** The day of a stored moment, `05/03/2026`, where she is. */
export const formatDayOf = (moment: string): string => formatDateTime(moment).split(NO_BREAK_SPACE)[0]!;

/** A stored month, `2026-03`, as `março de 2026`. */
export function formatMonth(month: string): string {
  const [year, number] = month.split('-');
  return `${messages.months[Number(number) - 1]} de ${year}`;
}
