import { cleanup, fireEvent, render, screen } from '@testing-library/react';
import { afterEach, beforeEach, expect, test, vi } from 'vitest';
import { MonthColumns, type MonthOfColumns } from './MonthColumns';

let width = 0;
beforeEach(() => {
  width = 240;
  vi.spyOn(HTMLElement.prototype, 'clientWidth', 'get').mockImplementation(() => width);
});
afterEach(cleanup);

const monthOf = (month: string, income: number, spending: number): MonthOfColumns => ({
  month,
  name: `nome de ${month}`,
  values: [
    { cents: income, text: `in ${income}` },
    { cents: spending, text: `out ${spending}` },
  ],
  difference: { cents: income - spending, text: `dif ${income - spending}` },
});
const MONTHS = [monthOf('2026-01', 100_000, 200_000), monthOf('2026-02', 0, 0), monthOf('2026-03', 150_000, 50_000)];

const show = (months: MonthOfColumns[], difference: string | undefined = 'Diferença') =>
  render(
    <MonthColumns
      label="Por mês. Os valores estão na tabela a seguir."
      columns={[
        { label: 'Receitas', mark: 'in' },
        { label: 'Despesas', mark: 'out' },
      ]}
      difference={difference}
      months={months}
    />,
  ).container;

/** Where a mark of the drawing starts and ends, going up. */
const heights = (container: HTMLElement, mark: string) =>
  [...container.querySelectorAll(`.months__drawing .months__mark--${mark}`)].map((path) => {
    const [, line, end] = /^M\S+ (\S+)V\S+Q\S+ (\S+) /.exec(path.getAttribute('d')!)!;
    return Number(line) - Number(end);
  });

test('one length for one amount, in the columns and in the strip; nothing for zero', () => {
  const container = show(MONTHS);
  const [spentMost, spentLeast] = heights(container, 'out');
  expect(heights(container, 'out')).toHaveLength(2);
  expect(spentMost! / spentLeast!).toBeCloseTo(4, 5);
  const [below, above] = heights(container, 'difference');
  expect(below!).toBeCloseTo(-spentMost! / 2, 5);
  expect(above!).toBeCloseTo(spentMost! / 2, 5);
  // The outline is drawn inside its column, by half the width of its line.
  expect(heights(container, 'in')[0]! + 0.75).toBeCloseTo(spentMost! / 2, 5);
});

test('a total below zero goes under the line; a very small one is still seen', () => {
  const container = show([monthOf('2026-01', 1_000_000, -200_000), monthOf('2026-02', 1_000_000, 1)]);
  const [below, tiny] = heights(container, 'out');
  expect(below!).toBeLessThan(0);
  expect(tiny!).toBe(1.5);
});

test('all at zero, or no month: no column and nothing that is not a number', () => {
  for (const months of [[], [monthOf('2026-01', 0, 0)]]) {
    const container = show(months);
    expect(container.querySelectorAll('.months__drawing .months__mark')).toHaveLength(0);
    expect(container.innerHTML).not.toMatch(/NaN|Infinity/);
    cleanup();
  }
});

test('without a difference there is no strip', () => {
  const container = render(
    <MonthColumns label="Uma" columns={[{ label: 'Total', mark: 'out' }]} months={MONTHS} />,
  ).container;
  expect(container.querySelectorAll('.months__mark--difference')).toHaveLength(0);
});

test('one image with a name; the values of the last month in text, then of the one pointed at', () => {
  const container = show(MONTHS);
  expect(screen.getByRole('img', { name: 'Por mês. Os valores estão na tabela a seguir.' })).toBeTruthy();
  const shown = () => screen.getByRole('group').textContent;
  expect(shown()).toBe('nome de 2026-03Receitasin 150000Despesasout 50000Diferençadif 100000');
  fireEvent.pointerMove(container.querySelector('.months__scroll')!, { clientX: 10 });
  expect(shown()).toContain('nome de 2026-01');
  // It stays when the pointer leaves, and goes back when that month is gone.
  fireEvent.pointerLeave(container.querySelector('.months__scroll')!);
  expect(shown()).toContain('nome de 2026-01');
  cleanup();
});

test('twelve months fit in 240 px; sixty scroll in a frame that takes the focus', () => {
  const many = (count: number) =>
    Array.from({ length: count }, (_, index) =>
      monthOf(`${2021 + Math.floor(index / 12)}-${String((index % 12) + 1).padStart(2, '0')}`, 1000, 900),
    );
  show(many(12));
  expect(screen.queryByRole('region')).toBeNull();
  cleanup();
  show(many(60));
  const frame = screen.getByRole('region');
  expect(frame.tabIndex).toBe(0);
  expect(screen.getByRole('img').getAttribute('width')).toBe('960');
});

test('what starts in a month has its line there, and its name; in the first month there is nothing to tell apart', () => {
  const withSince = (month: string) =>
    render(
      <MonthColumns
        label="Uma"
        columns={[{ label: 'Total', mark: 'out' }]}
        since={{ months: [month], label: 'Desde aqui' }}
        months={MONTHS}
      />,
    ).container;
  const container = withSince('2026-02');
  // Three months in 240 px: the second starts at 80.
  expect(container.querySelector('.months__since')!.getAttribute('d')).toMatch(/^M80 /);
  expect(screen.getByText('Desde aqui')).toBeTruthy();
  cleanup();
  for (const month of ['2026-01', '2025-06']) {
    expect(withSince(month).querySelector('.months__since')).toBeNull();
    expect(screen.queryByText('Desde aqui')).toBeNull();
    cleanup();
  }
});

test('what is not finished is drawn in another way, and said once; the note of a month is beside its name', () => {
  const [first, , last] = MONTHS;
  const unfinished = {
    ...last!,
    note: 'até 14/03',
    values: last!.values.map((value) => ({ ...value, partial: true })),
    difference: { ...last!.difference!, partial: true },
  };
  const draw = (months: MonthOfColumns[]) =>
    render(
      <MonthColumns
        label="Uma"
        columns={[
          { label: 'Receitas', mark: 'in' },
          { label: 'Despesas', mark: 'out' },
        ]}
        difference="Diferença"
        partial="Mês incompleto"
        months={months}
      />,
    ).container;
  const container = draw([first!, unfinished]);
  expect(container.querySelectorAll('.months__drawing .months__mark')).toHaveLength(6);
  const partial = [...container.querySelectorAll<SVGPathElement>('.months__drawing .months__mark--partial')];
  expect(partial).toHaveLength(3);
  // The full ones have stripes that exist.
  for (const mark of partial.slice(1)) {
    const id = /url\("?#(.+?)"?\)/.exec(mark.style.fill)![1]!;
    expect(container.querySelector(`pattern[id="${id}"]`)).not.toBeNull();
  }
  expect(screen.getByText('Mês incompleto')).toBeTruthy();
  expect(screen.getByRole('group').textContent).toContain('nome de 2026-03 até 14/03');
  cleanup();
  draw([first!]);
  expect(screen.queryByText('Mês incompleto')).toBeNull();
  cleanup();
});
