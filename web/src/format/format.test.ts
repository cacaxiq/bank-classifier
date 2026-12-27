import { expect, test } from 'vitest';
import { formatCounted, formatFileSize, formatCount, formatDate, formatDateTime, formatMoney, formatMonth, formatShare } from './index';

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

test('singular, plural and the values of a text', () => {
  const forms = { one: 'linha {row}: 1 movimento', other: 'linha {row}: {count} movimentos' };
  expect(formatCounted(1, forms, { row: '7' })).toBe('linha 7: 1 movimento');
  expect(formatCounted(0, forms, { row: '7' })).toBe('linha 7: 0 movimentos');
  expect(formatCounted(1036, forms, { row: '7' })).toBe('linha 7: 1\u00a0036 movimentos');
});

test.each([
  [0, '0 kB'],
  [1, '1 kB'],
  [38_500, '38 kB'],
  [1024 ** 2, '1,0 MB'],
  [10 * 1024 ** 2, '10,0 MB'],
  // Rounded up, so that a file over a limit never shows the limit.
  [10 * 1024 ** 2 + 1, '10,1 MB'],
])('a file of %i bytes is %s', (bytes, text) => {
  expect(formatFileSize(bytes)).toBe(text.replace(' ', '\u00a0'));
});

test('shares read at a glance, and a small one is never nothing', () => {
  expect([0, 1, 49, 50, 3449, 3450, 10_000, -320].map(formatShare)).toEqual(
    ['0%', '<1%', '<1%', '1%', '34%', '35%', '100%', '-3%'],
  );
});

test('a moment is written in the time of where she is, whatever the zone it was stored in', () => {
  expect(formatDateTime(new Date(2026, 2, 5, 9, 7).toISOString())).toBe('05/03/2026\u00a009:07');
  expect(formatDateTime(new Date(2026, 11, 31, 23, 59).toISOString())).toBe('31/12/2026\u00a023:59');
});
