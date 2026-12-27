// Where the marks of `MonthColumns` go: only numbers, no drawing.

const ROUND_STEPS = [1, 2, 2.5, 5, 10];

/**
 * The values, in cents, that have a line: zero, and round ones up to the
 * largest and down to the smallest. Three or four when nothing is below zero.
 */
export function scaleLines(smallest: number, largest: number): number[] {
  const low = Math.min(0, smallest);
  const high = Math.max(0, largest);
  const range = high - low;
  if (range === 0) {
    return [0];
  }
  const power = 10 ** Math.floor(Math.log10(range / 3));
  // Whole cents: a quarter of ten cents has no text.
  const steps = ROUND_STEPS.map((step) => step * power).filter((step) => step >= 1 && Number.isInteger(step));
  const step = steps.find((one) => range / one < 4) ?? 1;
  const lines = [];
  for (let line = Math.ceil(low / step); line <= Math.floor(high / step); line += 1) {
    // Counting up from below gives a zero with a sign.
    lines.push(line === 0 ? 0 : line * step);
  }
  return lines;
}

/** The narrowest a month can be, in px: below it the drawing scrolls. */
export const NARROWEST_MONTH = 16;

/** The room of each month and of all of them, in a frame of this width. */
export function monthRoom(count: number, width: number): { month: number; drawing: number } {
  const month = Math.max(NARROWEST_MONTH, width / Math.max(1, count));
  return { month, drawing: Math.max(width, month * count) };
}

export type MonthLabel = { index: number; year: boolean };

/**
 * Which months have their name under them, and which have the year. When not
 * all fit, every second, third or sixth, counted from January, so that the
 * year always has a name over it. No text is ever over another.
 */
export function monthLabels(
  months: readonly string[],
  room: number,
  text: { name: number; year: number },
): MonthLabel[] {
  const numbers = months.map((month) => Number(month.slice(5)));
  const every = [1, 2, 3, 6].find((step) => step * room >= text.name) ?? 12;
  const place = (order: readonly number[], width: number) => {
    const placed: number[] = [];
    order.forEach((index) => {
      if (!placed.includes(index) && placed.every((other) => Math.abs(other - index) * room >= width)) {
        placed.push(index);
      }
    });
    return placed;
  };
  const all = months.map((_, index) => index);
  const januaries = all.filter((index) => numbers[index] === 1);
  const first = months.length > 0 ? [0] : [];
  const names = place(
    [...januaries, ...first, ...all.filter((index) => (numbers[index]! - 1) % every === 0)],
    text.name,
  );
  // A year without a name over it says nothing.
  const years = place([...januaries, ...first].filter((index) => names.includes(index)), text.year);
  return names.sort((one, other) => one - other).map((index) => ({ index, year: years.includes(index) }));
}
