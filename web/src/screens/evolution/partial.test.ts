import { expect, test } from 'vitest';
import type { Evolution } from '../../api/client';
import { cardsBeginning, cutEnds, partialMonths, type Card } from './partial';

const over = (months: string[], first?: string, last?: string, before: string[] = [], noChecking: string[] = []): Evolution => ({
  accounts_behind: [],
  months_before_card: before,
  months_without_checking: noChecking,
  points: months.map((month) => ({ month, income_cents: 0, spending_cents: 0, balance_cents: 0 })),
  first_movement_date: first,
  last_movement_date: last,
});
const MONTHS = ['2025-12', '2026-01', '2026-02', '2026-03'];
const DATA = [...MONTHS].reverse();
const card = (first?: string, last?: string): Card => ({ first_movement_date: first, last_movement_date: last });
type Behind = Evolution['accounts_behind'][number];
const behind = (account_type: Behind['account_type'], last_movement_date: string, in_doubt_from: string): Behind => ({
  account_id: last_movement_date,
  account_name: 'Conta',
  account_type,
  last_movement_date,
  in_doubt_from,
});
/** Every month, with the notes and what is drawn as incomplete: `*` everything, `-` what was spent. */
const seen = (evolution: Evolution, cards: Card[], withData = DATA) =>
  evolution.points.map(({ month }) => {
    const { everything, purchases, note } = partialMonths(evolution, cutEnds(evolution, withData), cards)(month);
    return [everything ? '*' : purchases ? '-' : '', note].filter(Boolean).join(' ');
  });

test('only the ends of the data can be cut, and not those of the range chosen', () => {
  expect(cutEnds(over(MONTHS, '2025-12-03', '2026-03-14'), DATA)).toEqual({ first: '2025-12-03', last: '2026-03-14' });
  expect(cutEnds(over(MONTHS, '2025-12-01', '2026-03-14'), DATA)).toEqual({ first: undefined, last: '2026-03-14' });
  expect(cutEnds(over(MONTHS, '2025-12-01', '2026-03-31'), DATA)).toEqual({ first: undefined, last: undefined });
  // January to February: there are movements before and after.
  expect(cutEnds(over(['2026-01', '2026-02'], '2026-01-05', '2026-02-20'), DATA)).toEqual({});
  expect(cutEnds(over(MONTHS), DATA)).toEqual({});
});

test('the line of a card is only where the months before it are in doubt, and can be seen', () => {
  const evolution = over(MONTHS, undefined, undefined, ['2025-12', '2026-01', '2026-02']);
  expect(
    cardsBeginning(evolution, [card('2026-02-20'), card(), card('2025-12-10'), card('2026-04-01'), card('2024-01-01')]),
  ).toEqual(['2026-02-20']);
  expect(cardsBeginning(evolution, [card('2026-03-01'), card('2026-01-02')])).toEqual(['2026-01-02', '2026-03-01']);
  expect(cardsBeginning(over(MONTHS), [card('2026-02-20')])).toEqual([]);
  expect(cardsBeginning(over([]), [card('2026-03-01')])).toEqual([]);
});

test('what is missing in each month, in words', () => {
  const evolution = over(MONTHS, '2025-12-03', '2026-03-14', ['2025-12', '2026-01', '2026-02']);
  expect(seen(evolution, [card('2026-02-20', '2026-03-14')])).toEqual([
    '* desde 03/12 · sem compras do cartão',
    '- sem compras do cartão',
    '- cartão desde 20/02',
    '* até 14/03',
  ]);
  expect(partialMonths(evolution, {}, [])('2030-01')).toEqual({ everything: false, purchases: false });
});

test('with one card there and another still to begin, it is the other that is missing', () => {
  const evolution = over(MONTHS, undefined, undefined, ['2025-12', '2026-01', '2026-02']);
  expect(seen(evolution, [card('2026-01-05'), card('2026-03-02')])).toEqual([
    '- sem compras do cartão',
    '- cartão desde 05/01 · sem compras de outro cartão',
    '- sem compras de outro cartão',
    'cartão desde 02/03',
  ]);
  // A card that ended before is not there either.
  expect(seen(evolution, [card('2024-01-01', '2024-06-30'), card('2026-01-02')])[0]).toBe('- sem compras do cartão');
});

test('SP-020 version 3: a card that takes the place of another marks nothing, by note, drawing or line', () => {
  const replaced = [card('2025-01-02', '2026-01-30'), card('2026-02-20')];
  expect(seen(over(MONTHS), replaced)).toEqual(['', '', '', '']);
  expect(cardsBeginning(over(MONTHS), replaced)).toEqual([]);
  // A bill nobody answers near it: the months told are marked, and no other.
  const doubt = over(MONTHS, undefined, undefined, ['2026-01', '2026-02']);
  expect(seen(doubt, replaced)).toEqual(['', '- sem compras de outro cartão', '- cartão desde 20/02', '']);
  expect(cardsBeginning(doubt, replaced)).toEqual(['2026-02-20']);
});

test('SP-020/TC-7: the range can end before the card begins; its own month is whole when only the application says so', () => {
  const start = over(['2025-12', '2026-01'], undefined, undefined, ['2025-12', '2026-01']);
  expect(seen(start, [card('2026-03-20')])).toEqual(['- sem compras do cartão', '- sem compras do cartão']);
  const march = (day: string, before: string[]) => seen(over(MONTHS, undefined, undefined, before), [card(day)]).at(-1);
  expect(march('2026-03-07', ['2025-12', '2026-01', '2026-02'])).toBe('cartão desde 07/03');
  expect(march('2026-03-08', [...MONTHS])).toBe('- cartão desde 08/03');
});

test('a card in the first month of all: said when days are missing, and once when it is where everything begins', () => {
  expect(seen(over(MONTHS), [card('2025-12-05')])[0]).toBe('');
  expect(seen(over(MONTHS, undefined, undefined, ['2025-12']), [card('2025-12-12')])[0]).toBe('- cartão desde 12/12');
  expect(seen(over(MONTHS, '2025-12-12', undefined, ['2025-12']), [card('2025-12-12')])[0]).toBe('* desde 12/12');
});

test('SP-020/TC-1, TC-3: a card that stopped, from the month in doubt on; what came in is whole', () => {
  const stopped = (last: string, from: string) => ({
    ...over(MONTHS),
    accounts_behind: [behind('credit_card', last, from)],
  });
  const one = [card('2025-01-02', '2026-01-30')];
  expect(seen(stopped('2026-01-30', '2026-02'), one)).toEqual(['', '', '- sem compras do cartão', '- sem compras do cartão']);
  expect(seen(stopped('2026-01-20', '2026-01'), one).slice(1, 3)).toEqual(['- cartão até 20/01', '- sem compras do cartão']);
  // Another card is still there in February, and not in March.
  expect(seen(stopped('2026-01-30', '2026-02'), [...one, card('2025-01-02', '2026-02-27')]).slice(2)).toEqual([
    '- sem compras de outro cartão',
    '- sem compras do cartão',
  ]);
  expect(partialMonths(stopped('2026-01-20', '2026-01'), {}, one)('2026-01').noteOfIncome).toBeUndefined();
});

test('SP-020/TC-4: a checking account that stopped leaves everything in doubt, also with an income category', () => {
  const evolution: Evolution = {
    ...over(MONTHS, '2025-12-01', '2026-03-14'),
    accounts_behind: [behind('checking', '2026-02-10', '2026-02'), behind('credit_card', '2026-01-30', '2026-02')],
  };
  const cards = [card('2025-01-02', '2026-01-30')];
  expect(seen(evolution, cards)).toEqual([
    '',
    '',
    '* conta à ordem até 10/02 · sem compras do cartão',
    '* até 14/03 · sem movimentos de uma conta à ordem · sem compras do cartão',
  ]);
  const of = partialMonths(evolution, cutEnds(evolution, DATA), cards);
  expect(MONTHS.map((month) => of(month).noteOfIncome)).toEqual([
    undefined,
    undefined,
    'conta à ordem até 10/02',
    'até 14/03 · sem movimentos de uma conta à ordem',
  ]);
});

test('SP-021/TC-5: a month in the middle without the checking account leaves everything in doubt, said once', () => {
  const evolution = over(MONTHS, undefined, undefined, [], ['2026-01', '2026-02']);
  const cards = [card('2025-01-02', '2026-03-30')];
  expect(seen(evolution, cards)).toEqual(['', '* sem movimentos da conta à ordem', '* sem movimentos da conta à ordem', '']);
  expect(partialMonths(evolution, {}, cards)('2026-01').noteOfIncome).toBe('sem movimentos da conta à ordem');
  // With one that stopped before too: there is none, and that says it all.
  const stopped = { ...evolution, accounts_behind: [behind('checking', '2025-12-10', '2025-12')] };
  expect(seen(stopped, cards)).toEqual([
    '* conta à ordem até 10/12',
    '* sem movimentos da conta à ordem',
    '* sem movimentos da conta à ordem',
    '* sem movimentos de uma conta à ordem',
  ]);
});
