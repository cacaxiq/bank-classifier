import { expect, test } from 'vitest';
import { formatDifference, formatVariation, lengthOf, isLastDay, monthsToChoose, rangeWithin, withEnd } from './range';

test('every month between the first and the last with data can be chosen, the newest first', () => {
  expect(monthsToChoose(['2026-02', '2025-11'])).toEqual(['2026-02', '2026-01', '2025-12', '2025-11']);
  expect(monthsToChoose(['2026-02'])).toEqual(['2026-02']);
  expect(monthsToChoose([])).toEqual([]);
});

test('a year before 1000, from a wrong date in a file, is still a month', () => {
  expect(monthsToChoose(['0202-04', '0202-02'])).toEqual(['0202-04', '0202-03', '0202-02']);
});

test('a range typed by hand that cannot be shown gives way to the default one', () => {
  const data = ['2026-03', '2026-01', '2020-01'];
  expect(rangeWithin(data, { from: '2025-01', to: '2025-06' })).toEqual({ from: '2025-01', to: '2025-06' });
  expect(rangeWithin(data, { from: '2025-01' })).toEqual({ from: '2025-01', to: undefined });
  expect(rangeWithin(data, { to: '2020-02' })).toEqual({ from: undefined, to: '2020-02' });
  for (const typed of [
    { from: '2010-01' },
    { from: '2030-01' },
    { to: '2030-01' },
    { from: '2025-01', to: '2062-01' },
    { from: '2020-02' },
    { from: '2020-02', to: '2026-02' },
  ]) {
    expect(rangeWithin(data, typed)).toEqual({});
  }
  expect(rangeWithin([], { from: '2025-01' })).toEqual({});
});

test('one wrong date does not make a list of thousands of months', () => {
  expect(monthsToChoose(['2026-03', '2026-01', '0202-02'])).toEqual(['2026-03', '2026-02', '2026-01', '0202-02']);
  expect(monthsToChoose(['2205-01', '2026-03'])).toEqual(['2205-01', '2026-03']);
  // A gap that a range can still cross is there: 59 empty months between the two.
  expect(monthsToChoose(['2026-03', '2021-03'])).toHaveLength(61);
});

test('SP-020/TC-8: the two months in use can always be chosen, also inside a gap that is left out', () => {
  const data = ['2026-03', '2026-02', '2026-01', '1990-01'];
  expect(monthsToChoose(data, { from: '2025-04', to: '2026-03' })).toEqual([
    '2026-03',
    '2026-02',
    '2026-01',
    '2025-04',
    '1990-01',
  ]);
  expect(monthsToChoose(data, { from: '2026-01', to: '2026-02' })).toEqual(data);
});

test('an end that goes past the other takes it along', () => {
  const range = { from: '2025-04', to: '2026-03' };
  expect(withEnd(range, 'from', '2025-06')).toEqual({ from: '2025-06', to: '2026-03' });
  expect(withEnd(range, 'to', '2025-02')).toEqual({ from: '2025-02', to: '2025-02' });
  expect(withEnd({ from: '2025-04', to: '2025-05' }, 'from', '2025-06')).toEqual({ from: '2025-06', to: '2025-06' });
});

test('both ends count in the length', () => {
  expect(lengthOf({ from: '2026-03', to: '2026-03' })).toBe(1);
  expect(lengthOf({ from: '2025-04', to: '2026-03' })).toBe(12);
  expect(lengthOf({ from: '2021-04', to: '2026-03' })).toBe(60);
});

test.each([
  ['2026-03-31', true],
  ['2026-03-14', false],
  ['2026-02-28', true],
  ['2024-02-28', false],
  ['2024-02-29', true],
  ['2025-12-31', true],
])('%s is the last day of its month: %s', (date, last) => {
  expect(isLastDay(date)).toBe(last);
});

test('a difference has its sign, and zero has none', () => {
  expect([1200, -550, 0].map(formatDifference)).toEqual(['+12,00\u00a0€', '-5,50\u00a0€', '0,00\u00a0€']);
  expect([1000, -300, 0, 49, -49, 50, -50, 1234500].map(formatVariation)).toEqual([
    '+10%',
    '-3%',
    '0%',
    '0%',
    '0%',
    '+1%',
    '-1%',
    '+12\u00a0345%',
  ]);
});
