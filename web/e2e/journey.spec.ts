// SP-004: the first journey (J1) on the real program, from an empty data
// folder to the totals, and the two mistakes that would make them wrong.
// Every request to another host is blocked and fails the test (`test.ts`).
import type { Page, Route } from '@playwright/test';
import { formatMoney } from '../src/format';
import { messages } from '../src/messages';
import { expectAccessible, inEveryLook } from './checks';
import { button, copy, expectResult, read, resultCopy, select, step, tabTo, test } from './importing';
import { bankExport, CARD_MOVEMENTS, cardExport, inMemory, MOVEMENTS, table } from './statement.mjs';
import { expect } from './test';

const { summary: summaryCopy, list: listCopy, title: transactionsTitle } = messages.transactions;
const UNCATEGORIZED = 'Por categorizar';

type Kind = 'in' | 'out' | 'apart';
type Row = readonly [day: string, description: string, amount: string, category: string, kind: Kind];
/** A month with the wording of real exports and invented names, newest first. */
const NAMED: readonly Row[] = [
  ['31', 'TRF ORDENADO EMPRESA X', '1500.00', 'Salário', 'in'],
  ['30', 'COMPRA CONTINENTE MATOSINHOS', '-45.10', 'Supermercado', 'out'],
  ['29', 'COM.MAN.CONTA PACOTE', '-5.20', 'Comissões bancárias', 'out'],
  ['29', 'IMPOSTO SELO', '-0.21', 'Comissões bancárias', 'out'],
  ['28', 'LEV ATM 0000 RUA INVENTADA', '-40.00', 'Levantamentos', 'out'],
  ['27', 'VIS PAGAMENTO CARTAO DE CREDITO', '-300.00', 'Pagamento do cartão de crédito', 'apart'],
  ['26', 'PAG BXVAL- 0000 VIAVERDE', '-18.45', 'Transportes e combustível', 'out'],
  ['25', 'TRF MB WAY P/ NOME INVENTADO', '-12.50', UNCATEGORIZED, 'out'],
  ['24', 'TRF MB WAY DE NOME INVENTADO', '15.00', UNCATEGORIZED, 'in'],
  ['23', 'COMPRA 0000 LOJA INVENTADA', '-1059.90', UNCATEGORIZED, 'out'],
];
/** Two equal coffees each day: both are movements (S-002/AC-7). */
const COFFEES = Array.from({ length: 44 }, (_, index): Row => {
  const day = String(22 - Math.floor(index / 2)).padStart(2, '0');
  return [day, 'QUIOSQUE DE LADO NENHUM', '-1.20', UNCATEGORIZED, 'out'];
});
const ROWS = [...NAMED, ...COFFEES];
const fileOf = (rows: readonly Row[]) => bankExport(rows.map(([day, text, amount]) => [day, text, amount]));

const cents = (amount: string) => Math.round(Number(amount) * 100);
const sumOf = (rows: readonly Row[]) => rows.reduce((sum, [, , amount]) => sum + cents(amount), 0);
const only = (kind: Kind) => ROWS.filter((row) => row[4] === kind);

const heading = (page: Page, name: string) => page.getByRole('heading', { level: 1, name, exact: true });
const rowsOf = (page: Page, name: string) =>
  page.getByRole('table', { name, exact: true }).locator('tbody').getByRole('row');
const figure = (page: Page, label: string) =>
  page.locator('dt', { hasText: label }).locator('xpath=..').getByRole('definition').first();

/** The table of a side has the sums of the file, to the cent, largest first. */
async function expectSide(page: Page, caption: string, kind: 'in' | 'out') {
  const sign = kind === 'in' ? 1 : -1;
  const totals = new Map<string, number>();
  for (const [, , amount, category] of only(kind)) {
    totals.set(category, (totals.get(category) ?? 0) + sign * cents(amount));
  }
  const expected = [...totals].sort(([, one], [, other]) => other - one);
  await expect(rowsOf(page, caption).getByRole('cell')).toHaveText(expected.map(([, total]) => formatMoney(total)));
  await expect(rowsOf(page, caption).locator('.category')).toHaveText(expected.map(([name]) => name));
}

async function expectSummary(page: Page) {
  await expect(figure(page, summaryCopy.income)).toHaveText(formatMoney(sumOf(only('in'))));
  await expect(figure(page, summaryCopy.spending)).toHaveText(formatMoney(-sumOf(only('out'))));
  await expect(figure(page, summaryCopy.balance)).toHaveText(formatMoney(sumOf(ROWS) - sumOf(only('apart'))));
  const days = ROWS.map(([day]) => day).sort();
  await expect(page.getByText(`De ${days[0]}/03/2026 a ${days.at(-1)}/03/2026`)).toBeVisible();
  const apart = page.getByRole('region', { name: summaryCopy.internalTransfers.heading });
  await expect(apart.getByRole('definition')).toHaveText(['1', formatMoney(0), formatMoney(-sumOf(only('apart')))]);
  await expect(apart.getByText(summaryCopy.internalTransfers.cardMissing)).toBeVisible();
  const uncategorized = ROWS.filter(([, , , category]) => category === UNCATEGORIZED).length;
  await expect(page.getByText(`${uncategorized} movimentos ainda não têm categoria.`)).toBeVisible();
  await expectSide(page, summaryCopy.spendingByCategory, 'out');
  await expectSide(page, summaryCopy.incomeByCategory, 'in');
}

/** Holds the import until it is let go, so its answer is late; counts the requests. */
async function slowImport(page: Page) {
  let letGo!: () => void;
  const gate = new Promise<void>((resolve) => (letGo = resolve));
  let requests = 0;
  await page.route('**/api/imports', async (route: Route) => {
    requests += 1;
    await gate;
    // The request of the browser goes on as it is. One made again here would
    // have no file in WebKit, which does not show it to the test.
    await route.continue();
  });
  return { letGo, count: () => requests };
}

test('S-001/AC-4, AC-5, AC-6, AC-10, SP-004/TC-7: from an empty start to the totals, offline @a11y', async ({
  page,
  startupAddress,
}) => {
  const file = inMemory('extrato-março.csv', fileOf(ROWS));
  await page.goto(startupAddress);
  await page.getByRole('textbox', { name: messages.accounts.form.name }).fill('Conta à ordem CGD');
  await button(page, messages.accounts.form.submit).click();
  await expect(heading(page, messages.accounts.title)).toBeVisible();
  await page.getByRole('link', { name: messages.navigation.entries.transactions }).click();
  await expect(page.getByText(messages.transactions.empty)).toBeVisible();
  await inEveryLook(page, () => expect(page.getByText(messages.transactions.empty)).toBeVisible());
  await page.setViewportSize({ width: 1280, height: 800 });

  await page.getByRole('main').getByRole('link', { name: messages.transactions.import }).click();
  await read(page, file);
  await expect(page.getByRole('checkbox', { name: messages.import.moneyIn.confirm })).toHaveCount(0);
  await button(page, copy.submit).click();
  await expectResult(page, `${ROWS.length} movimentos importados.`);
  // SP-004/TC-9
  await expect(page.getByText('Conta: «Conta à ordem CGD» · Ficheiro: «extrato-março.csv»')).toBeVisible();
  await page.getByRole('link', { name: resultCopy.transactions }).click();

  await expect(heading(page, transactionsTitle)).toBeVisible();
  await expect(page).toHaveURL(/\/movimentos$/);
  await expectSummary(page);
  await expect(page.getByText(`${ROWS.length} movimentos`, { exact: true })).toBeVisible();
  const list = rowsOf(page, listCopy.heading);
  await expect(list).toHaveCount(50);
  for (const [index, [day, text, amount, category]] of NAMED.entries()) {
    await expect(list.nth(index).getByRole('rowheader')).toHaveText(text);
    const [date, money] = [list.nth(index).getByRole('cell').nth(0), list.nth(index).getByRole('cell').nth(2)];
    await expect(date).toHaveText(`${day}/03/2026`);
    await expect(money).toHaveText(new RegExp(`${formatMoney(cents(amount))}`));
    // The category is a select, whose text is all of its options.
    await expect(list.nth(index).getByRole('combobox').locator('option:checked')).toHaveText(category);
  }
  await inEveryLook(page, () => expect(list).toHaveCount(50));

  // The other page, by keyboard.
  await page.setViewportSize({ width: 1280, height: 800 });
  await expect(button(page, messages.pages.previous)).toBeDisabled();
  await button(page, messages.pages.next).focus();
  await page.keyboard.press('Enter');
  await expect(list).toHaveCount(ROWS.length - 50);
  await expect(step(page, listCopy.heading)).toBeFocused();
  await expect(step(page, listCopy.heading)).toBeInViewport();
  await expect(button(page, messages.pages.next)).toBeDisabled();
  await tabTo(page, button(page, messages.pages.previous));
  await expectAccessible(page);

  // The same file again adds nothing and changes nothing.
  await page.getByRole('main').getByRole('link', { name: messages.transactions.import }).click();
  await read(page, file);
  await button(page, copy.submit).click();
  await expectResult(page, resultCopy.nothingNew);
  await expect(
    page.getByText(`${ROWS.length} movimentos já existiam nesta conta e não foram importados outra vez.`),
  ).toBeVisible();
  await inEveryLook(page, () => expect(page.getByText(resultCopy.nothingNew)).toBeVisible());
  // The start shows the movements from now on.
  await page.getByRole('link', { name: messages.product.name }).click();
  await expect(heading(page, transactionsTitle)).toBeVisible();
  await expect(page.getByText(`${ROWS.length} movimentos`, { exact: true })).toBeVisible();
  await expectSummary(page);
});

test('S-002/AC-6: of a file that overlaps another, only what is new is added', async ({ importing: page, save }) => {
  await read(page, save('primeira-quinzena.csv', fileOf(ROWS.slice(5))));
  await button(page, copy.submit).click();
  await expectResult(page, `${ROWS.length - 5} movimentos importados.`);
  // The entry of the menu starts again too, and not only the button.
  await page.getByRole('link', { name: messages.navigation.entries.import }).click();
  await expect(page.getByText(messages.file.none)).toBeVisible();
  await read(page, save('mes.csv', fileOf(ROWS)));
  await button(page, copy.submit).click();
  await expectResult(page, '5 movimentos importados.');
  await expect(page.getByText(`${ROWS.length - 5} movimentos já existiam nesta conta`)).toBeVisible();
  await page.getByRole('link', { name: resultCopy.transactions }).click();
  await expectSummary(page);
});

test('SP-004/TC-4: the export of a card is imported only once she confirms, by keyboard @a11y', async ({
  importing: page,
  save,
}) => {
  await read(page, save('cartao.csv', cardExport()));
  await expect(step(page, copy.heading)).toBeFocused();
  const confirmation = page.getByRole('checkbox', { name: messages.import.moneyIn.confirm });
  await expect(page.getByRole('status').filter({ hasText: messages.import.moneyIn.title })).toBeVisible();
  await expect(confirmation).toHaveAccessibleDescription(/^Atenção:.*Se for um extrato de cartão de crédito, importe-o numa conta do tipo.*Se se enganar, pode eliminar a importação no Histórico\.$/);
  await expect(button(page, copy.submit)).toBeDisabled();
  await inEveryLook(page, () => expect(confirmation).not.toBeChecked());

  await page.setViewportSize({ width: 1280, height: 800 });
  await select(page, copy.amount).focus();
  await tabTo(page, confirmation);
  await page.keyboard.press('Space');
  await expect(confirmation).toBeChecked();
  await expect(button(page, copy.submit)).toBeEnabled();
  // Another column is another reading: she confirms again.
  await select(page, copy.date).selectOption('Data valor');
  await expect(confirmation).not.toBeChecked();
  await expect(button(page, copy.submit)).toBeDisabled();
  await expect(confirmation).toBeEnabled();
  await confirmation.check();
  await tabTo(page, button(page, copy.submit));
  await page.keyboard.press('Enter');
  await expectResult(page, `${CARD_MOVEMENTS.length} movimentos importados.`);
});

test('SP-004/TC-4: a file with a salary only is imported once she confirms', async ({ importing: page, save }) => {
  await read(page, save('ordenado.csv', bankExport([['31', 'TRF ORDENADO EMPRESA X', '1500.00']])));
  await expect(page.getByText(messages.import.moneyIn.right)).toBeVisible();
  await page.getByRole('checkbox', { name: messages.import.moneyIn.confirm }).check();
  await button(page, copy.submit).click();
  await expectResult(page, '1 movimento importado.');
  await page.getByRole('link', { name: resultCopy.transactions }).click();
  await expect(figure(page, summaryCopy.income)).toHaveText(formatMoney(150000));
  await expect(page.getByText('Em 31/03/2026')).toBeVisible();
});

test('SP-004/TC-4: the column of debits chosen alone asks too; as much in as out does not', async ({
  importing: page,
  save,
}) => {
  const rows = [
    // With "Crédito" beside it, "Débito" alone is refused (SP-005/TC-7): this file does not name it so.
    ['Data', 'Descrição', 'Débito', 'Entradas'],
    ['05/03/2026', 'CAFE CENTRAL', '1,20', ''],
    ['06/03/2026', 'LOJA INVENTADA', '20,00', ''],
    ['07/03/2026', 'REEMBOLSO', '', '20,00'],
  ];
  await read(page, save('duas-colunas.csv', table(rows)));
  await select(page, copy.date).selectOption('Data');
  await select(page, copy.description).selectOption('Descrição');
  await select(page, copy.amount).selectOption('Débito');
  await expect(page.getByText(messages.import.moneyIn.title)).toBeVisible();
  await expect(button(page, copy.submit)).toBeDisabled();

  const even = [rows[0]!.slice(0, 3), ['05/03/2026', 'CAFE', '-1,20'], ['06/03/2026', 'REEMBOLSO', '1,20']];
  await read(page, save('metade.csv', table(even)));
  await select(page, copy.date).selectOption('Data');
  await select(page, copy.description).selectOption('Descrição');
  await select(page, copy.amount).selectOption('Débito');
  await expect(button(page, copy.submit)).toBeEnabled();
  await expect(page.getByRole('checkbox', { name: messages.import.moneyIn.confirm })).toHaveCount(0);
});

for (const [how, press] of [
  ['a double click', (page: Page) => button(page, copy.submit).dblclick()],
  [
    'Enter held',
    async (page: Page) => {
      await button(page, copy.submit).focus();
      // Down again without up is what the browser reports for a key held.
      for (let times = 0; times < 5; times += 1) {
        await page.keyboard.down('Enter');
      }
      await page.keyboard.up('Enter');
    },
  ],
] as const) {
  test(`SP-004/TC-8: ${how} on "Importar", with a slow answer, sends one request`, async ({ importing: page, save }) => {
    const slow = await slowImport(page);
    await read(page, save('extrato.csv', bankExport()));
    await expect(button(page, copy.submit)).toBeEnabled();
    await press(page);
    await expect(button(page, copy.submitting)).toBeVisible();
    slow.letGo();
    await expectResult(page, `${MOVEMENTS.length} movimentos importados.`);
    expect(slow.count()).toBe(1);
  });
}

for (const [where, name] of [
  ['the movements', messages.navigation.entries.transactions],
  ['the start', messages.product.name],
] as const) {
  test(`SP-004/TC-8: she leaves to ${where} during an import, and what is new appears there`, async ({
    importing: page,
    save,
  }) => {
    await read(page, save('primeiro.csv', bankExport(MOVEMENTS.slice(0, 1))));
    await button(page, copy.submit).click();
    await expectResult(page, '1 movimento importado.');
    await button(page, resultCopy.again).click();
    await read(page, save('segundo.csv', bankExport()));
    // Held before the program has it: the screen reads the old data first.
    let letGo!: () => void;
    const gate = new Promise<void>((resolve) => (letGo = resolve));
    await page.route('**/api/imports', async (route) => {
      await gate;
      await route.continue();
    });
    await button(page, copy.submit).click();
    await expect(button(page, copy.submitting)).toBeVisible();
    await page.getByRole('link', { name, exact: true }).click();
    await expect(page.getByText('1 movimento', { exact: true })).toBeVisible();
    letGo();
    await expect(page.getByText(`${MOVEMENTS.length} movimentos`, { exact: true })).toBeVisible();
    await expect(rowsOf(page, listCopy.heading)).toHaveCount(MOVEMENTS.length);
    await expect(heading(page, transactionsTitle)).toBeVisible();
  });
}
