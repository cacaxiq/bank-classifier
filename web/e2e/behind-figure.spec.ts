// SP-012 Behavior 6 and 7 on the real program: each kind of link of the report,
// opened by its address, shows the movements of that figure and their sum.
// The sums are added up here, from the rows of the file.
import type { Page } from '@playwright/test';
import { formatMoney } from '../src/format';
import { messages } from '../src/messages';
import { movementsOf, type Limits } from '../src/screens/transactions/address';
import { inEveryLook } from './checks';
import { button, copy as columnsCopy, expect, expectResult, read, step, test } from './importing';
import { categoryOf, count, dialog, rows, UNCATEGORIZED } from './movements';
import { readToken } from './harness.mjs';
import { bankExport, inMemory } from './statement.mjs';

const { list: copy, summary } = messages.transactions;
const SHOPPING = 'Supermercado';
const EATING = 'Restauração';
const HOME = 'Contas da casa';
const SALARY = 'Salário';
const BILL = 'Pagamento do cartão de crédito';
type Row = readonly [date: string, description: string, amount: string, category: string];
const ROWS: readonly Row[] = [
  ['02-04-2026', 'TRF ORDENADO EMPRESA X', '1500.00', SALARY],
  ['01-04-2026', 'CAFE 44 CENTRAL', '-1.10', EATING],
  ['31-03-2026', 'TRF ORDENADO EMPRESA X', '1480.00', SALARY],
  ['30-03-2026', 'VIS PAGAMENTO CARTAO DE CREDITO', '-300.00', BILL],
  ['27-03-2026', 'CAFE 33 CENTRAL', '-1.30', EATING],
  ['25-03-2026', 'COMPRA CONTINENTE MATOSINHOS', '-45.10', SHOPPING],
  // A refund: the category costs less.
  ['24-03-2026', 'COMPRA CONTINENTE MATOSINHOS', '5.10', SHOPPING],
  ['20-03-2026', 'DD EDP COMERCIAL', '-61.84', HOME],
  ['15-03-2026', 'LOJA INVENTADA', '-20.00', UNCATEGORIZED],
  ['14-03-2026', 'TRF DE ALGUEM', '35.00', UNCATEGORIZED],
  ['03-03-2026', 'CAFE 11 CENTRAL', '-2.20', EATING],
  ['28-02-2026', 'CAFE 11 CENTRAL', '-9.90', EATING],
];
const inMarch = ROWS.filter(([date]) => date.endsWith('-03-2026'));
const cents = ([, , amount]: Row) => Math.round(Number(amount) * 100);
const isOut = (row: Row) => cents(row) < 0;
const of =
  (...names: string[]) =>
  ([, , , category]: Row) =>
    names.includes(category);
const isSpending = (row: Row) => of(SHOPPING, EATING, HOME)(row) || (of(UNCATEGORIZED)(row) && isOut(row));
const isIncome = (row: Row) => of(SALARY)(row) || (of(UNCATEGORIZED)(row) && !isOut(row));

const words = (page: Page) => page.locator('.filter__limits');
const total = (page: Page) => page.locator('.filter__sum');

/** The list of this figure: which rows, what is said above them, and their sum in the sense of the figure. */
async function expectBehind(page: Page, said: string, expected: readonly Row[], sense: 1 | -1) {
  await expect(words(page)).toHaveText(`março de 2026${said}`);
  const sum = expected.reduce((all, row) => all + cents(row), 0) * sense;
  await expect(total(page)).toHaveText(`Total destes movimentos: ${formatMoney(sum)}`);
  await expect(rows(page).getByRole('rowheader')).toHaveText(expected.map(([, description]) => description));
}

test('SP-012 Behavior 6 and 7, SP-012/TC-4: each kind of link of the report, by its address @a11y', async ({
  importing: page,
  application,
}) => {
  test.setTimeout(60_000);
  await read(page, inMemory('tres-meses.csv', bankExport(ROWS.map(([date, text, amount]) => [date, text, amount] as const))));
  await button(page, columnsCopy.submit).click();
  await expectResult(page, `${ROWS.length} movimentos importados.`);
  const ask = async (path: string) => {
    const answer = await page.request.get(`${application.origin}/api${path}`, {
      headers: { Authorization: `Bearer ${readToken(application.folder)}` },
    });
    expect(answer.ok()).toBe(true);
    return answer.json();
  };
  const categories = (await ask('/categories')) as { id: string; name: string }[];
  const idOf = (name: string) => categories.find((one) => one.name === name)!.id;
  const [{ id: accountId }] = (await ask('/accounts')) as [{ id: string }];
  const { items } = (await ask('/transactions')) as { items: { id: string; description: string }[] };
  const groupId = items.find(({ description }) => description === 'CAFE 33 CENTRAL')!.id;

  const open = (limits: Limits) => page.goto(movementsOf({ from: '2026-03', to: '2026-03', ...limits }));
  const fixed = of(HOME);
  const figures: [Limits, string, (row: Row) => boolean, 1 | -1][] = [
    [{ countedAs: 'income' }, ' · Receitas', isIncome, 1],
    [{ countedAs: 'spending' }, ' · Despesas', isSpending, -1],
    [{ countedAs: 'counted' }, ' · Receitas e despesas', (row) => isIncome(row) || isSpending(row), 1],
    [{ categoryId: idOf(SHOPPING) }, ` · ${SHOPPING}`, of(SHOPPING), -1],
    [{ categoryId: idOf(SALARY) }, ` · ${SALARY}`, of(SALARY), 1],
    [{ categoryId: idOf(UNCATEGORIZED), direction: 'out' }, ` · ${UNCATEGORIZED} · Saídas`, (row) => of(UNCATEGORIZED)(row) && isOut(row), -1],
    [{ categoryId: idOf(UNCATEGORIZED), direction: 'in' }, ` · ${UNCATEGORIZED} · Entradas`, (row) => of(UNCATEGORIZED)(row) && !isOut(row), 1],
    [{ countedAs: 'spending', fixedCommitment: true }, ' · Compromissos fixos', fixed, -1],
    [{ countedAs: 'spending', fixedCommitment: false }, ' · Outras despesas', (row) => isSpending(row) && !fixed(row), -1],
    [{ countedAs: 'spending', accountId }, ' · Despesas · Conta à ordem CGD', isSpending, -1],
  ];
  for (const [limits, said, isBehind, sense] of figures) {
    await test.step(said, async () => {
      await open(limits);
      await expectBehind(page, said, inMarch.filter(isBehind), sense);
      await expect(step(page, summary.heading)).toHaveCount(0);
    });
  }
  // Both sides of what has no category: the most repeated first, as anywhere.
  await open({ categoryId: idOf(UNCATEGORIZED) });
  await expect(words(page)).toHaveText(`março de 2026 · ${UNCATEGORIZED}`);
  await expect(total(page)).toHaveText(`Total destes movimentos: ${formatMoney(1500)}`);
  await expect(page.getByRole('combobox', { name: messages.transactions.order.label })).toHaveValue('most_repeated');

  // A place, whatever its numbers, and a correction there: the total is of what is left.
  const cafes = inMarch.filter(([, description]) => description.startsWith('CAFE'));
  await open({ groupId, direction: 'out', countedAs: 'counted' });
  await expectBehind(page, ' · Movimentos como «CAFE 33 CENTRAL»', cafes, -1);
  await inEveryLook(page, () => expect(total(page)).toBeVisible());
  await page.setViewportSize({ width: 1280, height: 800 });
  await categoryOf(page, 'CAFE 33 CENTRAL').selectOption(BILL);
  await expect(dialog(page)).toBeVisible();
  await button(page, messages.rules.proposal.decline).click();
  await expectBehind(page, ' · Movimentos como «CAFE 33 CENTRAL»', cafes.slice(1), -1);
  await expect(page.getByRole('link', { name: copy.toReport })).toHaveAttribute('href', '/relatorio?month=2026-03');

  await page.getByRole('link', { name: copy.showAll }).click();
  await expect(count(page, `${ROWS.length} movimentos`)).toBeVisible();
  await expect(step(page, summary.heading)).toBeVisible();
  // A category alone is as before, and has its total too.
  await page.getByRole('link', { name: SHOPPING, exact: true }).click();
  await expect(page.getByText(`Só a categoria «${SHOPPING}»`)).toBeVisible();
  await expect(total(page)).toHaveText(`Total destes movimentos: ${formatMoney(4000)}`);
  await expect(step(page, summary.heading)).toBeVisible();
});

test('SP-012 Behavior 7: a group whose import was deleted @a11y', async ({ importing: page }) => {
  await page.goto('/movimentos?group_id=00000000-0000-4000-8000-000000000009&from=2026-03&to=2026-03');
  await expect(page.getByText(copy.groupGone)).toBeVisible();
  await inEveryLook(page, () => expect(page.getByRole('link', { name: copy.showAll })).toBeVisible());
});

test('SP-018 with a month: walking what has no category loses nothing and stays in the month', async ({ importing: page }) => {
  const file = Array.from({ length: 70 }, (_, index) => {
    const number = String(index + 1).padStart(2, '0');
    return [`${String((index % 28) + 1).padStart(2, '0')}-03-2026`, `SITIO INVENTADO ${number}`, '-1.00'] as const;
  });
  await read(page, inMemory('mes.csv', bankExport([['01-04-2026', 'DE ABRIL', '-7.00'], ...file])));
  await button(page, columnsCopy.submit).click();
  await expectResult(page, '71 movimentos importados.');
  await page.goto('/movimentos?from=2026-03&to=2026-03&counted_as=spending');
  await expect(count(page, '70 movimentos')).toBeVisible();
  const shown = () => rows(page).getByRole('rowheader').allTextContents();
  const met = new Set(await shown());
  expect(met.size).toBe(50);
  // One leaves the list: the next page still begins at the first she has not seen.
  await categoryOf(page, [...met][0]!).selectOption(BILL);
  await button(page, messages.rules.proposal.decline).click();
  await expect(count(page, '69 movimentos')).toBeVisible();
  await expect(total(page)).toHaveText(`Total destes movimentos: ${formatMoney(6900)}`);
  // The one that came up to fill the page is on the screen now.
  (await shown()).forEach((description) => met.add(description));
  expect(met.size).toBe(51);
  await button(page, messages.pages.next).click();
  await expect(step(page, copy.heading)).toBeFocused();
  (await shown()).forEach((description) => met.add(description));
  expect(met.size).toBe(70);
  expect(met.has('DE ABRIL')).toBe(false);
});
