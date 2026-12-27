// The limits of PRD §6, through the screens of the delivered file: every report
// under 2 seconds with 20 000 movements, and 5 000 more rows in under 10.
import type { APIRequestContext, Locator, Page } from '@playwright/test';
import { formatCount, formatMoney, formatMonth } from '../src/format';
import { messages } from '../src/messages';
import { askingDirectly, fillAccount } from '../e2e/filling';
import type { Application } from '../e2e/harness.mjs';
import { button, copy as columnsCopy, expectResult, fileCopy, fileField, select } from '../e2e/importing';
import { rows } from '../e2e/movements';
import { figure, goTo, table } from '../e2e/reading-reports';
import { inMemory, spreadsheet } from '../e2e/statement.mjs';
import { expect, test as base } from '../e2e/test';
import {
  ACCOUNTS,
  fileOf,
  IMPORTED_ROWS,
  LONGEST,
  MONTHS,
  moreMovements,
  MOVEMENTS,
  movementsOf,
  ofMonth,
  placesOf,
  RULE_TEXTS,
  RULES,
  totalsOf,
} from './many';
import { measured, timeAgainst } from './measure';
import { newProgram } from './program.mjs';

const { evolution, groups, report, transactions } = messages;
const ALL = ACCOUNTS.flatMap((_, index) => movementsOf(index));
/** The targets of the PRD: never raised to pass. */
const SCREEN_SECONDS = 2;
const IMPORT_SECONDS = 10;
/** Much more than any target: until it is a fault. */
const GIVES_UP_MS = 30_000;
/** The slowest of these is the one that counts. */
const TIMES = 3;

/** The data is put in without the screen, once: it is not what is measured. */
async function fill(request: APIRequestContext, application: Application) {
  const ask = askingDirectly(request, application);
  const spending = (await ask.get<{ id: string; kind: string }[]>('/categories')).filter(({ kind }) => kind === 'spending');
  // The rules first: each one is applied to all that is there.
  for (const [index, text] of RULE_TEXTS.entries()) {
    await ask.post('/rules', { data: { text, direction: 'out', category_id: spending[index % spending.length]!.id } });
  }
  for (const [index, account] of ACCOUNTS.entries()) {
    const file = fileOf(movementsOf(index), account.type === 'credit_card');
    await fillAccount(ask, { ...account, file, headerRow: 1, columns: ['Data', 'Descrição', 'Montante'] });
  }
}

/** One program for the file, filled once; a test that fails gives the next one another. */
const test = base.extend<object, { filled: Application }>({
  filled: [
    async ({ playwright }, use) => {
      const program = newProgram();
      try {
        const application = { origin: await program.open(), folder: program.folder };
        const request = await playwright.request.newContext();
        await fill(request, application);
        await request.dispose();
        await use(application);
      } finally {
        await program.remove();
      }
    },
    { scope: 'worker', timeout: 240_000 },
  ],
  application: async ({ filled }, use) => use(filled),
});

/**
 * Waits, frame by frame, for the screen that has these texts and this number
 * of rows in its tables, with nothing on its way or faded. `expect` looks
 * again only after a while, longer each time, and would add that to a time.
 */
async function arrived(page: Page, texts: readonly string[], tableRows: number) {
  await page.waitForFunction(
    ([wanted, least]) => {
      const shown = document.querySelector('main');
      if (!shown || shown.querySelector('[aria-busy="true"], .skeleton')) return false;
      const text = shown.textContent!.replaceAll('\u00a0', ' ');
      return wanted.every((one) => text.includes(one)) && shown.querySelectorAll('tbody tr').length >= least;
    },
    [texts.map((text) => text.replaceAll('\u00a0', ' ')), tableRows] as const,
    { timeout: GIVES_UP_MS },
  );
}

test('PRD §6: every report opens in under 2 seconds with 20 000 movements, 24 months, two accounts and 200 rules', async ({
  page,
  startupAddress,
}) => {
  expect(ALL).toHaveLength(MOVEMENTS);
  expect(RULE_TEXTS).toHaveLength(RULES);
  const last = MONTHS.at(-1)!;
  const [everything, ofLast] = [totalsOf(ALL), totalsOf(ofMonth(ALL, last))];
  const places = placesOf(ALL);
  const inNavigation = (name: string) => page.getByRole('navigation').getByRole('link', { name, exact: true });
  const monthRows = () => table(page, evolution.months).locator('tbody tr');
  const from = () => select(page, evolution.from);

  await page.goto(startupAddress);
  await expect(rows(page)).toHaveCount(50);

  type Opening = {
    name: string;
    before: () => Promise<unknown>;
    press: () => Promise<unknown>;
    /** The last things to come: until they are there the time runs. */
    last: { texts: readonly string[]; tableRows: number };
    /** That each figure is the right one, in its place. */
    there: () => Promise<unknown>;
  };
  const click = (link: Locator) => () => link.click();
  const openings: Opening[] = [
    {
      name: 'Movimentos',
      before: () => goTo(page, messages.settings.title),
      press: click(inNavigation(transactions.title)),
      last: { texts: [transactions.summary.heading, formatMoney(everything.income), formatMoney(everything.spending)], tableRows: 50 },
      async there() {
        await expect(figure(page, transactions.summary.income)).toHaveText(formatMoney(everything.income));
        await expect(figure(page, transactions.summary.spending)).toHaveText(formatMoney(everything.spending));
        await expect(page.getByText(`${formatCount(MOVEMENTS)} movimentos`, { exact: true })).toBeVisible();
        await expect(rows(page)).toHaveCount(50);
      },
    },
    {
      name: 'Relatório',
      before: () => goTo(page, messages.settings.title),
      press: click(inNavigation(report.title)),
      last: { texts: [formatMoney(ofLast.balance), formatMoney(ofLast.spending), report.groups.heading], tableRows: 10 },
      async there() {
        await expect(figure(page, report.balance)).toHaveText(formatMoney(ofLast.balance));
        await expect(figure(page, report.spending)).toHaveText(formatMoney(ofLast.spending));
        await expect(table(page, report.groups.heading).locator('tbody tr')).toHaveCount(10);
      },
    },
    ...([['24 months', MONTHS], ['60 months', LONGEST]] as const).map(
      ([name, months]): Opening => ({
        name: `Evolução ${name}`,
        async before() {
          await goTo(page, evolution.title);
          await expect(monthRows()).toHaveCount(12);
        },
        press: () => from().selectOption(months[0]!),
        last: { texts: [formatMonth(months[0]!), formatMoney(ofLast.balance)], tableRows: months.length },
        async there() {
          await expect(monthRows()).toHaveCount(months.length);
          await expect(monthRows().filter({ hasText: formatMonth(last) })).toContainText(formatMoney(ofLast.balance));
          await expect(page.locator('.months svg').first()).toBeVisible();
        },
      }),
    ),
    {
      name: 'Grupos with everything',
      before: () => goTo(page, messages.settings.title),
      press: click(inNavigation(groups.title)),
      last: { texts: [places.largest.name, formatMoney(places.largest.cents)], tableRows: 50 },
      async there() {
        await expect(page.getByText(`${formatCount(places.count)} grupos`, { exact: true })).toBeVisible();
        const first = table(page, groups.list.heading.out).locator('tbody tr').first();
        await expect(first).toContainText(places.largest.name);
        await expect(first).toContainText(formatMoney(places.largest.cents));
      },
    },
  ];
  for (const { name, before, press, last: awaited, there } of openings) {
    const measure = `${name} with 20 000 movements`;
    const times: number[] = [];
    for (let time = 0; time < TIMES; time += 1) {
      await before();
      await arrived(page, [], 0);
      const start = performance.now();
      await press();
      await arrived(page, awaited.texts, awaited.tableRows).catch((failure: unknown) => {
        measured({ name: measure, ...timeAgainst(performance.now() - start, SCREEN_SECONDS, 'and it was not there') });
        throw failure;
      });
      times.push(performance.now() - start);
      await there();
    }
    measured({ name: measure, ...timeAgainst(Math.max(...times), SCREEN_SECONDS, `the slowest of ${TIMES}`) });
  }
});

test('SP-005/TC-12, PRD §6: 5 000 rows more, in CSV and in Excel, in under 10 seconds each, beside 20 000', async ({
  page,
  startupAddress,
}) => {
  await page.goto(startupAddress);
  await expect(page.getByText(`${formatCount(MOVEMENTS)} movimentos`, { exact: true })).toBeVisible();
  for (const [kind, file] of [
    ['CSV', inMemory('mais.csv', fileOf(moreMovements()))],
    ['Excel', spreadsheet('synthetic-5000-movements.xlsx')],
  ] as const) {
    await goTo(page, messages.import.title);
    await select(page, fileCopy.account).selectOption(ACCOUNTS[0].name);
    await fileField(page).setInputFiles(file);

    const name = `Import of 5 000 rows in ${kind} beside 20 000 movements`;
    const start = performance.now();
    let read = 0;
    let hers = 0;
    try {
      await button(page, fileCopy.submit).click();
      await expect(button(page, columnsCopy.submit)).toBeEnabled();
      read = performance.now() - start;
      // What passes from the answer to the other button is her time, and is not counted.
      await expect(page.getByRole('table', { name: columnsCopy.reading })).toBeVisible();
      hers = performance.now() - start - read;
      await button(page, columnsCopy.submit).click();
      await expectResult(page, `${formatCount(IMPORTED_ROWS)} movimentos importados.`);
    } catch (failure) {
      measured({ name, value: `not imported after ${((performance.now() - start) / 1000).toFixed(2)} s`, target: `under ${IMPORT_SECONDS} s`, met: false });
      throw failure;
    }
    const whole = performance.now() - start - hers;
    measured({
      name,
      ...timeAgainst(whole, IMPORT_SECONDS, `reading ${(read / 1000).toFixed(2)} s, importing ${((whole - read) / 1000).toFixed(2)} s`),
    });
  }
  await goTo(page, transactions.title);
  await expect(page.getByText(`${formatCount(MOVEMENTS + 2 * IMPORTED_ROWS)} movimentos`, { exact: true })).toBeVisible();
});
