// SP-022 Behavior 3: every screen, with data, in both themes, wide and narrow.
// The list is the navigation itself: an entry added there is opened here too.
import type { Locator, Page } from '@playwright/test';
import { navigation } from '../src/components/navigation';
import { formatMoney, formatMonth } from '../src/format';
import { messages } from '../src/messages';
import { expectToFit, inEveryLook } from './checks';
import { askingDirectly, fillAccount } from './filling';
import { button, copy as columnsCopy, expectResult, fileCopy, read, select, step } from './importing';
import { rows } from './movements';
import { cells, main, table } from './reading-reports';
import { bankExport, cardExport, inMemory } from './statement.mjs';
import { expect, testOnFreshData } from './test';
import { CARD, CHECKING, CULTURE, DECEMBER, figuresOf, history, inMonth, LAST, MONTHS, rowsOfFile, UNCATEGORIZED } from './year';

const { evolution, firstRun, groups, report } = messages;
const ALL = history();

/** The program with a year of two accounts, and the page open on it. */
const test = testOnFreshData.extend<{ filled: Page }>({
  filled: async ({ page, application, startupAddress }, use) => {
    const ask = askingDirectly(page.request, application);
    const [order, card] = [rowsOfFile(ALL, CHECKING), rowsOfFile(ALL, CARD)];
    await fillAccount(ask, {
      name: CHECKING,
      type: 'checking',
      file: bankExport(order),
      headerRow: 13,
      columns: ['Data lançamento', 'Descrição', 'Montante'],
      rows: order.length,
    });
    await fillAccount(ask, {
      name: CARD,
      type: 'credit_card',
      file: cardExport(card),
      headerRow: 11,
      // The bank writes a space after this name; the application does not keep it.
      columns: ['Data de lançamento', 'Descrição', 'Montante'],
      rows: card.length,
    });
    const complaints: string[] = [];
    page.on('pageerror', (error) => complaints.push(error.message));
    await page.goto(startupAddress);
    await expect(rows(page).first()).toBeVisible();
    await use(page);
    expect(complaints).toEqual([]);
  },
});

const entries = navigation.flatMap((group) => group.entries).filter(({ ready }) => ready);
/** What shows that the screen has the data. An entry that is not here must have a table with rows. */
const DATA: Readonly<Record<string, (page: Page) => Locator>> = {
  '/importar': (page) => select(page, fileCopy.account).getByRole('option', { name: CARD }),
  '/definicoes': (page) => page.locator('.location bdi'),
};
const inTable = (page: Page) => main(page).getByRole('table').first().locator('tbody').getByRole('row').first();

async function openEntry(page: Page, { path, label }: { path: string; label: string }) {
  await page.getByRole('navigation').getByRole('link', { name: label, exact: true }).click();
  await expect(page).toHaveURL(new RegExp(`${path}$`));
  await expect(page.getByRole('heading', { level: 1 })).toContainText(label);
}
/** The screen is whole: no part on its way, none that failed, and none that has nothing to show. */
async function expectData(page: Page, data: Locator) {
  await expect(data).toBeAttached();
  await expect(main(page).locator('[aria-busy="true"], .skeleton, .empty')).toHaveCount(0);
  await expect(page.getByRole('alert')).toHaveCount(0);
}

test('the navigation has the screens of the product', () => {
  expect(entries.length).toBeGreaterThanOrEqual(10);
  // What is looked for in a screen that is not there any more looks for nothing.
  expect(Object.keys(DATA).filter((path) => !entries.some((entry) => entry.path === path))).toEqual([]);
});

for (const entry of entries) {
  test(`SP-022/TC-4: «${entry.label}», from the navigation, with data @a11y`, async ({ filled: page }) => {
    await openEntry(page, entry);
    const data = (DATA[entry.path] ?? inTable)(page);
    await inEveryLook(page, () => expectData(page, data));
  });
}

/** What has an address of its own and is not in the navigation. */
const DETAILS: readonly [name: string, open: (page: Page) => Promise<unknown>][] = [
  ['a month of one account in the report', async (page) => {
    await page.goto(`/relatorio?month=${DECEMBER}`);
    await select(page, messages.transactions.account.label).selectOption(CARD);
    await expect(main(page).getByRole('status').filter({ hasText: `${formatMonth(DECEMBER)}, ${CARD}` })).toBeAttached();
  }],
  ['the movements behind a figure', async (page) => {
    await page.goto(`/relatorio?month=${DECEMBER}`);
    await table(page, report.spendingByCategory).getByRole('link', { name: UNCATEGORIZED }).click();
    await expect(page.locator('.filter__sum')).toBeVisible();
  }],
  ['the movements without a category', async (page) => {
    await page.getByRole('link', { name: messages.transactions.summary.categorize.other }).click();
    await expect(button(page, messages.pages.previous).or(rows(page).first()).first()).toBeVisible();
  }],
  ['a category followed in the evolution', async (page) => {
    await page.goto('/evolucao');
    await select(page, evolution.category).selectOption({ label: CULTURE });
    await expect(table(page, evolution.categoryTable.replace('{category}', CULTURE))).toBeVisible();
  }],
  ['one group', async (page) => {
    await page.goto('/grupos');
    await table(page, groups.list.heading.out).getByRole('link').first().click();
    await expect(page.getByRole('link', { name: groups.detail.back })).toBeVisible();
  }],
];
for (const [name, open] of DETAILS) {
  test(`SP-022/TC-4: ${name} @a11y`, async ({ filled: page }) => {
    await open(page);
    await inEveryLook(page, () => expectData(page, inTable(page)));
  });
}

testOnFreshData('SP-022/TC-4: the first run @a11y', async ({ page, startupAddress }) => {
  await page.goto(startupAddress);
  await inEveryLook(page, () => expect(page.getByRole('heading', { level: 1, name: firstRun.title })).toBeVisible());
});

test('SP-022/TC-4: the three steps of "Importar" @a11y', async ({ filled: page }) => {
  await page.goto('/importar');
  await select(page, fileCopy.account).selectOption(CHECKING);
  const more = [['30', 'PADARIA INVENTADA', '-2.40']] as const;
  await inEveryLook(page, () => expect(step(page, fileCopy.heading)).toBeVisible());
  // Another layout than the one remembered: the columns are asked.
  await read(page, inMemory('outra.csv', bankExport(more, [], ['Data', 'Data valor', 'Descrição', 'Montante', 'Tipo', 'Saldo'])));
  await expect(step(page, columnsCopy.heading)).toBeFocused();
  await inEveryLook(page, () => expect(page.getByRole('table', { name: columnsCopy.reading })).toBeVisible());
  await button(page, columnsCopy.submit).click();
  await expectResult(page, '1 movimento importado.');
  await inEveryLook(page, () => expect(step(page, messages.import.result.heading)).toBeVisible());
});

type Row = { rowHeader: string; cells: string[] };
/** A table as the browser gives it to a screen reader: its headers and, of each row, its name and its cells. */
async function asRead(of: Locator): Promise<{ headers: string[]; rows: Row[] }> {
  const headers: string[] = [];
  const read: Row[] = [];
  for (const line of (await of.ariaSnapshot()).split('\n')) {
    // `- cell "12,00 €"`, `- cell "3 movimentos":` with its parts below, `- cell: texto`.
    const [, role, named, plain] = /^\s*- (columnheader|rowheader|cell|row)\b(?: "((?:[^"\\]|\\.)*)")?(?:: (.*))?/.exec(line) ?? [];
    const text = (named ?? plain ?? '').replaceAll('\u00a0', ' ').replaceAll('\\"', '"');
    if (role === 'columnheader') headers.push(text);
    if (role === 'rowheader') read.push({ rowHeader: text, cells: [] });
    if (role === 'cell') read.at(-1)?.cells.push(text);
  }
  return { headers, rows: read };
}
const plain = (cents: number) => formatMoney(cents).replaceAll('\u00a0', ' ');

test('S-007/AC-13: each figure of "Relatório" and "Evolução" is there for who does not see it, with its row and its column', async ({
  filled: page,
}) => {
  const expected = figuresOf(inMonth(ALL, LAST));
  /** The text of a table, whole: the caption, the headers of the columns and, of each row, its name and this figure. */
  async function expectFigures(name: string, column: string, figures: readonly (readonly [row: string, cents: number])[]) {
    const { headers, rows: read } = await asRead(table(page, name));
    // The first header is the one of the names of the rows.
    const at = headers.indexOf(column) - 1;
    expect(at, `${column} in ${name}: ${headers.join(', ')}`).toBeGreaterThanOrEqual(0);
    expect(read.map(({ rowHeader, cells: of }) => [rowHeader, of[at]])).toEqual(
      figures.map(([row, cents]) => [expect.stringContaining(row), expect.stringContaining(plain(cents))]),
    );
  }
  for (const width of [1280, 320]) {
    await page.setViewportSize({ width, height: 800 });
    await page.goto('/relatorio');
    await expect.poll(() => cells(table(page, report.spendingByCategory))).toHaveLength(expected.spendingByCategory.length);
    await expectToFit(page, width);
    for (const [label, cents] of [
      [report.income, expected.income],
      [report.spending, expected.spending],
      [report.balance, expected.balance],
      [report.fixed.total, expected.fixed],
      [report.fixed.other, expected.other],
    ] as const) {
      // A term and what it is of, one right after the other.
      const said = (await main(page).ariaSnapshot()).replaceAll('\u00a0', ' ').replaceAll('"', '');
      expect(said).toMatch(new RegExp(`- term: ${label}\\n\\s*- definition(: |:\\n\\s*- link )${plain(cents).replace('.', '\\.')}`));
    }
    const named = (some: readonly { name: string; cents: number }[]) => some.map(({ name, cents }) => [name, cents] as const);
    await expectFigures(report.spendingByCategory, report.total, named(expected.spendingByCategory));
    await expectFigures(report.incomeByCategory, report.total, named(expected.incomeByCategory));
    await expectFigures(report.groups.heading, report.total, named(expected.places));

    await page.goto('/evolucao');
    await expect(table(page, evolution.months).locator('tbody tr')).toHaveCount(MONTHS.length);
    const months = [...MONTHS].reverse().map((month) => [formatMonth(month), figuresOf(inMonth(ALL, month))] as const);
    for (const [column, of] of [
      [evolution.income, 'income'],
      [evolution.spending, 'spending'],
      [evolution.balance, 'balance'],
    ] as const) {
      await expectFigures(evolution.months, column, months.map(([month, figures]) => [month, figures[of]] as const));
    }
  }
});
