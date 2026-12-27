// SP-006 on the real program: she corrects what arrived without a category
// and teaches a rule. Every request to another host fails the test (`test.ts`).
import type { Page } from '@playwright/test';
import { formatMoney } from '../src/format';
import { messages } from '../src/messages';
import { expectAccessible, inEveryLook } from './checks';
import { button, copy as columnsCopy, expectResult, read, resultCopy, step, test } from './importing';
import { bankExport, inMemory } from './statement.mjs';
import { expect } from './test';

const { summary: summaryCopy, list: listCopy } = messages.transactions;
const UNCATEGORIZED = 'Por categorizar';
const LEISURE = 'Lazer e cultura';
const FUEL = 'Transportes e combustível';

type Row = readonly [day: string, description: string, amount: string];
const MARCH: readonly Row[] = [
  ['30', 'COMPRA 4821 GINASIO FITUP PORTO', '-29.90'],
  ['29', 'COMPRA CONTINENTE MATOSINHOS', '-45.10'],
  ['20', 'COMPRA 0000 LOJA INVENTADA', '-59.90'],
  ['15', 'COMPRA 1234 GINASIO FITUP MAIA', '-31.00'],
  ['12', 'PAG 9876 QUIOSQUE DE LADO NENHUM', '-1.20'],
  ['02', 'COMPRA 5555 GINÁSIO FITUP PORTO', '-29.90'],
];

const rows = (page: Page) =>
  page.getByRole('table', { name: new RegExp(`^${listCopy.heading}`) }).locator('tbody').getByRole('row');
const categoryOf = (page: Page, description: string) =>
  page.getByRole('combobox', { name: `Categoria de ${description}`, exact: true });
const chosen = (page: Page, description: string) => categoryOf(page, description).locator('option:checked');
const count = (page: Page, text: string) => page.getByText(text, { exact: true });
const dialog = (page: Page) => page.getByRole('dialog', { name: 'Criar uma regra?' });
const ruleText = (page: Page) => dialog(page).getByRole('textbox');
const preview = (page: Page) => dialog(page).getByRole('status');
const notice = (page: Page) => page.locator('.notice');
const spendingOf = (page: Page, category: string) =>
  page
    .getByRole('table', { name: summaryCopy.spendingByCategory })
    .getByRole('row')
    .filter({ hasText: category })
    .getByRole('cell');

/** From wherever she is to the movements, with this file imported. */
async function importAndShow(page: Page, name: string, movements: readonly Row[]) {
  await page.getByRole('link', { name: messages.navigation.entries.import, exact: true }).click();
  await read(page, inMemory(name, bankExport(movements)));
  await button(page, columnsCopy.submit).click();
  await expectResult(page, movements.length === 1 ? '1 movimento importado.' : `${movements.length} movimentos importados.`);
  await page.getByRole('link', { name: resultCopy.transactions }).click();
  await expect(rows(page).first()).toBeVisible();
}
const wide = (page: Page) => page.setViewportSize({ width: 1280, height: 800 });

test('S-003/AC-1 to AC-6, SP-006/TC-1: from the summary to what is uncategorized, one rule, the next import @a11y', async ({
  importing: page,
}) => {
  test.setTimeout(90_000);
  const addresses: string[] = [];
  page.on('request', (request) => addresses.push(decodeURIComponent(request.url())));
  await importAndShow(page, 'marco.csv', MARCH);
  await expect(page.getByText('5 movimentos ainda não têm categoria.')).toBeVisible();
  // SP-006/TC-2
  expect(addresses.filter((address) => address.includes('/api/transactions'))).toHaveLength(1);

  await page.getByRole('link', { name: 'Categorizar estes movimentos' }).click();
  await expect(count(page, '5 movimentos')).toBeVisible();
  await expect(rows(page)).toHaveCount(5);
  await expect(step(page, listCopy.heading)).toBeFocused();
  await expect(step(page, listCopy.heading)).toBeInViewport();
  await expect(page.locator('.filter')).toContainText('Só a categoria «Por categorizar»');
  await inEveryLook(page, () => expect(rows(page)).toHaveCount(5));
  await wide(page);

  await categoryOf(page, 'COMPRA 4821 GINASIO FITUP PORTO').selectOption(LEISURE);
  await expect(ruleText(page)).toBeFocused();
  await expect(ruleText(page)).toHaveValue('GINASIO FITUP PORTO');
  await expect(dialog(page).getByRole('radio', { name: 'Saídas' })).toBeChecked();
  await expect(preview(page)).toContainText('Esta regra corresponde a 1 outro movimento existente.');
  // Already saved: the totals behind the dialog have it.
  await expect(page.locator('.totals--spending tr', { hasText: LEISURE }).locator('td')).toHaveText(formatMoney(2990));

  for (let letters = 0; letters < ' PORTO'.length; letters += 1) {
    await page.keyboard.press('Backspace');
  }
  await expect(preview(page)).toContainText('Esta regra corresponde a 2 outros movimentos existentes.');
  await expect(preview(page)).toContainText(`2 passam para a categoria «${LEISURE}».`);
  // Which ones, by their names; and the one she corrected.
  await expect(preview(page).getByRole('listitem')).toHaveText([
    'COMPRA 1234 GINASIO FITUP MAIA',
    'COMPRA 5555 GINÁSIO FITUP PORTO',
  ]);
  await expect(dialog(page).getByText('COMPRA 4821 GINASIO FITUP PORTO', { exact: true })).toBeVisible();
  await inEveryLook(page, () => expect(ruleText(page)).toHaveValue('GINASIO FITUP'));
  await wide(page);
  await page.keyboard.press('Enter');

  await expect(notice(page)).toContainText('Regra criada. 2 movimentos foram alterados.');
  await expect(notice(page).getByRole('paragraph')).toHaveCount(1);
  await expect(rows(page)).toHaveCount(2);
  await expect(count(page, '2 movimentos')).toBeVisible();
  await expect(page.getByText('2 movimentos ainda não têm categoria.')).toBeVisible();
  await expect(spendingOf(page, LEISURE)).toHaveText(formatMoney(9080));
  await expect(step(page, listCopy.heading)).toBeFocused();
  await inEveryLook(page, () => expect(notice(page)).toBeVisible());
  await wide(page);
  await notice(page).getByRole('button', { name: messages.message.close }).press('Enter');
  await expect(notice(page)).toHaveCount(0);

  await page.getByRole('link', { name: listCopy.showAll }).click();
  await expect(rows(page)).toHaveCount(MARCH.length);
  await expect(page.getByText('Definida manualmente')).toHaveCount(1);
  await expect(rows(page).first()).toContainText('Definida manualmente');

  // The next file arrives already with the category.
  await importAndShow(page, 'abril.csv', [['31', 'COMPRA 7777 GINASIO FITUP BRAGA', '-29.90']]);
  await expect(chosen(page, 'COMPRA 7777 GINASIO FITUP BRAGA')).toHaveText(LEISURE);

  // No text of a movement or of a rule was ever in an address.
  expect([...addresses, page.url()].filter((address) => /GIN[AÁ]SIO|FITUP|LOJA|QUIOSQUE/i.test(address))).toEqual([]);
});

test('S-003/AC-10, AC-11: an older rule keeps its movements, and she is told what to do @a11y', async ({
  importing: page,
}) => {
  await importAndShow(page, 'combustivel.csv', [
    ['30', 'COMPRA 1111 CONTINENTE COMBUSTIVEL MAIA', '-40.00'],
    ['20', 'COMPRA 2222 CONTINENTE COMBUSTIVEL MAIA', '-41.00'],
    ['10', 'COMPRA 3333 CONTINENTE COMBUSTIVEL MAIA', '-42.00'],
  ]);
  const corrected = 'COMPRA 1111 CONTINENTE COMBUSTIVEL MAIA';
  await expect(chosen(page, corrected)).toHaveText('Supermercado');
  await categoryOf(page, corrected).selectOption(FUEL);
  await expect(preview(page).getByRole('paragraph')).toHaveText([
    'Esta regra corresponde a 2 outros movimentos existentes.',
    `0 passam para a categoria «${FUEL}».`,
    '2 não mudam, porque uma regra mais antiga já os decide:',
    'Uma regra mais antiga tem sempre prioridade.',
  ]);
  await expect(preview(page).getByRole('listitem')).toHaveText(['«CONTINENTE» → Supermercado: 2 movimentos']);
  await inEveryLook(page, () => expect(preview(page)).toBeVisible());
  await wide(page);
  await button(page, 'Criar regra').click();
  await expect(notice(page).getByRole('paragraph')).toHaveText([
    'Regra guardada. Nenhum movimento mudou.',
    '2 movimentos que correspondem não foram alterados, porque a regra mais antiga «CONTINENTE» → Supermercado já os decide.',
    'Uma regra mais antiga tem sempre prioridade. Se quiser mudar esses movimentos, corrija-os um a um na lista.',
  ]);
  await expect(categoryOf(page, corrected)).toBeFocused();
  await expect(chosen(page, corrected)).toHaveText(FUEL);
  await expect(rows(page).first()).toContainText('Definida manualmente');
  await expect(chosen(page, 'COMPRA 2222 CONTINENTE COMBUSTIVEL MAIA')).toHaveText('Supermercado');
  await inEveryLook(page, () => expect(notice(page)).toBeVisible());
});

test('back to "Por categorizar": saved, no rule offered, and a later rule leaves it alone', async ({ importing: page }) => {
  await importAndShow(page, 'marco.csv', MARCH);
  const first = 'COMPRA 4821 GINASIO FITUP PORTO';
  await categoryOf(page, first).selectOption('Saúde');
  await expect(ruleText(page)).toBeFocused();
  await page.keyboard.press('Escape');
  await expect(dialog(page)).toHaveCount(0);
  await expect(page.getByText('4 movimentos ainda não têm categoria.')).toBeVisible();
  await categoryOf(page, first).selectOption(UNCATEGORIZED);
  await expect(page.getByText('5 movimentos ainda não têm categoria.')).toBeVisible();
  await expect(chosen(page, first)).toHaveText(UNCATEGORIZED);
  await expect(dialog(page)).toHaveCount(0);
  // Still her choice, so no rule changes it.
  await expect(page.getByText('Definida manualmente')).toHaveCount(1);

  await categoryOf(page, 'COMPRA 1234 GINASIO FITUP MAIA').selectOption(LEISURE);
  await ruleText(page).fill('GINASIO FITUP');
  await expect(preview(page)).toContainText('1 passa para a categoria');
  await page.keyboard.press('Enter');
  await expect(notice(page)).toContainText('Regra criada. 1 movimento foi alterado.');
  await expect(chosen(page, first)).toHaveText(UNCATEGORIZED);
});

test('two corrections waiting: the second offer counts what the first rule did', async ({ importing: page }) => {
  await importAndShow(page, 'marco.csv', MARCH);
  // The first answer waits until the second correction was sent too.
  let sent = 0;
  let letGo!: () => void;
  const both = new Promise<void>((resolve) => (letGo = resolve));
  await page.route('**/api/transactions/*/category', async (route) => {
    const response = await route.fetch();
    sent += 1;
    if (sent === 2) letGo();
    await both;
    await route.fulfill({ response });
  });
  await categoryOf(page, 'COMPRA 4821 GINASIO FITUP PORTO').selectOption(LEISURE);
  await categoryOf(page, 'COMPRA 1234 GINASIO FITUP MAIA').selectOption('Saúde');
  await expect(ruleText(page)).toBeFocused();
  await ruleText(page).fill('GINASIO FITUP');
  await expect(preview(page)).toContainText('1 passa para a categoria');
  await button(page, 'Criar regra').click();
  await expect(preview(page)).toBeVisible();
  await expect(preview(page)).not.toContainText(/[1-9] passa/);
  await ruleText(page).fill('GINASIO FITUP');
  await expect(preview(page)).toContainText('1 não muda, porque uma regra mais antiga já o decide:');
  await button(page, 'Não criar regra').click();
  await expect(dialog(page)).toHaveCount(0);
});

test('S-003/AC-5, AC-8, AC-9: declined, too short, and for money in @a11y', async ({ importing: page }) => {
  await importAndShow(page, 'curtos.csv', [
    ['30', 'TRF DE NOME INVENTADO', '15.00'],
    ['29', '12', '-31.00'],
    ['28', '12', '-2.00'],
    ['27', 'ZURZIR INVENTADO', '-2.00'],
  ]);
  await categoryOf(page, 'TRF DE NOME INVENTADO').selectOption('Reembolsos');
  await expect(dialog(page).getByRole('radio', { name: 'Entradas' })).toBeChecked();
  await page.keyboard.press('Escape');
  await expect(dialog(page)).toHaveCount(0);
  await expect(categoryOf(page, 'TRF DE NOME INVENTADO')).toBeFocused();
  await expect(notice(page)).toHaveCount(0);

  await categoryOf(page, '12').first().selectOption(LEISURE);
  await expect(ruleText(page)).toHaveValue('12');
  await page.keyboard.press('Enter');
  await expect(dialog(page).getByRole('alert')).toHaveText('O texto da regra tem de ter pelo menos 3 caracteres.');
  await expect(ruleText(page)).toBeFocused();
  await inEveryLook(page, () => expect(dialog(page).getByRole('alert')).toBeVisible());
  await button(page, 'Não criar regra').click();
  await expect(dialog(page)).toHaveCount(0);
  // Only the one she corrected has changed.
  await expect(page.getByText('Definida manualmente')).toHaveCount(2);
  await expect(categoryOf(page, '12').nth(1).locator('option:checked')).toHaveText(UNCATEGORIZED);
});

test('SP-006/TC-1: more than one page, down to an empty list @a11y', async ({ importing: page }) => {
  test.setTimeout(60_000);
  const kiosks = Array.from({ length: 50 }, (_, index): Row => {
    const day = String(28 - Math.floor(index / 2)).padStart(2, '0');
    return [day, `PAG ${1000 + index} QUIOSQUE DE LADO NENHUM`, '-1.20'];
  });
  await importAndShow(page, 'muitos.csv', [...kiosks, ['01', 'COMPRA 0000 LOJA INVENTADA', '-59.90']]);
  await page.getByRole('link', { name: 'Categorizar estes movimentos' }).click();
  await expect(page.getByText('Página 1 de 2')).toBeVisible();
  await button(page, messages.pages.next).click();
  await expect(rows(page)).toHaveCount(1);
  // The only one of the last page: the page before takes its place.
  await categoryOf(page, 'COMPRA 0000 LOJA INVENTADA').selectOption(LEISURE);
  await expect(ruleText(page)).toBeFocused();
  await page.keyboard.press('Escape');
  await expect(rows(page)).toHaveCount(50);
  await expect(count(page, '50 movimentos')).toBeVisible();

  await categoryOf(page, 'PAG 1007 QUIOSQUE DE LADO NENHUM').selectOption(LEISURE);
  await expect(preview(page)).toContainText('49 passam para a categoria');
  await page.keyboard.press('Enter');
  await expect(page.getByText('Todos os movimentos têm categoria.')).toBeVisible();
  await expect(page.getByText(/ainda não têm? categoria/)).toHaveCount(0);
  await expect(step(page, listCopy.heading)).toBeFocused();
  await inEveryLook(page, () => expect(notice(page)).toBeVisible());
  await page.getByRole('main').getByRole('link', { name: listCopy.showAll }).click();
  await expect(count(page, '51 movimentos')).toBeVisible();
});

test('the whole correction with the keyboard only, one movement after another @a11y', async ({ importing: page }) => {
  await importAndShow(page, 'marco.csv', MARCH);
  await page.getByRole('link', { name: 'Categorizar estes movimentos' }).press('Enter');
  await expect(rows(page)).toHaveCount(5);
  await expect(step(page, listCopy.heading)).toBeFocused();
  await page.keyboard.press('Tab');
  await expect(page.getByRole('link', { name: listCopy.showAll })).toBeFocused();

  // The first one: letters, Enter for the category, Enter for the rule.
  const first = 'COMPRA 4821 GINASIO FITUP PORTO';
  await page.keyboard.press('Tab');
  await expect(categoryOf(page, first)).toBeFocused();
  await page.keyboard.type('laz');
  await expect(chosen(page, first)).toHaveText(LEISURE);
  await expect(page.getByText('Prima Enter para guardar')).toBeVisible();
  await expect(dialog(page)).toHaveCount(0);
  await expectAccessible(page);
  await page.keyboard.press('Enter');
  await expect(ruleText(page)).toBeFocused();
  await page.keyboard.press('Enter');
  await expect(notice(page)).toBeVisible();
  await expect(rows(page)).toHaveCount(3);
  await expect(step(page, listCopy.heading)).toBeFocused();

  // One Tab goes on to the one that took its place.
  const second = 'COMPRA 0000 LOJA INVENTADA';
  await page.keyboard.press('Tab');
  await expect(categoryOf(page, second)).toBeFocused();
  // An arrow alone saves nothing, and Escape goes back.
  await page.keyboard.press('ArrowUp');
  await expect(chosen(page, second)).not.toHaveText(UNCATEGORIZED);
  await page.keyboard.press('Escape');
  await expect(chosen(page, second)).toHaveText(UNCATEGORIZED);
  await expect(dialog(page)).toHaveCount(0);
  await page.keyboard.type('laz');
  await page.keyboard.press('Enter');
  await expect(ruleText(page)).toBeFocused();
  await page.keyboard.press('Escape');
  await expect(rows(page)).toHaveCount(2);
  const third = 'COMPRA 1234 GINASIO FITUP MAIA';
  await page.keyboard.press('Tab');
  await expect(categoryOf(page, third)).toBeFocused();
  // With the list open, the choice is saved at once.
  await page.keyboard.press('Space');
  // As fast as a person: what follows a key at once is taken for a closed list.
  await page.keyboard.type('laz', { delay: 60 });
  await page.keyboard.press('Enter');
  await expect(ruleText(page)).toBeFocused();
  await page.keyboard.press('Escape');
  await expect(rows(page)).toHaveCount(1);
});

test('the place in the list is kept, one correction after another far down', async ({ importing: page }) => {
  const names = Array.from({ length: 45 }, (_, index) => String.fromCharCode(65 + (index % 26), 65 + (index % 7), 75 + (index % 5)));
  const many = names.map((name, index): Row => [
    String(30 - Math.floor(index / 2)).padStart(2, '0'),
    `COMPRA 0000 ${name} INVENTADA`,
    '-3.00',
  ]);
  await importAndShow(page, 'lojas.csv', many);
  await page.getByRole('link', { name: 'Categorizar estes movimentos' }).click();
  await expect(count(page, '45 movimentos')).toBeVisible();
  const order = await rows(page).getByRole('rowheader').allTextContents();
  const place = async (description: string) => (await categoryOf(page, description).boundingBox())!.y;
  await categoryOf(page, order[28]!).scrollIntoViewIfNeeded();
  for (let index = 28; index < 34; index += 1) {
    const before = await place(order[index]!);
    await categoryOf(page, order[index]!).selectOption(LEISURE);
    await expect(ruleText(page)).toBeFocused();
    // Half of them with a rule, whose message comes above the list.
    await page.keyboard.press(index % 2 === 0 ? 'Enter' : 'Escape');
    await expect(dialog(page)).toHaveCount(0);
    await expect(rows(page)).toHaveCount(45 - (index - 27));
    await expect(step(page, listCopy.heading)).toBeFocused();
    // The next one is where the corrected one was, and one Tab away.
    expect(Math.abs((await place(order[index + 1]!)) - before)).toBeLessThan(10);
    await page.keyboard.press('Tab');
    await expect(categoryOf(page, order[index + 1]!)).toBeFocused();
    await expect(categoryOf(page, order[index + 1]!)).toBeInViewport({ ratio: 1 });
  }
});

test('SP-006/TC-3: a correction that fails goes back; a rule that fails keeps what she typed @a11y', async ({
  importing: page,
}) => {
  await importAndShow(page, 'marco.csv', MARCH);
  const loja = 'COMPRA 0000 LOJA INVENTADA';
  const refused = {
    status: 500,
    contentType: 'application/problem+json',
    body: JSON.stringify({ type: 'about:blank', title: 'Error', status: 500, code: 'unexpected_error' }),
  };
  await page.route('**/api/transactions/*/category', (route) => route.fulfill(refused), { times: 1 });
  await categoryOf(page, loja).selectOption(LEISURE);
  await expect(notice(page).getByRole('alert')).toContainText('Não foi possível guardar a categoria. Tente de novo.');
  await expect(chosen(page, loja)).toHaveText(UNCATEGORIZED);
  await expect(dialog(page)).toHaveCount(0);
  await inEveryLook(page, () => expect(notice(page)).toBeVisible());
  await wide(page);

  await categoryOf(page, loja).selectOption(LEISURE);
  await expect(ruleText(page)).toBeFocused();
  await expect(notice(page)).toHaveCount(0);
  await page.route('**/api/rules', (route) => route.fulfill(refused), { times: 1 });
  await ruleText(page).fill('LOJA INV');
  await page.keyboard.press('Enter');
  await expect(dialog(page).getByRole('alert')).toContainText('Não foi possível criar a regra. Tente de novo.');
  await expect(ruleText(page)).toHaveValue('LOJA INV');
  await inEveryLook(page, () => expect(dialog(page).getByRole('alert')).toBeVisible());
  await button(page, 'Criar regra').click();
  await expect(notice(page)).toContainText('Regra guardada. Vai aplicar-se aos próximos movimentos que importar.');
});
