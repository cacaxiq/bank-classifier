// T-080: the use the owner will make of it, on the real program: a year of the
// checking account and nine months of a card; a few corrections and a rule; the
// report month by month; the evolution; from a figure to its movements and back.
import type { Locator, Page } from '@playwright/test';
import { formatCount, formatDate, formatMoney, formatMonth } from '../src/format';
import { messages } from '../src/messages';
import { expectAccessible } from './checks';
import { button, copy as columnsCopy, expect, expectResult, fileCopy, read, select, step, tabTo, test } from './importing';
import { categoryOf, dialog, notice, rows } from './movements';
import { bankExport, cardExport, inMemory } from './statement.mjs';
import {
  billsWithoutPurchases,
  CARD,
  CHECKING,
  CULTURE,
  DECEMBER,
  figuresOf,
  GIFT,
  history,
  HOUSING,
  inMonth,
  LAST,
  MONTHS,
  RECEIVED,
  RENT,
  rowsOfFile,
  spentIn,
  TRAVEL,
  UNCATEGORIZED,
  type Movement,
} from './year';
import { pressTab } from './keyboard';

const { report, evolution, transactions, navigation } = messages;
const { list } = transactions;
const main = (page: Page) => page.getByRole('main');
const plain = (text: string | null) => (text ?? '').replaceAll('\u00a0', ' ').trim();
const money = (cents: number) => plain(formatMoney(cents));

const goTo = async (page: Page, name: string, title = name) => {
  await page.getByRole('navigation').getByRole('link', { name, exact: true }).click();
  await expect(page.getByRole('heading', { level: 1, name: title, exact: true })).toBeVisible();
};
const figure = (page: Page, label: string) =>
  main(page).locator('dt', { hasText: new RegExp(`^${label}$`) }).first().locator('xpath=..').getByRole('definition').first();
const table = (page: Page, name: string) => page.getByRole('table', { name, exact: true });
const cells = (of: Locator) =>
  of.locator('tbody tr').evaluateAll((all) =>
    all.map((row) => [
      row.querySelector('th a')?.textContent ?? row.querySelector('th')!.firstChild!.textContent,
      ...[...row.querySelectorAll('td')].map(({ textContent }) => textContent),
    ].map((text) => (text ?? '').replaceAll('\u00a0', ' ').trim())),
  );
const total = (page: Page) => page.locator('.filter__sum');
const said = (cents: number) => list.sum.replace('{total}', formatMoney(cents));

/** The two files, by the screen, each in its account. */
async function importYear(page: Page, createAccount: (one: { name: string; type: 'credit_card' }) => Promise<void>, all: readonly Movement[]) {
  await createAccount({ name: CARD, type: 'credit_card' });
  await page.reload();
  for (const [account, name, write] of [
    [CHECKING, 'ordem.csv', bankExport],
    [CARD, 'cartao.csv', cardExport],
  ] as const) {
    const file = rowsOfFile(all, account);
    await goTo(page, navigation.entries.import);
    await select(page, fileCopy.account).selectOption(account);
    await read(page, inMemory(name, write(file)));
    await expect(step(page, columnsCopy.heading)).toBeFocused();
    await button(page, columnsCopy.submit).click();
    await expectResult(page, `${file.length} movimentos importados.`);
  }
}

/** Every figure of the report of this month is the one of the rows. */
async function expectReport(page: Page, all: readonly Movement[], month: string, account?: string) {
  await expect(select(page, report.month)).toHaveValue(month);
  const expected = figuresOf(inMonth(all, month, account));
  await expect(figure(page, report.income)).toHaveText(formatMoney(expected.income));
  await expect(figure(page, report.spending)).toHaveText(formatMoney(expected.spending));
  await expect(figure(page, report.balance)).toHaveText(formatMoney(expected.balance));
  await expect(figure(page, report.fixed.total)).toHaveText(formatMoney(expected.fixed));
  await expect(figure(page, report.fixed.other)).toHaveText(formatMoney(expected.other));
  const lines = (some: readonly { name: string; cents: number }[]) => some.map(({ name, cents }) => [name, money(cents)]);
  expect(await cells(table(page, report.spendingByCategory))).toEqual(lines(expected.spendingByCategory));
  if (expected.incomeByCategory.length > 0) {
    expect(await cells(table(page, report.incomeByCategory))).toEqual(lines(expected.incomeByCategory));
  }
  expect(await cells(table(page, report.groups.heading))).toEqual(
    expected.places.map(({ name, count, cents }) => [
      name,
      `${formatCount(count)} ${count === 1 ? report.groups.unit.one : report.groups.unit.other}`,
      money(cents),
    ]),
  );
}

/** Every figure that leads somewhere is followed, and the list there adds up to it. */
async function followEveryFigure(page: Page, all: readonly Movement[], month: string) {
  const links = await main(page)
    .locator('a[href^="/movimentos"]')
    .evaluateAll((some) =>
      some.map((link) => ({
        href: link.getAttribute('href')!,
        figure: (link.closest('tr')?.lastElementChild ?? link).textContent!,
      })),
    );
  expect(links.length).toBeGreaterThan(20);
  for (const { href, figure: shown } of links) {
    await main(page).locator(`a[href="${href}"]`).first().click();
    const { uncategorized } = figuresOf(inMonth(all, month));
    // "Ver estes movimentos" has no figure of its own: both sides together.
    await expect(total(page), href).toHaveText(shown.includes('€') ? list.sum.replace('{total}', shown) : said(uncategorized.sum));
    await expect(step(page, transactions.summary.heading)).toHaveCount(0);
    await page.getByRole('link', { name: list.toReport }).click();
    await expect(select(page, report.month)).toHaveValue(month);
    await expect(figure(page, report.balance)).toBeVisible();
  }
}

/** The table of the months, the newest first, is the one of the rows. */
async function expectEvolution(page: Page, all: readonly Movement[], months: readonly string[], account?: string) {
  const expected = [...months].reverse().map((month) => {
    const { income, spending, balance } = figuresOf(inMonth(all, month, account));
    return [formatMonth(month), money(income), money(spending), money(balance)];
  });
  await expect.poll(() => cells(table(page, evolution.months))).toEqual(expected);
}

test('S-007/AC-1, AC-2, AC-8, AC-9, AC-10, AC-12, SP-013/TC-2: a year of two accounts, corrected, read and followed @a11y', async ({
  importing: page,
  createAccount,
}) => {
  const all = history();
  await importYear(page, createAccount, all);

  // One rule for the rent, one correction by hand.
  await goTo(page, transactions.title);
  await page.getByRole('link', { name: transactions.summary.categorize.other }).click();
  await categoryOf(page, RENT).first().selectOption(HOUSING);
  await button(page, messages.rules.proposal.submit).click();
  await expect(notice(page)).toContainText('11 movimentos foram alterados.');
  await categoryOf(page, GIFT).selectOption(RECEIVED);
  await button(page, messages.rules.proposal.decline).click();
  await expect(categoryOf(page, GIFT)).toHaveCount(0);
  const change = (description: string, category: string) =>
    all.filter((one) => one.description === description).forEach((one) => (one.category = category));
  change(RENT, HOUSING);
  change(GIFT, RECEIVED);

  // "Relatório", from the most recent month to the first, and back to December.
  await goTo(page, report.title);
  const newestFirst = [...MONTHS].reverse();
  for (const month of newestFirst) {
    await expectReport(page, all, month);
    if (month !== MONTHS[0]) {
      await button(page, report.previous).click();
    }
  }
  await select(page, report.month).selectOption(DECEMBER);
  await expectReport(page, all, DECEMBER);
  await expectAccessible(page);
  await followEveryFigure(page, all, DECEMBER);

  // One account: every figure is of it.
  for (const account of [CARD, CHECKING]) {
    await select(page, transactions.account.label).selectOption(account);
    await expect(main(page).getByRole('status').filter({ hasText: account })).toBeAttached();
    await expectReport(page, all, DECEMBER, account);
  }

  // "Evolução": the twelve months, what is missing, one category, one account.
  await goTo(page, evolution.title);
  await expectEvolution(page, all, MONTHS);
  const bills = billsWithoutPurchases(all);
  // The month that is not over is told beside its name.
  await expect(table(page, evolution.months).getByRole('rowheader', { name: formatMonth(LAST) })).toContainText('até 14/03');
  await expect(main(page).getByText(evolution.partial.mark)).toBeVisible();
  await expect(
    main(page).getByText(
      `${bills.count} pagamentos do cartão (${formatMoney(bills.cents)}) são de antes de ${formatDate(bills.first)}`,
    ),
  ).toBeVisible();
  await select(page, evolution.category).selectOption({ label: CULTURE });
  const ofCulture = table(page, evolution.categoryTable.replace('{category}', CULTURE));
  const expectCulture = () => {
    const totals = MONTHS.map((month) => spentIn(inMonth(all, month), CULTURE));
    const expected = MONTHS.map((month, index) => {
      const [now, before] = [totals[index]!, totals[index - 1]];
      const difference = before === undefined ? undefined : now - before;
      return [formatMonth(month), money(now), difference === undefined ? undefined : `${difference > 0 ? '+' : ''}${money(difference)}`];
    }).reverse();
    return expect
      .poll(async () => (await cells(ofCulture)).map(([month, now, difference]) => [month, now, difference?.includes('€') ? difference : undefined]))
      .toEqual(expected);
  };
  await expectCulture();
  await expectAccessible(page);

  // From the total of a month to its movement, corrected there: the figures follow.
  await ofCulture.getByRole('row', { name: new RegExp(formatMonth(DECEMBER)) }).getByRole('link').click();
  await expect(total(page)).toHaveText(said(spentIn(inMonth(all, DECEMBER), CULTURE)));
  await expect(rows(page)).toHaveCount(1);
  await categoryOf(page, 'CINEMA INVENTADO').selectOption(TRAVEL);
  await button(page, messages.rules.proposal.decline).click();
  await expect(total(page)).toHaveText(said(0));
  await expect(page.getByText(list.noneWithin)).toBeVisible();
  await page.getByRole('link', { name: list.toReport }).click();
  inMonth(all, DECEMBER).filter(({ category }) => category === CULTURE).forEach((one) => (one.category = TRAVEL));
  await expectReport(page, all, DECEMBER);
  await goTo(page, evolution.title);
  await select(page, evolution.category).selectOption({ label: CULTURE });
  await expectCulture();

  // The card alone starts when it starts.
  await select(page, evolution.category).selectOption({ label: evolution.noCategory });
  await select(page, transactions.account.label).selectOption(CARD);
  await expectEvolution(page, all, MONTHS.slice(3), CARD);
  // A month leads to its report, of the same account.
  await table(page, evolution.months).getByRole('link', { name: formatMonth('2025-08') }).click();
  await expectReport(page, all, '2025-08', CARD);
});

/** Presses Tab until the element has the focus, which must be in sight. */
async function reach(page: Page, target: Locator) {
  await expect(target).toBeVisible();
  for (let stretch = 0; stretch < 6; stretch += 1) {
    if (await tabTo(page, target).then(() => true, () => false)) {
      return;
    }
  }
  throw new Error('Not reached with the keyboard.');
}

test('S-007/AC-13: the same with the keyboard only: a month, a figure, a correction, back, and the evolution', async ({
  importing: page,
  createAccount,
}) => {
  const all = history();
  await importYear(page, createAccount, all);
  const follow = async (name: string) => {
    // From the first control of the page. Taking the focus away is not enough:
    // the browser goes on from where it was, and Firefox leaves the page at its end.
    await page.getByRole('link', { name: messages.shell.skip }).focus();
    await reach(page, page.getByRole('navigation').getByRole('link', { name, exact: true }));
    await page.keyboard.press('Enter');
    await expect(main(page)).toBeFocused();
  };
  await follow(report.title);
  await expectReport(page, all, LAST);
  await reach(page, button(page, report.previous));
  const back = [...MONTHS].reverse().slice(1, MONTHS.length - MONTHS.indexOf(DECEMBER));
  for (const month of back) {
    await page.keyboard.press('Enter');
    await expect(main(page).getByRole('status').filter({ hasText: `Relatório de ${formatMonth(month)}` })).toBeAttached();
    await expect(button(page, report.previous)).toBeFocused();
  }
  await expectReport(page, all, DECEMBER);

  await reach(page, table(page, report.spendingByCategory).getByRole('link', { name: UNCATEGORIZED }));
  await page.keyboard.press('Enter');
  const waiting = inMonth(all, DECEMBER).filter(({ category, cents }) => category === UNCATEGORIZED && cents < 0);
  const left = () => said(-waiting.reduce((sum, { cents }) => sum + cents, 0));
  await expect(total(page)).toHaveText(left());
  await expect(step(page, list.heading)).toBeFocused();
  await reach(page, categoryOf(page, RENT));
  await page.keyboard.type('Hab');
  await page.keyboard.press('Enter');
  await expect(dialog(page)).toBeVisible();
  await page.keyboard.press('Escape');
  const [rent] = waiting.splice(waiting.findIndex(({ description }) => description === RENT), 1);
  rent!.category = HOUSING;
  await expect(total(page)).toHaveText(left());

  // Tab goes on to the next movement; the way back to the report is above it.
  await expect(step(page, list.heading)).toBeFocused();
  await pressTab(page);
  await expect(rows(page).first().getByRole('combobox')).toBeFocused();
  const toReport = page.getByRole('link', { name: list.toReport });
  for (let presses = 0; presses < 4 && !(await toReport.evaluate((link) => link === document.activeElement)); presses += 1) {
    await pressTab(page, 'back');
  }
  await expect(toReport).toBeFocused();
  await page.keyboard.press('Enter');
  await expectReport(page, all, DECEMBER);

  await follow(evolution.title);
  await expectEvolution(page, all, MONTHS);
  await reach(page, select(page, evolution.category));
  await page.keyboard.type('Hab');
  await expect(table(page, evolution.categoryTable.replace('{category}', HOUSING))).toBeVisible();
  await reach(page, table(page, evolution.months).getByRole('link', { name: formatMonth(DECEMBER) }));
  await page.keyboard.press('Enter');
  await expectReport(page, all, DECEMBER);
});
