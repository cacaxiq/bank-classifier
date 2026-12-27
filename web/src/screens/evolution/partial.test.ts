import { expect, test } from 'vitest';
import type { Evolution } from '../../api/client';
import { cardsBeginning, cutEnds, partialMonths } from './partial';

const over = (months: string[], first?: string, last?: string): Evolution => ({
  points: months.map((month) => ({ month, income_cents: 0, spending_cents: 0, balance_cents: 0 })),
  first_movement_date: first,
  last_movement_date: last,
});
const MONTHS = ['2025-12', '2026-01', '2026-02', '2026-03'];
const DATA = [...MONTHS].reverse();

test('only the ends of the data can be cut, and not those of the range chosen', () => {
  expect(cutEnds(over(MONTHS, '2025-12-03', '2026-03-14'), DATA)).toEqual({ first: '2025-12-03', last: '2026-03-14' });
  expect(cutEnds(over(MONTHS, '2025-12-01', '2026-03-14'), DATA)).toEqual({ first: undefined, last: '2026-03-14' });
  expect(cutEnds(over(MONTHS, '2025-12-01', '2026-03-31'), DATA)).toEqual({ first: undefined, last: undefined });
  // January to February: there are movements before and after.
  expect(cutEnds(over(['2026-01', '2026-02'], '2026-01-05', '2026-02-20'), DATA)).toEqual({});
  expect(cutEnds(over(MONTHS), DATA)).toEqual({});
});

test('a card that begins in the first month of the range, or outside it, has nothing before it to tell apart', () => {
  const { points } = over(MONTHS);
  expect(cardsBeginning(points, ['2026-02-20', undefined, '2025-12-10', '2026-04-01', '2024-01-01'])).toEqual(['2026-02-20']);
  expect(cardsBeginning(points, ['2026-03-01', '2026-01-02'])).toEqual(['2026-01-02', '2026-03-01']);
  expect(cardsBeginning([], ['2026-03-01'])).toEqual([]);
});

test('what is missing in each month, in words', () => {
  const evolution = over(MONTHS, '2025-12-03', '2026-03-14');
  const of = partialMonths(evolution, cutEnds(evolution, DATA), ['2026-02-20']);
  expect(MONTHS.map(of)).toEqual([
    { days: 'desde 03/12', card: true, note: 'desde 03/12 · sem compras do cartão' },
    { days: undefined, card: true, note: 'sem compras do cartão' },
    { days: undefined, card: false, note: 'cartão desde 20/02' },
    { days: 'até 14/03', card: false, note: 'até 14/03' },
  ]);
  expect(of('2030-01')).toEqual({ card: false });
});

test('with one card there and another still to begin, it is the other that is missing', () => {
  const evolution = over(MONTHS);
  const noteOf = (days: string[]) => MONTHS.map((month) => partialMonths(evolution, {}, days)(month).note);
  expect(noteOf(['2026-01-05', '2026-03-02'])).toEqual([
    'sem compras do cartão',
    'cartão desde 05/01 · falta outro cartão',
    'falta outro cartão',
    'cartão desde 02/03',
  ]);
  expect(noteOf(['2024-01-01', '2026-01-02'])[0]).toBe('falta outro cartão');
});
