import { expect, test } from 'vitest';
import { chooseMonth, monthOf, monthsBeside, monthsToChoose } from './months';

const MONTHS = ['2026-03', '2026-02', '2025-11'];

test('the month of the address, or nothing when it is not a month', () => {
  const read = (query: string) => monthOf(new URLSearchParams(query));
  expect(read('month=2026-03')).toBe('2026-03');
  for (const query of ['', 'month=', 'month=2026-13', 'month=2026-3', 'month=março', 'month=2026-03-01']) {
    expect(read(query)).toBeUndefined();
  }
});

test('without a month, the most recent with data', () => {
  expect(chooseMonth(MONTHS, undefined, false)).toBe('2026-03');
  expect(chooseMonth([], undefined, false)).toBeUndefined();
});

test('a month without data is shown as such, unless another account was chosen', () => {
  expect(chooseMonth(MONTHS, '2025-12', false)).toBe('2025-12');
  expect(chooseMonth(MONTHS, '2025-12', true)).toBe('2026-03');
  expect(chooseMonth(MONTHS, '2026-02', true)).toBe('2026-02');
});

test('the buttons go over the months without data, and nowhere at the ends', () => {
  expect(monthsBeside(MONTHS, '2026-02')).toEqual({ previous: '2025-11', next: '2026-03' });
  expect(monthsBeside(MONTHS, '2025-12')).toEqual({ previous: '2025-11', next: '2026-02' });
  expect(monthsBeside(MONTHS, '2026-03')).toEqual({ previous: '2026-02', next: undefined });
  expect(monthsBeside(MONTHS, '2025-11')).toEqual({ previous: undefined, next: '2026-02' });
  expect(monthsBeside(MONTHS, '2024-01')).toEqual({ previous: undefined, next: '2025-11' });
  expect(monthsBeside([], undefined)).toEqual({});
});

test('the list has the month shown in its place, also without data', () => {
  expect(monthsToChoose(MONTHS, '2025-12')).toEqual(['2026-03', '2026-02', '2025-12', '2025-11']);
  expect(monthsToChoose(MONTHS, '2026-02')).toEqual(MONTHS);
});
