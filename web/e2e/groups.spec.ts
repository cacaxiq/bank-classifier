// SP-009 on the real program: how much goes to each place, what is behind it,
// and one category for the whole of it. The sums are added up here, from the
// rows of the files.
import type { Page } from '@playwright/test';
import { formatMoney } from '../src/format';
import { messages } from '../src/messages';
import { inEveryLook } from './checks';
import { readToken } from './harness.mjs';
import { button, copy as columnsCopy, expect, expectResult, fileCopy, read, select, step, tabTo, test } from './importing';
import { categoryOf, dialog, LEISURE, notice, preview, ruleText, wide } from './movements';
import { bankExport, cardExport, inMemory } from './statement.mjs';

const { groups: copy, navigation, transactions, rules, pages } = messages;
const CHECKING = 'Conta à ordem CGD';
const CARD = 'Cartão CGD';
const PLACE = 'COMPRA GINASIO FITUP PORTO';
const SHOP = 'COMPRA CONTINENTE MATOSINHOS';

type Row = readonly [date: string, description: string, amount: string];
const ORDER: readonly Row[] = [
  ['30-03-2026', 'COMPRA 4821 GINASIO FITUP PORTO', '-29.90'],
  ['28-03-2026', 'TRF ORDENADO EMPRESA X', '1500.00'],
  ['25-03-2026', 'VIS PAGAMENTO CARTAO DE CREDITO', '-300.00'],
  ['20-03-2026', 'COMPRA 0000 QUIOSQUE DE LADO NENHUM', '-1.20'],
  ['12-03-2026', 'COMPRA 5555 GINÁSIO   Fitup Porto', '-31.05'],
  ['28-02-2026', 'COMPRA 1234 GINASIO FITUP PORTO', '-29.90'],
  ['01-02-2026', 'TRF ORDENADO EMPRESA X', '1500.00'],
];
const PURCHASES: readonly Row[] = [
  ['21-03-2026', 'COMPRA 9911 CONTINENTE MATOSINHOS', '45.10'],
  ['14-03-2026', 'COMPRA 8822 CONTINENTE MATOSINHOS', '15.25'],
  ['10-03-2026', 'RESTAURANTE DE LADO NENHUM', '34.80'],
  ['05-03-2026', 'PAGAMENTO CARTAO DE CREDITO', '-300.00'],
  ['03-03-2026', 'CAFE CENTRAL', '1.20'],
];

const table = (page: Page, direction: 'out' | 'in' = 'out') =>
  page.getByRole('table', { name: copy.list.heading[direction], exact: true });
/** Each row as it is read: name, number, total and average; what is in the select is not text of the row. */
const lines = (page: Page, direction?: 'in') =>
  table(page, direction)
    .locator('tbody tr')
    .evaluateAll((all) => all.map((row) => [...row.children].slice(0, 4).map((cell) => (cell as HTMLElement).innerText.trim())));
const listed = (page: Page, direction?: 'in') => expect.poll(() => lines(page, direction));
const choice = (page: Page, name: string) =>
  page.getByRole('combobox', { name: `Escolher categoria para ${name}`, exact: true });
const option = (page: Page, name: string) => page.getByRole('main').getByRole('radio', { name, exact: true });
/** The dot is small, and its box is what is pressed. */
const press = (page: Page, name: string) => page.getByRole('main').locator('label', { hasText: new RegExp(`^${name}$`) }).click();
const group = (page: Page, name: string) => page.getByRole('link', { name, exact: true });
const title = (page: Page, name: string) => page.getByRole('heading', { level: 1, name, exact: true });
const rowOf = (page: Page, name: string) => table(page).getByRole('row').filter({ has: group(page, name) });

const toGroups = async (page: Page) => {
  await page.getByRole('navigation').getByRole('link', { name: navigation.entries.groups, exact: true }).click();
  await expect(title(page, copy.title)).toBeVisible();
};
async function importInto(page: Page, account: string, name: string, content: Uint8Array, count: number) {
  await page.getByRole('navigation').getByRole('link', { name: navigation.entries.import, exact: true }).click();
  await select(page, fileCopy.account).selectOption(account);
  await read(page, inMemory(name, content));
  await button(page, columnsCopy.submit).click();
  await expectResult(page, `${count} movimentos importados.`);
}
/** Every address the page asked for or was at. */
function addressesOf(page: Page): string[] {
  const all: string[] = [];
  page.on('request', (request) => all.push(decodeURIComponent(request.url())));
  page.on('framenavigated', (frame) => all.push(decodeURIComponent(frame.url())));
  return all;
}

test('S-006/AC-1 to AC-7, SP-009/TC-1: the places, their period and account, one opened, and its category for the whole of it @a11y', async ({
  importing: page,
  createAccount,
}) => {
  test.setTimeout(240_000);
  const addresses = addressesOf(page);
  await createAccount({ name: CARD, type: 'credit_card' });
  await page.reload();
  await importInto(page, CHECKING, 'ordem.csv', bankExport(ORDER), ORDER.length);
  await importInto(page, CARD, 'cartao.csv', cardExport(PURCHASES), PURCHASES.length);
  await toGroups(page);

  // AC-1, AC-2, AC-5, AC-6: neither the numbers nor the letters make two places; the bill of the card is in none.
  await listed(page).toEqual([
    [PLACE, '3', formatMoney(9085), formatMoney(3028)],
    [SHOP, '2', formatMoney(6035), formatMoney(3018)],
    ['RESTAURANTE DE LADO NENHUM', '1', formatMoney(3480), formatMoney(3480)],
    // The same total: by name.
    ['CAFE CENTRAL', '1', formatMoney(120), formatMoney(120)],
    ['COMPRA QUIOSQUE DE LADO NENHUM', '1', formatMoney(120), formatMoney(120)],
  ]);
  await expect(page.getByText('5 grupos', { exact: true })).toBeVisible();
  await expect(rowOf(page, SHOP).getByRole('cell').last()).toHaveText('Supermercado');
  await inEveryLook(page, () => expect(choice(page, PLACE)).toBeVisible());
  await wide(page);

  // AC-3.
  await press(page, copy.filter.periods.month);
  await listed(page).toContainEqual([PLACE, '2', formatMoney(6095), formatMoney(3048)]);
  await expect(page).toHaveURL(/\/grupos\?from=2026-03&to=2026-03$/);
  await inEveryLook(page, () => expect(select(page, copy.filter.month)).toBeVisible());
  await wide(page);
  await press(page, copy.filter.periods.range);
  await select(page, copy.filter.from).selectOption({ label: 'fevereiro de 2026' });
  await listed(page).toContainEqual([PLACE, '3', formatMoney(9085), formatMoney(3028)]);
  await inEveryLook(page, () => expect(select(page, copy.filter.to)).toBeVisible());
  await wide(page);
  await select(page, transactions.account.label).selectOption(CARD);
  await expect(page.getByText('3 grupos', { exact: true })).toBeVisible();
  await press(page, copy.filter.directions.in);
  await expect(page.getByText(copy.list.empty, { exact: true })).toBeVisible();
  await select(page, transactions.account.label).selectOption({ label: transactions.account.all });
  await listed(page, 'in').toEqual([['TRF ORDENADO EMPRESA X', '2', formatMoney(300_000), formatMoney(150_000)]]);
  await press(page, copy.filter.periods.all);
  await press(page, copy.filter.directions.out);
  await expect(page).toHaveURL(/\/grupos$/);

  // AC-4: the whole description of each movement.
  await group(page, PLACE).click();
  await expect(title(page, PLACE)).toBeVisible();
  await expect(page.getByRole('main')).toBeFocused();
  // The browser keeps the titles of what was visited.
  await expect(page).toHaveTitle('Grupo · Classificador Bancário');
  await expect(page.getByRole('table', { name: copy.detail.heading }).locator('tbody tr')).toHaveText([
    new RegExp(`30/03/2026.*COMPRA 4821 GINASIO FITUP PORTO.*-29,90.*${CHECKING}`),
    new RegExp(`12/03/2026.*COMPRA 5555 GINÁSIO +Fitup Porto.*-31,05.*${CHECKING}`),
    new RegExp(`28/02/2026.*COMPRA 1234 GINASIO FITUP PORTO.*-29,90.*${CHECKING}`),
  ]);
  await inEveryLook(page, () => expect(choice(page, PLACE)).toBeVisible());
  await wide(page);
  await page.getByRole('link', { name: copy.detail.back, exact: true }).click();
  await expect(group(page, PLACE)).toBeFocused();

  // AC-7: nothing changes before she says so.
  await choice(page, PLACE).selectOption(LEISURE);
  await expect(ruleText(page)).toBeFocused();
  await expect(ruleText(page)).toHaveValue('GINASIO FITUP PORTO');
  await expect(dialog(page).getByRole('radio', { name: rules.direction.out, exact: true })).toBeChecked();
  await expect(preview(page)).toContainText(`3 passam para a categoria «${LEISURE}».`);
  await inEveryLook(page, () => expect(preview(page)).toBeVisible());
  await wide(page);
  await button(page, rules.proposal.decline).click();
  await expect(choice(page, PLACE)).toBeFocused();
  await expect(choice(page, PLACE)).toHaveValue('');
  await choice(page, PLACE).selectOption(LEISURE);
  await expect(preview(page)).toContainText(`3 passam para a categoria «${LEISURE}».`);
  await ruleText(page).press('Enter');
  await expect(notice(page)).toContainText('criada. 3 movimentos foram alterados.');
  await expect(rowOf(page, PLACE).getByRole('cell').last()).toHaveText(LEISURE);
  await expect(group(page, PLACE)).toBeFocused();
  await inEveryLook(page, () => expect(notice(page)).toBeVisible());
  await wide(page);
  await button(page, rules.created.undo).click();
  await expect(notice(page)).toContainText('anulada. 3 movimentos foram alterados.');
  await expect(notice(page)).not.toContainText('que corrigiu');
  await expect(choice(page, PLACE)).toBeVisible();
  await expect(step(page, copy.list.heading.out)).toBeFocused();

  // TC-1.
  expect([...addresses, page.url()].filter((address) => /GIN[AÁ]SIO|FITUP|CONTINENTE|CAFE|QUIOSQUE/i.test(address))).toEqual([]);
});

test('S-006/AC-7 by keyboard, from the group itself; then one movement corrected apart, and the way back @a11y', async ({
  importing: page,
}) => {
  await read(page, inMemory('ordem.csv', bankExport(ORDER)));
  await button(page, columnsCopy.submit).click();
  await expectResult(page, `${ORDER.length} movimentos importados.`);
  await toGroups(page);
  // The filters, then the table, in the order they are seen.
  await expect(group(page, PLACE)).toBeVisible();
  await page.getByRole('main').focus();
  for (const stop of [
    option(page, copy.filter.periods.all),
    select(page, transactions.account.label),
    option(page, copy.filter.directions.out),
    group(page, PLACE),
    choice(page, PLACE),
  ]) {
    await tabTo(page, stop);
  }
  await group(page, PLACE).press('Enter');
  await expect(title(page, PLACE)).toBeVisible();
  await page.getByRole('main').focus();
  await tabTo(page, choice(page, PLACE));
  await choice(page, PLACE).selectOption(LEISURE);
  await expect(preview(page)).toContainText(`3 passam para a categoria «${LEISURE}».`);
  await page.keyboard.press('Enter');
  await expect(notice(page)).toContainText('criada. 3 movimentos foram alterados.');
  await expect(title(page, PLACE)).toBeFocused();
  await expect(page.getByText(`Todos estes movimentos estão em «${LEISURE}».`)).toBeVisible();

  await page.getByRole('link', { name: copy.detail.correct, exact: true }).click();
  const one = 'COMPRA 1234 GINASIO FITUP PORTO';
  await categoryOf(page, one).selectOption('Saúde');
  await button(page, rules.proposal.decline).click();
  await expect(categoryOf(page, one)).toBeFocused();
  await page.getByRole('link', { name: copy.toGroup, exact: true }).click();
  await expect(page.getByText(copy.detail.mixed)).toBeVisible();
  await inEveryLook(page, () => expect(page.getByRole('main').getByText('Saúde', { exact: true })).toBeVisible());
  await wide(page);
  await page.getByRole('link', { name: copy.detail.back, exact: true }).click();
  await expect(rowOf(page, PLACE).getByRole('cell').last()).toHaveText(copy.list.mixed);
});

test('a group whose movements were deleted in another window; and the list without them @a11y', async ({
  importing: page,
  application,
}) => {
  await read(page, inMemory('ordem.csv', bankExport(ORDER)));
  await button(page, columnsCopy.submit).click();
  await expectResult(page, `${ORDER.length} movimentos importados.`);
  await toGroups(page);
  await group(page, PLACE).click();
  await expect(title(page, PLACE)).toBeVisible();
  const headers = { Authorization: `Bearer ${readToken(application.folder)}`, Origin: application.origin };
  const { items } = (await (await page.request.get(`${application.origin}/api/imports`, { headers })).json()) as { items: { id: string }[] };
  expect((await page.request.delete(`${application.origin}/api/imports/${items[0]!.id}`, { headers })).ok()).toBe(true);
  await page.reload();
  await expect(page.getByText(transactions.list.groupGone)).toBeVisible();
  await inEveryLook(page, () => expect(page.getByText(transactions.list.groupGone)).toBeVisible());
  await page.getByRole('link', { name: copy.detail.back, exact: true }).click();
  await expect(page.getByText(transactions.empty)).toBeVisible();
});

test('hundreds of groups: every one is in one page, in order, and the page is kept in the address', async ({ importing: page }) => {
  const letters = (index: number) => String.fromCharCode(65 + Math.floor(index / 26), 65 + (index % 26));
  const file = Array.from({ length: 120 }, (_, index): Row => ['05-03-2026', `LOJA INVENTADA ${letters(index)}`, `-${(200 - index).toFixed(2)}`]);
  await read(page, inMemory('muitos.csv', bankExport(file)));
  await button(page, columnsCopy.submit).click();
  await expectResult(page, '120 movimentos importados.');
  await toGroups(page);
  const names = async () => (await lines(page)).map(([name]) => name);
  const seen: string[] = [];
  for (const [number, count] of [[1, 50], [2, 50], [3, 20]] as const) {
    await expect(page.getByText(`Página ${number} de 3`)).toBeVisible();
    await expect(table(page).locator('tbody tr')).toHaveCount(count);
    seen.push(...((await names()) as string[]));
    if (number < 3) {
      await button(page, pages.next).click();
      await expect(step(page, copy.list.heading.out)).toBeFocused();
    }
  }
  expect(seen).toEqual(file.map(([, description]) => description));
  await expect(page).toHaveURL(/\/grupos\?page=3$/);
  await page.reload();
  await expect(page.getByText('Página 3 de 3')).toBeVisible();
  await group(page, `LOJA INVENTADA ${letters(119)}`).click();
  await page.goBack();
  await expect(page.getByText('Página 3 de 3')).toBeVisible();
  await expect(choice(page, `LOJA INVENTADA ${letters(119)}`)).toBeVisible();
});

test('QA 1, QA 2: a rule that takes part of a group and one of another says so before and after, and the rest can still be given a category @a11y', async ({
  importing: page,
}) => {
  const file: readonly Row[] = [
    ['30-03-2026', 'COMPRA LOJA AZUL', '-40.00'],
    ['20-03-2026', 'COMPRA LOJA AZUL DA PRAIA', '-5.00'],
    ['12-03-2026', 'COMPRA 9876 LOJA AZUL', '-30.00'],
    ['28-02-2026', 'COMPRA 5521 LOJA AZUL', '-20.00'],
    ['10-02-2026', 'COMPRA 1234 LOJA AZUL', '-10.00'],
  ];
  const place = 'COMPRA LOJA AZUL';
  await read(page, inMemory('ordem.csv', bankExport(file)));
  await button(page, columnsCopy.submit).click();
  await expectResult(page, '5 movimentos importados.');
  await toGroups(page);
  await choice(page, place).selectOption(LEISURE);
  // The whole description: only the newest has it, and another place.
  await ruleText(page).fill(place);
  await expect(preview(page)).toContainText(`2 passam para a categoria «${LEISURE}».`);
  await expect(preview(page)).toContainText('3 dos 4 movimentos deste grupo ficam de fora e não mudam.');
  await expect(preview(page)).toContainText('1 dos que mudam não é deste grupo.');
  await inEveryLook(page, () => expect(preview(page)).toBeVisible());
  await wide(page);
  await ruleText(page).press('Enter');
  await expect(notice(page)).toContainText('3 movimentos deste grupo ficaram de fora e não mudaram.');
  await expect(rowOf(page, place).getByRole('cell').last()).toHaveText(copy.list.mixed);
  await inEveryLook(page, () => expect(notice(page)).toBeVisible());
  await wide(page);
  await notice(page).getByRole('link', { name: copy.rule.seeGroup }).click();
  await expect(title(page, place)).toBeVisible();
  await expect(page.getByText(/^3 ainda não têm nenhuma\./)).toBeVisible();
  await inEveryLook(page, () => expect(choice(page, place)).toBeVisible());
  await wide(page);
  await choice(page, place).selectOption(LEISURE);
  await ruleText(page).fill('LOJA AZUL');
  await expect(preview(page)).toContainText(`3 passam para a categoria «${LEISURE}».`);
  await expect(preview(page)).toContainText('fica de fora e não muda. 1 movimento deste grupo já está nesta categoria.');
  await ruleText(page).press('Enter');
  await expect(notice(page)).toContainText('criada. 3 movimentos foram alterados.');
  // The one that was already there is not something to correct.
  await expect(notice(page)).not.toContainText('de fora');
  await expect(page.getByText(`Todos estes movimentos estão em «${LEISURE}».`)).toBeVisible();
});
