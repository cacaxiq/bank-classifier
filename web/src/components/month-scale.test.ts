import { expect, test } from 'vitest';
import { monthLabels, monthRoom, scaleLines } from './month-scale';

const monthsFrom = (first: string, count: number) => {
  const [year, month] = first.split('-').map(Number);
  return Array.from({ length: count }, (_, index) => {
    const at = month! - 1 + index;
    return `${year! + Math.floor(at / 12)}-${String((at % 12) + 1).padStart(2, '0')}`;
  });
};

test.each([
  [0, 0, [0]],
  [0, 2_400_00, [0, 1_000_00, 2_000_00]],
  [0, 150_000, [0, 50_000, 100_000, 150_000]],
  [0, 9_999_999_00, [0, 2_500_000_00, 5_000_000_00, 7_500_000_00]],
  [-50_00, 2_000_00, [0, 1_000_00, 2_000_00]],
  [-1_200_00, 1_500_00, [-1_000_00, 0, 1_000_00]],
  [-300_00, 0, [-300_00, -200_00, -100_00, 0]],
  [0, 2, [0, 1, 2]],
  [0, 1, [0, 1]],
])('the lines of the scale from %i to %i', (smallest, largest, lines) => {
  expect(scaleLines(smallest, largest)).toEqual(lines);
});

test('three or four lines, zero always one of them, none beyond the values', () => {
  for (let largest = 10; largest < 5_000_000_00; largest = Math.ceil(largest * 1.013)) {
    const lines = scaleLines(0, largest);
    expect(lines[0]).toBe(0);
    expect([3, 4]).toContain(lines.length);
    expect(lines.at(-1)).toBeLessThanOrEqual(largest);
    expect(lines.every(Number.isInteger)).toBe(true);
  }
});

test('twelve months fit in the narrowest panel; more than fit make the drawing wider', () => {
  expect(monthRoom(12, 240)).toEqual({ month: 20, drawing: 240 });
  expect(monthRoom(60, 240)).toEqual({ month: 16, drawing: 960 });
  expect(monthRoom(1, 700)).toEqual({ month: 700, drawing: 700 });
  expect(monthRoom(0, 700).drawing).toBe(700);
});

const text = { name: 28, year: 34 };
const said = (months: string[], room: number) =>
  monthLabels(months, room, text).map(({ index, year }) => `${months[index]!.slice(5)}${year ? ` ${months[index]!.slice(0, 4)}` : ''}`);

test('every month has its name when there is room; the year is under the first and each January', () => {
  expect(said(monthsFrom('2025-11', 4), 60)).toEqual(['11 2025', '12', '01 2026', '02']);
});

test('without room, every second or third, and always January', () => {
  expect(said(monthsFrom('2025-04', 12), 20)).toEqual(['04 2025', '07', '09', '11', '01 2026', '03']);
  expect(said(monthsFrom('2025-04', 12), 10)).toEqual(['04 2025', '07', '10', '01 2026']);
});

test('the first month gives way to a January too close to it', () => {
  expect(said(monthsFrom('2025-12', 12), 20)[0]).toBe('01 2026');
});

test('no name and no year is over another, whatever the first month and the room', () => {
  for (const count of [1, 2, 3, 12, 13, 60]) {
    for (let first = 1; first <= 12; first += 1) {
      for (const room of [16, 18, 20, 25, 33, 60, 300]) {
        const months = monthsFrom(`2021-${String(first).padStart(2, '0')}`, count);
        const labels = monthLabels(months, room, text);
        expect(labels.length).toBeGreaterThan(0);
        const apart = (of: typeof labels) => of.slice(1).map(({ index }, at) => (index - of[at]!.index) * room);
        expect(Math.min(Infinity, ...apart(labels))).toBeGreaterThanOrEqual(text.name);
        expect(Math.min(Infinity, ...apart(labels.filter(({ year }) => year)))).toBeGreaterThanOrEqual(text.year);
      }
    }
  }
});
