// The journeys of the PRD, J1 to J6, one after the other on the same data, as
// they happen to a person: each from its start to its end, on the delivered
// file, timed, with every figure compared with the rows of the invented files.
import type { Page } from '@playwright/test';
import { formatCount, formatDate, formatMoney } from '../src/format';
import { messages } from '../src/messages';
import { readToken } from '../e2e/harness.mjs';
import { button, copy as columnsCopy, expectResult, fileCopy, fileField, reading, resultCopy, select, step } from '../e2e/importing';
import { categoryOf, dialog, notice, rows } from '../e2e/movements';
import { cells, expectEvolution, expectReport, figure, goTo, main, money, table } from '../e2e/reading-reports';
import { cardExport, inMemory, table as plainTable } from '../e2e/statement.mjs';
import { expect, test as base } from '../e2e/test';
import {
  CARD,
  CHECKING,
  CULTURE,
  EATING,
  figuresOf,
  history as invented,
  HOUSING,
  inMonth,
  LAST,
  makeSpending,
  MONTHS,
  placesOf,
  RENT,
  rowsOfFile,
  SHOPPING,
  spentIn,
  UNCATEGORIZED,
  type Movement,
} from '../e2e/year';
import { journey, measured } from './measure';
import { newProgram, type Program } from './program.mjs';
import { amountsAsWritten, foundIn } from './private';

const { accounts, categories, evolution, firstRun, groups, history, navigation, report, rules, settings, transactions } = messages;
const { entries } = navigation;
const FILES = { first: 'movimentos-inventados.csv', second: 'movimentos-de-marco.csv', card: 'cartao-inventado.csv' };
const EATING_OUT = 'Comer fora inventado';
const DECORATION = 'Decoração inventada';
const BEFORE_LAST = MONTHS.at(-2)!;

type Fixtures = { program: Program; pageRequests: { all: number } };
const test = base.extend<Fixtures>({
  // No program is open when the test starts: opening it is the first thing she does.
  application: async ({ program }, use) => use({ origin: 'http://127.0.0.1', folder: program.folder }),
  allowedOrigins: async ({}, use) => use(new Set<string>()),
  program: async ({}, use) => {
    const program = newProgram();
    await use(program);
    await program.remove();
  },
  pageRequests: async ({ context }, use) => {
    const requests = { all: 0 };
    context.on('request', () => (requests.all += 1));
    await use(requests);
  },
});

const heading = (page: Page, name: string) => page.getByRole('heading', { level: 1, name, exact: true });
const inNavigation = (page: Page, name: string) => page.getByRole('navigation').getByRole('link', { name, exact: true });
/** The names and the totals of a table of totals, to compare with the rows. */
const linesOf = (some: readonly { name: string; cents: number }[]) => some.map(({ name, cents }) => [name, money(cents)]);

/** "Movimentos" says the totals of all these movements. */
async function expectTotals(page: Page, all: readonly Movement[]): Promise<number> {
  const { summary } = transactions;
  const expected = figuresOf(all);
  await expect(figure(page, summary.income)).toHaveText(formatMoney(expected.income));
  await expect(figure(page, summary.spending)).toHaveText(formatMoney(expected.spending));
  await expect(figure(page, summary.balance)).toHaveText(formatMoney(expected.balance));
  await expect.poll(() => cells(table(page, summary.spendingByCategory))).toEqual(linesOf(expected.spendingByCategory));
  await expect.poll(() => cells(table(page, summary.incomeByCategory))).toEqual(linesOf(expected.incomeByCategory));
  return 3 + expected.spendingByCategory.length + expected.incomeByCategory.length;
}

test('SP-022/TC-3: J1 to J6, from the first opening to nothing left, without a request to another address', async ({
  page: firstPage,
  context,
  program,
  allowedOrigins,
  outsideRequests,
  pageRequests,
}) => {
  /** The program opened by its icon, and the page it opens. */
  const openProgram = async (page: Page) => {
    const origin = await program.open();
    allowedOrigins.add(origin);
    await page.goto(`${origin}/#token=${readToken(program.folder)}`);
  };
  const all = invented();
  const checking = all.filter(({ account }) => account === CHECKING);
  const card = all.filter(({ account }) => account === CARD);
  const known = checking.filter(({ date }) => !date.startsWith(LAST));
  /** The rent she corrects herself: the others follow her rule. */
  let byHand = '';
  /** Its first files, with nothing of hers. */
  let asNew = '';

  await journey('J1 the first time', 300, async (she, count) => {
    const page = firstPage;
    await she.does(() => openProgram(page));
    await expect(heading(page, firstRun.title)).toBeVisible();
    asNew = program.kept();
    await she.does(() => page.getByRole('textbox', { name: accounts.form.name }).fill(CHECKING));
    await she.does(() => button(page, accounts.form.submit).click());
    await expect(heading(page, accounts.title)).toBeVisible();
    await she.does(() => main(page).getByRole('link', { name: accounts.import }).click());
    // Names no list has, but for one: nothing is proposed, and it is remembered.
    const file = [['Data', 'Coisa', 'Quanto'], ...rowsOfFile(known, CHECKING)];
    await she.does(() => fileField(page).setInputFiles(inMemory(FILES.first, plainTable(file))));
    await she.does(() => button(page, fileCopy.submit).click());
    await expect(page.getByText(columnsCopy.unknown)).toBeVisible();
    for (const [name, column] of [[columnsCopy.date, 'Data'], [columnsCopy.description, 'Coisa'], [columnsCopy.amount, 'Quanto']] as const) {
      await she.does(() => select(page, name).selectOption(column));
    }
    const [newest] = [...known].sort((one, other) => other.date.localeCompare(one.date));
    await expect(reading(page).nth(1)).toContainText(newest!.description);
    await she.does(() => button(page, columnsCopy.submit).click());
    await expectResult(page, `${formatCount(known.length)} movimentos importados.`);
    await she.does(() => page.getByRole('link', { name: resultCopy.transactions }).click());
    count(await expectTotals(page, known));

    // One correction, and the rule it offers.
    await she.does(() => page.getByRole('link', { name: transactions.summary.categorize.other }).click());
    const rent = rows(page).filter({ hasText: RENT }).first();
    byHand = await rent.getByRole('cell').first().innerText();
    await she.does(() => categoryOf(page, RENT).first().selectOption(HOUSING));
    await expect(dialog(page)).toBeVisible();
    await she.does(() => button(page, rules.proposal.submit).click());
    all.filter(({ description }) => description === RENT).forEach((one) => (one.category = HOUSING));
    const others = known.filter(({ description }) => description === RENT).length - 1;
    await expect(notice(page)).toContainText(`${others} movimentos foram alterados.`);
    count(await expectTotals(page, known));
  });

  await firstPage.close();
  await program.close();
  const page = await context.newPage();

  await journey('J2 every month', 60, async (she, count) => {
    const fromBefore = checking.filter(({ date }) => date.startsWith(BEFORE_LAST));
    const newOnes = checking.filter(({ date }) => date.startsWith(LAST));
    const file = [['Data', 'Coisa', 'Quanto'], ...rowsOfFile([...fromBefore, ...newOnes], CHECKING)];
    await she.does(() => openProgram(page));
    await she.does(() => inNavigation(page, entries.import).click());
    await she.does(() => fileField(page).setInputFiles(inMemory(FILES.second, plainTable(file))));
    await she.does(() => button(page, fileCopy.submit).click());
    // No mapping is asked.
    await expect(step(page, messages.import.remembered.heading)).toBeFocused();
    await expect(select(page, columnsCopy.date)).toHaveCount(0);
    await she.does(() => button(page, columnsCopy.submit).click());
    await expectResult(page, `${newOnes.length} movimentos importados.`);
    await expect(page.getByText(`${fromBefore.length} movimentos já existiam nesta conta`)).toBeVisible();
    await she.does(() => goTo(page, report.title));
    // The rent of the new month has its category from the rule.
    count(await expectReport(page, checking, LAST));
  });

  await journey('J3 the card', undefined, async (she, count) => {
    await she.does(() => goTo(page, accounts.title));
    await she.does(() => button(page, accounts.create).click());
    const form = page.getByRole('dialog', { name: accounts.form.title });
    await she.does(() => form.getByRole('textbox').fill(CARD));
    await she.does(() => form.getByRole('radio', { name: accounts.types.credit_card }).check());
    await she.does(() => button(page, accounts.form.submit).click());
    await expect(form).toHaveCount(0);
    await she.does(() => page.getByRole('status').getByRole('link', { name: accounts.import }).click());
    await expect(select(page, fileCopy.account).locator('option:checked')).toHaveText(CARD);
    await she.does(() => fileField(page).setInputFiles(inMemory(FILES.card, cardExport(rowsOfFile(card, CARD)))));
    await she.does(() => button(page, fileCopy.submit).click());
    await expect(page.getByRole('checkbox', { name: columnsCopy.sign.label })).toBeChecked();
    await she.does(() => button(page, columnsCopy.submit).click());
    await expectResult(page, `${card.length} movimentos importados.`);
    await she.does(() => page.getByRole('link', { name: resultCopy.transactions }).click());
    count(await expectTotals(page, all));
    // The bill is in no total: what was bought with it is.
    await expect(page.getByRole('region', { name: transactions.summary.internalTransfers.heading })).toBeVisible();
    await she.does(() => goTo(page, report.title));
    count(await expectReport(page, all, LAST));
  });

  await journey('J4 reading the report', undefined, async (she, count) => {
    await she.does(() => goTo(page, transactions.title));
    await she.does(() => goTo(page, report.title));
    count(await expectReport(page, all, LAST));
    await she.does(() => button(page, report.previous).click());
    count(await expectReport(page, all, BEFORE_LAST));

    // One figure, down to its movements.
    const spent = inMonth(all, BEFORE_LAST).filter(({ category }) => category === SHOPPING);
    await she.does(() => table(page, report.spendingByCategory).getByRole('link', { name: SHOPPING }).click());
    await expect(page.locator('.filter__sum')).toHaveText(
      transactions.list.sum.replace('{total}', formatMoney(spentIn(spent, SHOPPING))),
    );
    await expect(rows(page)).toHaveCount(spent.length);
    for (const { date, description, cents } of spent) {
      await expect(rows(page).filter({ hasText: description }).filter({ hasText: formatDate(date) })).toContainText(formatMoney(cents));
    }
    count(1 + spent.length);
    await she.does(() => page.getByRole('link', { name: transactions.list.toReport }).click());
    await expect(select(page, report.month)).toHaveValue(BEFORE_LAST);

    await she.does(() => goTo(page, evolution.title));
    count(await expectEvolution(page, all, MONTHS));
    await she.does(() => select(page, evolution.category).selectOption({ label: CULTURE }));
    const followed = table(page, evolution.categoryTable.replace('{category}', CULTURE));
    await expect
      .poll(async () => (await cells(followed)).map(([, total]) => total))
      .toEqual([...MONTHS].reverse().map((month) => money(spentIn(inMonth(all, month), CULTURE))));
    count(MONTHS.length);

    await she.does(() => goTo(page, groups.title));
    const places = placesOf(all);
    await expect
      .poll(async () => (await cells(table(page, groups.list.heading.out))).map(([name, number, total]) => [name, number, total]))
      .toEqual(
        places.map(({ name, count: times, cents }) => [
          name,
          `${times} ${times === 1 ? groups.list.unit.one : groups.list.unit.other}`,
          money(cents),
        ]),
      );
    count(places.length * 2);
  });

  await journey('J5 tidying up', undefined, async (she, count) => {
    await she.does(() => goTo(page, categories.title));
    await she.does(() => button(page, `Mudar o nome da categoria «${EATING}»`).click());
    await she.does(() => page.getByRole('textbox', { name: categories.form.name }).fill(EATING_OUT));
    await she.does(() => button(page, categories.rename.submit).click());
    await expect(notice(page)).toContainText(`chama-se agora «${EATING_OUT}»`);
    makeSpending(EATING_OUT, { fixed: false });
    all.filter(({ category }) => category === EATING).forEach((one) => (one.category = EATING_OUT));

    await she.does(() => button(page, categories.create).click());
    await she.does(() => page.getByRole('dialog').getByRole('textbox').fill(DECORATION));
    await she.does(() => button(page, categories.form.submit).click());
    await expect(notice(page)).toContainText(`Categoria «${DECORATION}» criada.`);
    makeSpending(DECORATION, { fixed: false });

    const mark = page.getByRole('checkbox', { name: `Compromisso fixo de «${SHOPPING}»`, exact: true });
    await she.does(() => mark.check());
    await expect(page.getByText(`«${SHOPPING}» é agora um compromisso fixo.`)).toBeAttached();
    makeSpending(SHOPPING, { fixed: true });

    // The rule of the rent goes; the one she chose by hand stays.
    await she.does(() => goTo(page, rules.title));
    await she.does(() => button(page, rules.list.deleteOf.replace('{text}', RENT)).click());
    await she.does(() => page.getByRole('alertdialog').getByRole('button', { name: rules.deletion.submit }).click());
    await expect(page.getByRole('alertdialog')).toHaveCount(0);
    all
      .filter(({ description, date }) => description === RENT && formatDate(date) !== byHand)
      .forEach((one) => (one.category = UNCATEGORIZED));

    // The new category is used, and the reports follow all of it.
    await she.does(() => goTo(page, transactions.title));
    const bought = inMonth(all, LAST).find(({ description }) => description.startsWith('LOJA INVENTADA'))!;
    await she.does(() => categoryOf(page, bought.description).selectOption(DECORATION));
    await she.does(() => button(page, rules.proposal.decline).click());
    await expect(dialog(page)).toHaveCount(0);
    bought.category = DECORATION;
    await she.does(() => goTo(page, report.title));
    count(await expectReport(page, all, LAST));
    await she.does(() => button(page, report.previous).click());
    count(await expectReport(page, all, BEFORE_LAST));
    await she.does(() => goTo(page, evolution.title));
    count(await expectEvolution(page, all, MONTHS));
  });

  /** What only she brought: names, descriptions and names of files. */
  const brought = [CHECKING, CARD, EATING_OUT, DECORATION, ...Object.values(FILES), ...new Set(all.map(({ description }) => description))];
  const hers = brought.filter((text) => !asNew.includes(text));

  await journey('J6 leaving', undefined, async (she, count) => {
    await she.does(() => goTo(page, entries.history, history.title));
    const ofCard = main(page).getByRole('row').filter({ hasText: FILES.card });
    await she.does(() => ofCard.getByRole('button', { name: /^Eliminar/ }).click());
    await expect(page.getByRole('alertdialog')).toContainText(`${card.length} movimentos`);
    await she.does(() => page.getByRole('alertdialog').getByRole('button', { name: history.deletion.submit }).click());
    await expect(page.getByText(`Importação eliminada. ${card.length} movimentos removidos.`)).toBeVisible();
    await she.does(() => goTo(page, report.title));
    count(await expectReport(page, all.filter(({ account }) => account === CHECKING), LAST));

    // The same search finds them before, so that finding nothing after is a proof.
    expect(foundIn(program.kept(), hers).length).toBeGreaterThan(20);
    await she.does(() => goTo(page, settings.title));
    await she.does(() => page.getByRole('textbox', { name: /ELIMINAR/ }).fill(settings.deletion.word));
    await she.does(() => button(page, settings.deletion.submit).click());
    await expect(heading(page, firstRun.title)).toBeVisible();
    await expect(page.getByText(settings.deletion.done)).toBeVisible();
  });
  const left = foundIn(program.kept(), hers);
  await program.close();
  const leftAfter = foundIn(program.kept(), hers);
  measured({
    name: 'J6 what is left in the folder of the data',
    value: `${Math.max(left.length, leftAfter.length)} of ${hers.length} names and descriptions, open and closed`,
    target: 'none',
    met: left.length + leftAfter.length === 0,
  });

  const { looks, elsewhere } = program.connections();
  measured({
    name: 'J1 to J6 connections of the program',
    value: `${elsewhere.length === 0 ? 'only 127.0.0.1' : elsewhere.join(' and ')}, in ${looks} looks`,
    target: 'only 127.0.0.1',
    met: elsewhere.length === 0 && looks > 0,
  });
  measured({
    name: 'J1 to J6 requests of the page to another address',
    value: `${outsideRequests.length} of ${pageRequests.all}`,
    target: 'none',
    met: outsideRequests.length === 0 && pageRequests.all > 0,
  });

  // Each file, name, description and amount she used, in what the program wrote.
  const written = program.written();
  const secret = [...brought, ...amountsAsWritten(all.map(({ cents }) => cents))];
  const found = foundIn(written, secret);
  measured({
    name: 'Private data in the output and the log',
    value: `${found.length} of ${secret.length} texts, in ${written.split('\n').length - 1} lines`,
    target: 'none',
    met: found.length === 0 && written.includes('import'),
  });
});
