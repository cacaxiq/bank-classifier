// T-072: the first month with the card, from an empty folder, on the real
// program. After each step the totals are those of the files, added up here.
import type { Page } from '@playwright/test';
import { formatMoney } from '../src/format';
import { messages } from '../src/messages';
import { expectAccessible } from './checks';
import { button, copy as columnsCopy, expect, expectResult, read, resultCopy, select, step, tabTo, test } from './importing';
import { count, notice, rows } from './movements';
import { bankExport, cardExport, inMemory } from './statement.mjs';
import { pressTab } from './keyboard';

const { accounts, transactions, history, import: importCopy } = messages;
const CHECKING = 'Conta à ordem CGD';
const CARD = 'Cartão CGD';
type Row = readonly [day: string, description: string, amount: string];
const BILL = 'VIS PAGAMENTO CARTAO DE CREDITO';
const SETTLED = 'PAGAMENTO CARTAO DE CREDITO';

/** Two exports of the checking account that overlap, newest first. */
const NEW_ROWS: readonly Row[] = [
  ['31', 'TRF ORDENADO EMPRESA X', '1500.00'],
  ['30', BILL, '-300.00'],
  ['27', 'COMPRA CONTINENTE MATOSINHOS', '-45.10'],
];
const OLD_ROWS: readonly Row[] = [
  ['15', 'LOJA INVENTADA', '-20.00'],
  ['15', 'LOJA INVENTADA', '-20.00'],
  ['10', 'RENDA DE CASA INVENTADA', '-634.90'],
];
/** Two of the card: purchases positive, the bill settled negative and 13 days before it leaves the account. */
const CARD_NEW: readonly Row[] = [
  ['29', 'CINEMA INVENTADO', '14.30'],
  ['24', 'COMPRA CONTINENTE MAIA', '77.25'],
];
const CARD_OLD: readonly Row[] = [
  ['17', SETTLED, '-300.00'],
  ['12', 'RESTAURANTE DE LADO NENHUM', '142.10'],
  ['11', 'CAFE CENTRAL', '1.20'],
  ['09', 'FARMACIA INVENTADA', '8.80'],
  ['08', 'POSTO DE COMBUSTIVEL INVENTADO', '147.90'],
];

type Entry = { account: string; description: string; cents: number };
const entries = (account: string, list: readonly Row[], sign: 1 | -1): Entry[] =>
  list.map(([, description, amount]) => ({ account, description, cents: sign * Math.round(Number(amount) * 100) }));
const checkingOf = (list: readonly Row[]) => entries(CHECKING, list, 1);
const cardOf = (list: readonly Row[]) => entries(CARD, list, -1);
const isApart = ({ description }: Entry) => description === BILL || description === SETTLED;
const sum = (list: readonly Entry[]) => list.reduce((total, { cents }) => total + cents, 0);

const goTo = async (page: Page, name: string, title = name) => {
  await page.getByRole('navigation').getByRole('link', { name, exact: true }).click();
  await expect(page.getByRole('heading', { level: 1, name: title, exact: true })).toBeVisible();
};
const figure = (page: Page, label: string) =>
  page.locator('dt', { hasText: label }).locator('xpath=..').getByRole('definition').first();

/** What the screen says is what the files say: every movement once, and the bill on no side. */
async function expectTotals(page: Page, there: readonly Entry[]) {
  const counted = there.filter((one) => !isApart(one));
  const apart = there.filter(isApart);
  const income = sum(counted.filter(({ cents }) => cents > 0));
  const spending = -sum(counted.filter(({ cents }) => cents < 0));
  const { summary } = transactions;
  await expect(count(page, `${there.length} movimentos`)).toBeVisible();
  await expect(figure(page, summary.income)).toHaveText(formatMoney(income));
  await expect(figure(page, summary.spending)).toHaveText(formatMoney(spending));
  await expect(figure(page, summary.balance)).toHaveText(formatMoney(income - spending));
  await expect(page.getByRole('region', { name: summary.internalTransfers.heading }).getByRole('definition')).toHaveText([
    String(apart.length),
    formatMoney(sum(apart.filter(({ cents }) => cents > 0))),
    formatMoney(-sum(apart.filter(({ cents }) => cents < 0))),
  ]);
  await expect(page.getByText(transactions.list.notCounted, { exact: true })).toHaveCount(apart.length);
  const shown = await rows(page).evaluateAll((all) =>
    all.map((row) => [row.querySelector('th')!.textContent, row.querySelector('.movements__account')!.textContent].join(' | ')),
  );
  expect(shown.sort()).toEqual(there.map(({ account, description }) => `${description} | ${account}`).sort());
}

test('the first month with the card: two accounts, four files, the bill counted once, one import deleted and brought back @a11y', async ({
  page,
  startupAddress,
}) => {
  test.setTimeout(90_000);
  const importFile = async (name: string, content: Uint8Array, account: string | undefined, asked: 'columns' | 'nothing') => {
    await goTo(page, importCopy.title);
    if (account) await select(page, importCopy.file.account).selectOption(account);
    await read(page, inMemory(name, content));
    await expect(step(page, asked === 'columns' ? columnsCopy.heading : importCopy.remembered.heading)).toBeFocused();
    await expectAccessible(page);
    await expect(page.getByRole('checkbox', { name: messages.import.moneyIn.confirm })).toHaveCount(0);
  };
  const submit = async (text: string) => {
    await button(page, columnsCopy.submit).click();
    await expectResult(page, text);
    await page.getByRole('link', { name: resultCopy.transactions }).click();
  };

  await page.goto(startupAddress);
  await page.getByRole('textbox', { name: accounts.form.name }).fill(CHECKING);
  await button(page, accounts.form.submit).click();
  await expect(page.getByRole('heading', { level: 1, name: accounts.title })).toBeVisible();

  // The checking account: the second file overlaps the first, and asks for nothing.
  await importFile('ordem-1.csv', bankExport(OLD_ROWS), undefined, 'columns');
  await submit('3 movimentos importados.');
  await importFile('ordem-2.csv', bankExport([...NEW_ROWS, ...OLD_ROWS]), undefined, 'nothing');
  await submit('3 movimentos importados.');
  const checking = checkingOf([...NEW_ROWS, ...OLD_ROWS]);
  await expectTotals(page, checking);
  const { cardMissing, cardThere } = transactions.summary.internalTransfers;
  await expect(page.getByText(cardMissing)).toBeVisible();

  // The card, made in "Contas" with the keyboard.
  await goTo(page, accounts.title);
  await tabTo(page, button(page, accounts.create));
  await page.keyboard.press('Enter');
  await page.keyboard.type(CARD);
  await pressTab(page);
  await page.keyboard.press('ArrowRight');
  await expectAccessible(page);
  await page.keyboard.press('Enter');
  await expect(page.getByRole('rowheader', { name: CARD })).toBeVisible();
  await expectAccessible(page);

  await importFile('cartao-1.csv', cardExport(CARD_OLD), CARD, 'columns');
  await expect(page.getByRole('checkbox', { name: columnsCopy.sign.label })).toBeChecked();
  await expect(page.getByText('Nestas linhas: 4 saídas e 1 entrada.')).toBeVisible();
  await submit('5 movimentos importados.');
  await expectTotals(page, [...checking, ...cardOf(CARD_OLD)]);
  await expect(page.getByText(cardThere)).toBeVisible();

  await importFile('cartao-2.csv', cardExport([...CARD_NEW, ...CARD_OLD]), CARD, 'nothing');
  await expect(page.getByText(importCopy.remembered.positive)).toBeVisible();
  await submit('2 movimentos importados.');
  const card = cardOf([...CARD_NEW, ...CARD_OLD]);
  await expectTotals(page, [...checking, ...card]);
  await expectAccessible(page);

  // One account at a time, with the keyboard: a letter chooses in the closed list.
  await tabTo(page, select(page, transactions.account.label));
  await page.keyboard.type('Car');
  await expectTotals(page, card);
  await expect(select(page, transactions.account.label)).toBeFocused();
  await select(page, transactions.account.label).selectOption(CHECKING);
  await expectTotals(page, checking);

  // An import of the card deleted, and the same file again: nothing asked, everything back.
  await goTo(page, messages.navigation.entries.history, history.title);
  await page.getByRole('button', { name: /^Eliminar a importação do ficheiro «cartao-1\.csv»/ }).click();
  await button(page, history.deletion.submit).click();
  await expect(notice(page)).toContainText('5 movimentos removidos.');
  await goTo(page, transactions.title);
  await expectTotals(page, [...checking, ...cardOf(CARD_NEW)]);
  // The card begins on the 24th now, and the bill is of the 30th: none is older.
  await expect(page.getByText('ainda não foram importadas')).toHaveCount(0);
  await importFile('cartao-1.csv', cardExport(CARD_OLD), CARD, 'nothing');
  await submit('5 movimentos importados.');
  await expectTotals(page, [...checking, ...card]);
});
