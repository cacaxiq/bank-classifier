// What the tests that read "Relatório" and "Evolução" share: their figures,
// compared with those added up from the rows of the files (`year.ts`).
import type { Locator, Page } from '@playwright/test';
import { formatCount, formatMoney, formatMonth } from '../src/format';
import { messages } from '../src/messages';
import { expect, select } from './importing';
import { figuresOf, inMonth, type Movement } from './year';

const { report, evolution } = messages;
export const main = (page: Page) => page.getByRole('main');
const plain = (text: string | null) => (text ?? '').replaceAll('\u00a0', ' ').trim();
export const money = (cents: number) => plain(formatMoney(cents));

export const goTo = async (page: Page, name: string, title = name) => {
  await page.getByRole('navigation').getByRole('link', { name, exact: true }).click();
  await expect(page.getByRole('heading', { level: 1, name: title, exact: true })).toBeVisible();
};
export const figure = (page: Page, label: string) =>
  main(page).locator('dt', { hasText: new RegExp(`^${label}$`) }).first().locator('xpath=..').getByRole('definition').first();
export const table = (page: Page, name: string) => page.getByRole('table', { name, exact: true });
export const cells = (of: Locator) =>
  of.locator('tbody tr').evaluateAll((all) =>
    all.map((row) => [
      row.querySelector('th a')?.textContent ?? row.querySelector('th')!.firstChild!.textContent,
      ...[...row.querySelectorAll('td')].map(({ textContent }) => textContent),
    ].map((text) => (text ?? '').replaceAll('\u00a0', ' ').trim())),
  );

/** Every figure of the report of this month is the one of the rows. Returns how many were compared. */
export async function expectReport(page: Page, all: readonly Movement[], month: string, account?: string) {
  await expect(select(page, report.month)).toHaveValue(month);
  const expected = figuresOf(inMonth(all, month, account));
  await expect(figure(page, report.income)).toHaveText(formatMoney(expected.income));
  await expect(figure(page, report.spending)).toHaveText(formatMoney(expected.spending));
  await expect(figure(page, report.balance)).toHaveText(formatMoney(expected.balance));
  await expect(figure(page, report.fixed.total)).toHaveText(formatMoney(expected.fixed));
  await expect(figure(page, report.fixed.other)).toHaveText(formatMoney(expected.other));
  const lines = (some: readonly { name: string; cents: number }[]) => some.map(({ name, cents }) => [name, money(cents)]);
  await expect.poll(() => cells(table(page, report.spendingByCategory))).toEqual(lines(expected.spendingByCategory));
  if (expected.incomeByCategory.length > 0) {
    await expect.poll(() => cells(table(page, report.incomeByCategory))).toEqual(lines(expected.incomeByCategory));
  }
  await expect.poll(() => cells(table(page, report.groups.heading))).toEqual(
    expected.places.map(({ name, count, cents }) => [
      name,
      `${formatCount(count)} ${count === 1 ? report.groups.unit.one : report.groups.unit.other}`,
      money(cents),
    ]),
  );
  return 5 + expected.spendingByCategory.length + expected.incomeByCategory.length + expected.places.length;
}

/** The table of the months, the newest first, is the one of the rows. Returns how many figures were compared. */
export async function expectEvolution(page: Page, all: readonly Movement[], months: readonly string[], account?: string) {
  const expected = [...months].reverse().map((month) => {
    const { income, spending, balance } = figuresOf(inMonth(all, month, account));
    return [formatMonth(month), money(income), money(spending), money(balance)];
  });
  await expect.poll(() => cells(table(page, evolution.months))).toEqual(expected);
  return expected.length * 3;
}
