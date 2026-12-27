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

/** A stored date, `2026-03-05`, as `05/03/2026`. */
export function formatDate(date: string): string {
  return date.split('-').reverse().join('/');
}

/** A stored month, `2026-03`, as `março de 2026`. */
export function formatMonth(month: string): string {
  const [year, number] = month.split('-');
  return `${messages.months[Number(number) - 1]} de ${year}`;
}
