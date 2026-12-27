// SP-020 on the real program: the statement of the card stops before that of
// the checking account. The months it leaves without purchases do not pass for
// cheaper ones, and the way to complete them is one button.
import type { Locator, Page } from '@playwright/test';
import { messages } from '../src/messages';
import { inEveryLook } from './checks';
import {
  button,
  copy as columnsCopy,
  expect,
  expectResult,
  fileCopy,
  read,
  resultCopy,
  select,
  step,
  tabTo,
  test,
} from './importing';
import { bankExport, cardExport, inMemory } from './statement.mjs';

const { report, evolution, transactions, navigation, import: importCopy } = messages;
const CHECKING = 'Conta à ordem CGD';
const CARD = 'Cartão CGD';
type Row = readonly [date: string, description: string, amount: string];

const day = (month: number, date: string) => `${date}-${String(month).padStart(2, '0')}-2025`;
const months = (from: number, to: number) => Array.from({ length: to - from + 1 }, (_, index) => from + index);
/** From 1 January to 31 August; the bill of the card is paid every month from April on. */
const ORDER: readonly Row[] = [
  [day(8, '31'), 'COMISSAO INVENTADA', '-1.00'],
  ...months(1, 8).flatMap((month): Row[] => [
    [day(month, '10'), 'COMPRA CONTINENTE MAIA', '-40.00'],
    ...(month >= 4 ? [[day(month, '05'), 'VIS PAGAMENTO CARTAO DE CREDITO', `-${100 + month}.00`] as const] : []),
    [day(month, '01'), 'TRF ORDENADO EMPRESA X', '1500.00'],
  ]),
];
const settled = (month: number): Row => [day(month, '03'), 'PAGAMENTO CARTAO DE CREDITO', `-${100 + month}.00`];
const bought = (month: number, date: string): Row => [day(month, date), `LOJA INVENTADA ${month}${date}`, '30.00'];
/** From 20 March to 30 May. */
const PURCHASES: readonly Row[] = [
  bought(5, '30'),
  bought(5, '12'),
  bought(5, '09'),
  settled(5),
  bought(4, '18'),
  bought(4, '07'),
  settled(4),
  bought(3, '25'),
  bought(3, '20'),
];
/** The statement she forgot: from there to 31 August. */
const FORGOTTEN: readonly Row[] = [
  bought(8, '31'),
  bought(8, '15'),
  settled(8),
  bought(7, '15'),
  bought(7, '07'),
  settled(7),
  bought(6, '15'),
  bought(6, '07'),
  settled(6),
];

const main = (page: Page) => page.getByRole('main');
const goTo = async (page: Page, name: string) => {
  await page.getByRole('navigation').getByRole('link', { name, exact: true }).click();
  await expect(page.getByRole('heading', { level: 1, name, exact: true })).toBeVisible();
};
/** The file is chosen, read and imported, in the account that is already chosen. */
async function importHere(page: Page, name: string, content: Uint8Array, count: number) {
  await read(page, inMemory(name, content));
  await button(page, columnsCopy.submit).click();
  await expectResult(page, `${count} movimentos importados.`);
  await expect(page.getByRole('link', { name: resultCopy.transactions })).toBeVisible();
}
async function importInto(page: Page, account: string, name: string, content: Uint8Array, count: number) {
  await goTo(page, navigation.entries.import);
  await select(page, fileCopy.account).selectOption(account);
  await importHere(page, name, content, count);
}
const table = (page: Page) => page.getByRole('table', { name: evolution.months, exact: true });
/** The month of each row, with what is said beside it, the newest first. */
const names = (of: Locator) => of.getByRole('rowheader').allTextContents();
/** Which months have their spending drawn as incomplete, the oldest first. */
const incomplete = (page: Page) =>
  main(page)
    .locator('.months__drawing .months__mark--out')
    .evaluateAll((marks) => marks.map((mark) => mark.classList.contains('months__mark--partial')));
/** The last bill of the statement she forgot proves that it is missing (SP-021). */
const LAST_BILL = '05/08/2025';
const inEvolution = 'O cartão «Cartão CGD» só tem movimentos até 30/05/2025: podem faltar as compras daí em diante.';
const inReport = 'O cartão «Cartão CGD» só tem movimentos até 30/05/2025: podem faltar compras deste mês.';
const importCard = (page: Page) => page.getByRole('link', { name: `Importar ficheiro para «${CARD}»`, exact: true });

test('SP-020/TC-1, TC-5, TC-6, TC-7: a card that stopped is told in both screens, and its import completes the months @a11y', async ({
  importing: page,
  createAccount,
}) => {
  test.setTimeout(120_000);
  await createAccount({ name: CARD, type: 'credit_card' });
  await page.reload();
  await importInto(page, CHECKING, 'ordem.csv', bankExport(ORDER), ORDER.length);
  await importInto(page, CARD, 'cartao.csv', cardExport(PURCHASES), PURCHASES.length);

  // TC-1.
  await goTo(page, evolution.title);
  await expect(table(page).locator('tbody tr')).toHaveCount(8);
  expect(await names(table(page))).toEqual([
    'agosto de 2025 sem compras do cartão',
    'julho de 2025 sem compras do cartão',
    'junho de 2025 sem compras do cartão',
    'maio de 2025',
    'abril de 2025',
    'março de 2025 cartão desde 20/03',
    'fevereiro de 2025 sem compras do cartão',
    'janeiro de 2025 sem compras do cartão',
  ]);
  expect(await incomplete(page)).toEqual([true, true, true, false, false, true, true, true]);
  await expect(main(page).getByText(evolution.partial.mark)).toBeVisible();
  await expect(main(page).getByText(inEvolution)).toHaveCount(1);

  // What if nothing is missing: one press away, by keyboard too.
  const question = main(page).getByText(evolution.behind.nothingMissing.question);
  const answer = main(page).getByText(evolution.behind.nothingMissing.proven.replace('{date}', LAST_BILL));
  await expect(answer).toBeHidden();
  await select(page, evolution.category).focus();
  await tabTo(page, importCard(page));
  await tabTo(page, question);
  await page.keyboard.press('Enter');
  await expect(answer).toBeVisible();
  await inEveryLook(page, () => expect(main(page).getByText(inEvolution)).toBeVisible());

  // A category followed, at 320 px: the sentence is in its panel only.
  await select(page, evolution.category).selectOption({ label: 'Supermercado' });
  await expect(page.getByRole('region', { name: 'Supermercado' }).getByText(inEvolution)).toBeVisible();
  await expect(main(page).getByText(inEvolution)).toHaveCount(1);
  await inEveryLook(page, () => expect(main(page).getByText(inEvolution)).toBeVisible());
  await page.setViewportSize({ width: 1280, height: 800 });
  // What came in is whole without the card.
  await select(page, evolution.category).selectOption({ label: 'Salário' });
  const salary = page.getByRole('table', { name: 'Salário por mês' });
  await expect(salary).toBeVisible();
  expect((await names(salary))[0]).toBe('agosto de 2025');
  await expect(main(page).getByText(inEvolution)).toHaveCount(0);
  await select(page, evolution.category).selectOption({ label: evolution.noCategory });
  await expect(main(page).getByText(inEvolution)).toBeVisible();

  // TC-7: before the card begins, also when the range ends before it does.
  await select(page, evolution.to).selectOption({ label: 'fevereiro de 2025' });
  await expect(table(page).locator('tbody tr')).toHaveCount(2);
  expect(await names(table(page))).toEqual([
    'fevereiro de 2025 sem compras do cartão',
    'janeiro de 2025 sem compras do cartão',
  ]);
  expect(await incomplete(page)).toEqual([true, true]);
  // Nothing in these months is of a card that stopped later.
  await expect(main(page).getByText(inEvolution)).toHaveCount(0);

  // TC-5: one account has only its own ends.
  await select(page, transactions.account.label).selectOption(CARD);
  await expect(table(page).locator('tbody tr')).toHaveCount(3);
  await expect(main(page).getByText(/só tem movimentos até/)).toHaveCount(0);
  await goTo(page, report.title);
  for (const [name, told] of [['julho de 2025', 1], ['abril de 2025', 0], ['junho de 2025', 1]] as const) {
    await select(page, report.month).selectOption({ label: name });
    await expect(main(page).getByRole('status').filter({ hasText: `Relatório de ${name}` })).toBeAttached();
    await expect(main(page).getByText(inReport)).toHaveCount(told);
  }
  await inEveryLook(page, () => expect(main(page).getByText(inReport)).toBeVisible());
  await page.setViewportSize({ width: 1280, height: 800 });
  await select(page, transactions.account.label).selectOption(CHECKING);
  await expect(main(page).getByRole('status').filter({ hasText: CHECKING })).toBeAttached();
  await expect(main(page).getByText(inReport)).toHaveCount(0);

  // TC-6: from the sentence to the import, with the card already chosen.
  await goTo(page, evolution.title);
  await importCard(page).click();
  await expect(select(page, fileCopy.account).locator('option:checked')).toHaveText(CARD);
  await importHere(page, 'cartao-verao.csv', cardExport(FORGOTTEN), FORGOTTEN.length);
  await goTo(page, evolution.title);
  await expect(table(page).locator('tbody tr')).toHaveCount(8);
  expect((await names(table(page))).slice(0, 5)).toEqual([
    'agosto de 2025',
    'julho de 2025',
    'junho de 2025',
    'maio de 2025',
    'abril de 2025',
  ]);
  expect((await incomplete(page)).slice(3)).toEqual([false, false, false, false, false]);
  await expect(main(page).getByText(/só tem movimentos até/)).toHaveCount(0);
});

test('SP-020/TC-8: one movement of 1990 and four recent months: "De" and "Até" are the ends of the table', async ({
  importing: page,
}) => {
  const recent = months(5, 8).map((month): Row => [day(month, '10'), 'COMPRA CONTINENTE MAIA', '-40.00']);
  await importInto(page, CHECKING, 'ordem.csv', bankExport([...recent, ['15-01-1990', 'COMPRA ANTIGA', '-5.00']]), 5);
  await goTo(page, evolution.title);
  await expect(table(page).locator('tbody tr')).toHaveCount(12);
  const all = await names(table(page));
  await expect(select(page, evolution.from).locator('option:checked')).toHaveText('setembro de 2024');
  await expect(select(page, evolution.to).locator('option:checked')).toHaveText('agosto de 2025');
  expect([all.at(-1), all[0]]).toEqual(['setembro de 2024', 'agosto de 2025 até 10/08']);
});

test('SP-020/TC-9: rows that are in another account are chance only when they are one or two', async ({
  importing: page,
  createAccount,
}) => {
  await createAccount({ name: 'Outra conta', type: 'checking' });
  await page.reload();
  const file = Array.from({ length: 28 }, (_, index): Row => [
    day(3, String(28 - index).padStart(2, '0')),
    `COMPRA INVENTADA ${String.fromCharCode(65 + index)}`,
    `-${10 + index}.00`,
  ]);
  const { chance } = importCopy.otherAccount.few;
  const send = async (account: string, name: string, some: readonly Row[]) => {
    await goTo(page, navigation.entries.import);
    await select(page, fileCopy.account).selectOption(account);
    await read(page, inMemory(name, bankExport(some)));
    await expect(step(page, columnsCopy.heading)).toBeFocused();
  };
  // Two of three: as many of twenty-eight are not told at all (SP-019, Behavior 1).
  await importInto(page, 'Outra conta', 'duas.csv', bankExport(file.slice(0, 2)), 2);
  await send(CHECKING, 'tres.csv', file.slice(0, 3));
  await expect(page.getByText('2 das 3 linhas entraram com o ficheiro «duas.csv»')).toBeVisible();
  await expect(page.getByText(chance)).toBeVisible();

  await importInto(page, 'Outra conta', 'metade.csv', bankExport(file.slice(0, 14)), 12);
  await send(CHECKING, 'tudo.csv', file);
  await expect(page.getByText(/^14 linhas deste ficheiro já estão na conta «Outra conta»/)).toBeVisible();
  await expect(page.getByText(chance)).toHaveCount(0);
  await expect(button(page, columnsCopy.submit)).toBeEnabled();
});

test('QA 3: a card replaced by another marks nothing before the new one begins', async ({
  importing: page,
  createAccount,
}) => {
  const [OLD, NEW] = ['Cartão antigo', 'Cartão novo'];
  await createAccount({ name: OLD, type: 'credit_card' });
  await createAccount({ name: NEW, type: 'credit_card' });
  await page.reload();
  const from = (first: number, last: number) =>
    months(first, last)
      .reverse()
      .flatMap((month) => [bought(month, '25'), bought(month, '12'), bought(month, '07'), ...(month >= 4 ? [settled(month)] : [])]);
  await importInto(page, OLD, 'antigo.csv', cardExport(from(1, 3)), from(1, 3).length);
  await importInto(page, NEW, 'novo.csv', cardExport(from(4, 8)), from(4, 8).length);
  await importInto(page, CHECKING, 'ordem.csv', bankExport(ORDER), ORDER.length);
  await goTo(page, evolution.title);
  await expect(table(page).locator('tbody tr')).toHaveCount(8);
  // One card took the place of the other, and every bill has its other side.
  expect(await names(table(page))).toEqual(
    ['agosto', 'julho', 'junho', 'maio', 'abril', 'março', 'fevereiro', 'janeiro'].map((name) => `${name} de 2025`),
  );
  expect(await incomplete(page)).toEqual(Array.from({ length: 8 }, () => false));
  await expect(main(page).getByText(/só tem movimentos até/)).toHaveCount(0);
  await expect(main(page).getByText(/^(Cartão desde|Início de cada cartão)/)).toHaveCount(0);
});

test('SP-021/TC-1, TC-3: a card file that is old, imported on the same day: a bill that nothing answers tells it, and only the right file ends it @a11y', async ({
  importing: page,
  createAccount,
}) => {
  test.setTimeout(120_000);
  await createAccount({ name: CARD, type: 'credit_card' });
  await page.reload();
  const until27 = [
    bought(7, '27'),
    ...[7, 6, 5, 4].flatMap((month) => [
      ...['20', '15', '12', '07'].map((date) => bought(month, date)),
      settled(month),
    ]),
  ];
  const august = [bought(8, '31'), bought(8, '15'), settled(8)];
  await importInto(page, CARD, 'cartao.csv', cardExport(until27), until27.length);
  await importInto(page, CHECKING, 'ordem.csv', bankExport(ORDER), ORDER.length);
  const { nothingMissing, unmatchedPayment } = evolution.behind;
  const filled = (text: string) => text.replace('{date}', LAST_BILL);
  const upTo = 'O cartão «Cartão CGD» só tem movimentos até 27/07/2025: ';
  const said = `${upTo}podem faltar as compras daí em diante. ${filled(unmatchedPayment)}`;
  const expectTold = async () => {
    await goTo(page, evolution.title);
    await expect(main(page).getByText(said, { exact: true })).toBeVisible();
    expect((await names(table(page)))[0]).toBe('agosto de 2025 sem compras do cartão');
    expect((await incomplete(page)).at(-1)).toBe(true);
  };
  await expectTold();
  await main(page).getByText(nothingMissing.question).click();
  await expect(main(page).getByText(filled(nothingMissing.proven), { exact: true })).toBeVisible();
  // No advice that does not work.
  await expect(main(page).getByText(/Importe outra vez/)).toHaveCount(0);
  await inEveryLook(page, () => expect(main(page).getByText(filled(nothingMissing.proven))).toBeVisible());
  await page.setViewportSize({ width: 1280, height: 800 });

  await goTo(page, report.title);
  const inMonth = `${upTo}podem faltar compras deste mês. ${filled(unmatchedPayment)}`;
  for (const [name, told] of [['julho de 2025', 0], ['agosto de 2025', 1]] as const) {
    await select(page, report.month).selectOption({ label: name });
    await expect(main(page).getByRole('status').filter({ hasText: `Relatório de ${name}` })).toBeAttached();
    await expect(main(page).getByText(inMonth, { exact: true })).toHaveCount(told);
  }
  await inEveryLook(page, () => expect(main(page).getByText(inMonth, { exact: true })).toBeVisible());
  await page.setViewportSize({ width: 1280, height: 800 });

  // TC-3: the same file again changes nothing; the right one ends it.
  await goTo(page, evolution.title);
  await importCard(page).click();
  await read(page, inMemory('cartao.csv', cardExport(until27)));
  await button(page, columnsCopy.submit).click();
  await expectResult(page, resultCopy.nothingNew);
  await expectTold();
  await importCard(page).click();
  await importHere(page, 'cartao-agosto.csv', cardExport(august), august.length);
  await goTo(page, evolution.title);
  await expect(table(page).locator('tbody tr')).toHaveCount(8);
  expect((await names(table(page)))[0]).toBe('agosto de 2025');
  await expect(main(page).getByText(/só tem movimentos até/)).toHaveCount(0);
});

test('SP-021/TC-5: a month of the checking account forgotten in the middle is drawn as incomplete, without a sentence @a11y', async ({
  importing: page,
  createAccount,
}) => {
  test.setTimeout(120_000);
  await createAccount({ name: CARD, type: 'credit_card' });
  await page.reload();
  const five = (month: number) => ['27', '20', '13', '06', '01'].map((date): Row => [day(month, date), `COMPRA INVENTADA ${date}`, '-12.00']);
  const checking = [...five(6), ...five(4)];
  const card = [6, 5, 4].flatMap((month) => [bought(month, '28'), bought(month, '15'), bought(month, '02')]);
  await importInto(page, CHECKING, 'ordem.csv', bankExport(checking), checking.length);
  await importInto(page, CARD, 'cartao.csv', cardExport(card), card.length);
  await goTo(page, evolution.title);
  await expect(table(page).locator('tbody tr')).toHaveCount(3);
  expect((await names(table(page)))[1]).toBe('maio de 2025 sem movimentos da conta à ordem');
  expect((await incomplete(page))[1]).toBe(true);
  await expect(main(page).getByText(evolution.partial.mark)).toBeVisible();
  await expect(main(page).getByText(/só tem movimentos até/)).toHaveCount(0);
  await inEveryLook(page, () => expect(main(page).getByText(evolution.partial.withoutAnyChecking).last()).toBeVisible());
});
