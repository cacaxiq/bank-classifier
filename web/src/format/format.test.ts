import { expect, test } from 'vitest';
import { formatCount, formatDate, formatMoney, formatMonth } from './index';

/** Every space of a number is a no-break space. */
const fixed = (text: string) => text.replaceAll(' ', '\u00a0');

test.each([
  [123456, '1 234,56 €'],
  [-4510, '-45,10 €'],
  [0, '0,00 €'],
  [-0, '0,00 €'],
  [5, '0,05 €'],
  [-5, '-0,05 €'],
  [99, '0,99 €'],
  [100, '1,00 €'],
  [99999, '999,99 €'],
  [100000, '1 000,00 €'],
  [-123456, '-1 234,56 €'],
  [1234567, '12 345,67 €'],
  [12345678, '123 456,78 €'],
  [123_456_789, '1 234 567,89 €'],
  [-98765432, '-987 654,32 €'],
])('SP-002/TC-5: %i cents is written %s', (cents, text) => {
  expect(formatMoney(cents)).toBe(fixed(text));
});

test('counts are grouped in the same way', () => {
  expect([0, 7, 999, 1036, 1234567].map(formatCount)).toEqual(
    ['0', '7', '999', '1 036', '1 234 567'].map(fixed),
  );
});

test('SP-002/TC-5: dates and months', () => {
  expect(formatDate('2026-03-05')).toBe('05/03/2026');
  expect(formatDate('2025-12-31')).toBe('31/12/2025');
  expect(formatMonth('2026-03')).toBe('março de 2026');
  expect(formatMonth('2025-01')).toBe('janeiro de 2025');
  expect(formatMonth('2025-12')).toBe('dezembro de 2025');
});
