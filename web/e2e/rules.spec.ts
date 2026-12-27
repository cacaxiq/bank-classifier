// SP-010 on the real program: what she taught is seen, changed and undone.
// Every request to another host fails the test (`test.ts`).
import type { Page } from '@playwright/test';
import { messages } from '../src/messages';
import { expectAccessible, inEveryLook } from './checks';
import { button, step, tabTo, test } from './importing';
import {
  categoryOf,
  chosen,
  count,
  dialog,
  importAndShow,
  LEISURE,
  notice,
  preview,
  rows,
  ruleText,
  UNCATEGORIZED,
  wide,
  type Row,
} from './movements';
import { expect } from './test';
import { pressTab } from './keyboard';

const { rules: copy, transactions } = messages;
const HEALTH = 'Saúde';
const GYM: readonly Row[] = [
  ['30', 'COMPRA 4821 GINASIO FITUP PORTO', '-29.90'],
  ['20', 'COMPRA 0000 LOJA INVENTADA', '-59.90'],
  ['15', 'COMPRA 1234 GINASIO FITUP PORTO', '-31.00'],
  ['12', 'COMPRA 5555 GINASIO FITUP PORTO', '-31.00'],
];
const [PORTO, SHOP, SECOND, THIRD] = GYM.map(([, description]) => description) as [string, string, string, string];

const ruleRows = (page: Page) =>
  page.getByRole('table', { name: new RegExp(`^${copy.list.heading}`) }).locator('tbody').getByRole('row');
const ruleRow = (page: Page, text: string) =>
  ruleRows(page).filter({ has: page.getByRole('button', { name: `Alterar a regra «${text}»`, exact: true }) });
const goTo = async (page: Page, name: 'Regras' | 'Movimentos') => {
  await page.getByRole('navigation').getByRole('link', { name, exact: true }).click();
  await expect(page.getByRole('heading', { level: 1, name })).toBeVisible();
};
const openRules = async (page: Page) => {
  await goTo(page, 'Regras');
  await expect(ruleRows(page).first()).toBeVisible();
};
const decidedBy = (page: Page, text: string) => ruleRow(page, text).locator('.table__cell--end');
const form = (page: Page, title: 'Nova regra' | 'Alterar regra') => page.getByRole('dialog', { name: title });
const askRule = (page: Page, description: string) =>
  button(page, `Criar regra a partir de «${description}»`);
/** Collects every address asked for or shown. */
function addressesOf(page: Page) {
  const addresses: string[] = [];
  page.on('request', (request) => addresses.push(decodeURIComponent(request.url())));
  page.on('framenavigated', (frame) => addresses.push(decodeURIComponent(frame.url())));
  return addresses;
}
const uncategorizedList = async (page: Page) => {
  await page.getByRole('link', { name: /^Categorizar/ }).click();
  await expect(page.locator('.filter')).toBeVisible();
};

test('SP-010/TC-3: a wrong rule accepted with Enter, Enter is undone; the right one takes the next file @a11y', async ({
  importing: page,
}) => {
  test.setTimeout(90_000);
  await importAndShow(page, 'marco.csv', GYM);
  await categoryOf(page, PORTO).selectOption(HEALTH);
  await expect(ruleText(page)).toBeFocused();
  await page.keyboard.press('Enter');
  await expect(notice(page)).toContainText('criada. 2 movimentos foram alterados.');
  await expect(chosen(page, SECOND)).toHaveText(HEALTH);
  await inEveryLook(page, async () => {
    await button(page, copy.created.undo).scrollIntoViewIfNeeded();
    await expect(button(page, copy.created.undo)).toBeInViewport({ ratio: 1 });
  });
  await wide(page);

  // It fails once: the rule is there and the message says so.
  await page.route('**/api/rules/*', (route) => route.abort(), { times: 1 });
  await button(page, copy.created.undo).click();
  await expect(notice(page).getByRole('alert')).toHaveText('Não foi possível anular a regra. Tente de novo.');
  await expect(chosen(page, SECOND)).toHaveText(HEALTH);
  await expectAccessible(page);

  await button(page, copy.created.undo).press('Enter');
  await expect(notice(page).getByRole('paragraph')).toHaveText([
    `Regra «GINASIO FITUP PORTO» → ${HEALTH} anulada. 2 movimentos foram alterados.`,
    `O movimento que corrigiu, «${PORTO}», mantém a categoria que escolheu, «${HEALTH}». Se também estava errada, devolva-o a «Por categorizar».`,
  ]);
  await expect(notice(page).getByRole('status')).toBeVisible();
  await expect(step(page, transactions.list.heading)).toBeFocused();
  await expect(chosen(page, PORTO)).toHaveText(HEALTH);
  await expect(chosen(page, SECOND)).toHaveText(UNCATEGORIZED);
  await expect(chosen(page, THIRD)).toHaveText(UNCATEGORIZED);
  await expect(page.getByText('3 movimentos ainda não têm categoria.')).toBeVisible();
  await inEveryLook(page, () => expect(notice(page)).toBeVisible());
  await wide(page);

  // The movement she began with is still wrong: one press sends it back too.
  await button(page, 'Devolver o movimento').click();
  await expect(notice(page).getByRole('paragraph')).toHaveText([`O movimento «${PORTO}» voltou a «${UNCATEGORIZED}».`]);
  await expect(chosen(page, PORTO)).toHaveText(UNCATEGORIZED);
  await expect(page.getByText('4 movimentos ainda não têm categoria.')).toBeVisible();
  await expect(step(page, transactions.list.heading)).toBeFocused();
  await expectAccessible(page);

  // The right one, from the same movement.
  await categoryOf(page, PORTO).selectOption(LEISURE);
  await expect(ruleText(page)).toBeFocused();
  await page.keyboard.press('Enter');
  await expect(notice(page)).toContainText('criada. 2 movimentos foram alterados.');
  await importAndShow(page, 'abril.csv', [['31', 'COMPRA 7777 GINASIO FITUP PORTO', '-29.90']]);
  await expect(chosen(page, 'COMPRA 7777 GINASIO FITUP PORTO')).toHaveText(LEISURE);
  await openRules(page);
  await expect(ruleRows(page).filter({ hasText: copy.list.own })).toHaveCount(1);
  await expect(decidedBy(page, 'GINASIO FITUP PORTO')).toHaveText(/^3\b/);
});

test('S-004/AC-9: a wrong rule found later: the message leads to "Regras", where the older one is deleted @a11y', async ({
  importing: page,
}) => {
  test.setTimeout(90_000);
  await importAndShow(page, 'marco.csv', GYM);
  await categoryOf(page, PORTO).selectOption(HEALTH);
  await expect(ruleText(page)).toBeFocused();
  await page.keyboard.press('Enter');
  await expect(notice(page)).toBeVisible();

  await categoryOf(page, SECOND).selectOption(LEISURE);
  await expect(preview(page)).toContainText('1 não muda, porque uma regra mais antiga já o decide:');
  await page.keyboard.press('Enter');
  await expect(notice(page)).toContainText('guardada. Nenhum movimento mudou.');
  await expect(notice(page)).toContainText(
    'Uma regra mais antiga tem sempre prioridade. Se quiser mudar esse movimento, corrija-o na lista. Ou altere ou elimine a regra mais antiga na lista de regras.',
  );
  await expect(chosen(page, THIRD)).toHaveText(HEALTH);
  await notice(page).getByRole('link', { name: copy.created.olderLink }).click();
  await expect(page).toHaveURL(/\/regras$/);
  await expect(ruleRows(page).first()).toBeVisible();

  // Two rules with the same text: the older one first, and it decides.
  const both = ruleRow(page, 'GINASIO FITUP PORTO');
  await expect(both).toHaveCount(2);
  await expect(both.nth(0)).toContainText(HEALTH);
  await expect(both.nth(1)).toContainText(LEISURE);
  await expect(both.nth(1).locator('.table__cell--end')).toHaveText(/^0\b/);
  const total = await ruleRows(page).count();
  await both.nth(0).getByRole('button', { name: /^Eliminar/ }).click();
  const question = page.getByRole('alertdialog', { name: 'Eliminar a regra «GINASIO FITUP PORTO»?' });
  await expect(question).toContainText('Neste momento decide 1 movimento.');
  await expect(question.getByRole('button', { name: 'Cancelar' })).toBeFocused();
  await inEveryLook(page, () => expect(question).toBeVisible());
  await wide(page);
  await question.getByRole('button', { name: 'Cancelar' }).click();
  await expect(ruleRows(page)).toHaveCount(total);
  await both.nth(0).getByRole('button', { name: /^Eliminar/ }).click();
  await button(page, copy.deletion.submit).click();
  await expect(notice(page)).toContainText('eliminada. 1 movimento foi alterado.');
  await expect(step(page, copy.list.heading)).toBeFocused();
  await expect(ruleRows(page)).toHaveCount(total - 1);
  await expect(both).toHaveCount(1);
  await expect(both.locator('.table__cell--end')).toHaveText(/^1\b/);
  await inEveryLook(page, () => expect(notice(page)).toBeVisible());
  await wide(page);

  await goTo(page, 'Movimentos');
  // Set by hand, both stay; the other goes to the rule that was held back.
  await expect(chosen(page, PORTO)).toHaveText(HEALTH);
  await expect(chosen(page, SECOND)).toHaveText(LEISURE);
  await expect(chosen(page, THIRD)).toHaveText(LEISURE);
  await importAndShow(page, 'abril.csv', [['31', 'COMPRA 7777 GINASIO FITUP PORTO', '-29.90']]);
  await expect(chosen(page, 'COMPRA 7777 GINASIO FITUP PORTO')).toHaveText(LEISURE);
});

test('S-004/AC-7, AC-8, AC-10: "Regras": search, create, change, delete; no text in an address @a11y', async ({
  importing: page,
}) => {
  test.setTimeout(120_000);
  const addresses = addressesOf(page);
  await importAndShow(page, 'marco.csv', [
    ...GYM,
    ['10', 'COMPRA 1111 CONTINENTE COMBUSTIVEL MAIA', '-40.00'],
    ['09', 'COMPRA 2222 CONTINENTE MATOSINHOS', '-45.10'],
  ]);
  await openRules(page);
  await expect(page.getByText(copy.lede)).toBeVisible();
  await expect(page.getByText(copy.list.noneOwn)).toBeVisible();
  const total = await ruleRows(page).count();
  await expect(count(page, `${total} regras`)).toBeVisible();
  await expect(decidedBy(page, 'CONTINENTE')).toHaveText(/^2\b/);
  await inEveryLook(page, () => expect(ruleRows(page)).toHaveCount(total));
  await wide(page);
  const orderOf = (text: string) => ruleRow(page, text).getByRole('cell').first();
  const place = await orderOf('CONTINENTE').textContent();

  // Create: held back by the starting rule, and she is told before and after.
  await button(page, copy.create).click();
  const create = form(page, 'Nova regra');
  await expect(create.getByRole('textbox')).toBeFocused();
  await page.keyboard.type('CONTINENTE COMBUSTIVEL');
  await create.getByRole('combobox').selectOption('Transportes e combustível');
  await expect(create.getByRole('status')).toContainText('1 não muda, porque uma regra mais antiga já o decide:');
  await inEveryLook(page, () => expect(button(page, copy.form.submit)).toBeInViewport({ ratio: 1 }));
  await wide(page);
  await button(page, copy.form.submit).click();
  await expect(notice(page).getByRole('paragraph')).toHaveText([
    'Regra «CONTINENTE COMBUSTIVEL» → Transportes e combustível guardada. Nenhum movimento mudou.',
    '1 movimento que corresponde não foi alterado, porque a regra mais antiga «CONTINENTE» → Supermercado já o decide.',
    'Uma regra mais antiga tem sempre prioridade. Para que a nova regra se aplique a esse movimento, altere ou elimine a regra mais antiga.',
  ]);
  await expect(button(page, copy.create)).toBeFocused();
  await expect(ruleRows(page)).toHaveCount(total + 1);
  await expect(ruleRows(page).last()).toContainText('CONTINENTE COMBUSTIVEL');
  await expect(ruleRows(page).last()).toContainText(copy.list.own);
  await inEveryLook(page, () => expect(notice(page)).toBeVisible());
  await wide(page);

  // Change the older one: the story's example, and the rule keeps its place.
  await button(page, 'Alterar a regra «CONTINENTE»').click();
  const change = form(page, 'Alterar regra');
  await expect(change.getByRole('status')).toContainText('2 ficam na categoria «Supermercado».');
  await expect(change.getByRole('status')).toContainText(copy.preview.released);
  await page.keyboard.type(' MATOSINHOS');
  await expect(change.getByRole('status')).toContainText('1 fica na categoria «Supermercado».');
  await inEveryLook(page, () => expect(change).toBeVisible());
  await wide(page);
  await page.keyboard.press('Enter');
  await expect(notice(page)).toContainText('guardada. 1 movimento foi alterado.');
  await expect(button(page, 'Alterar a regra «CONTINENTE MATOSINHOS»')).toBeFocused();
  await expect(orderOf('CONTINENTE MATOSINHOS')).toHaveText(place!);
  await expect(decidedBy(page, 'CONTINENTE COMBUSTIVEL')).toHaveText(/^1\b/);

  // Search, by text and by category: the order and the position stay.
  await page.getByRole('searchbox').fill('continente');
  await expect(ruleRows(page)).toHaveCount(2);
  await expect(count(page, `2 de ${total + 1} regras`)).toBeVisible();
  await expect(ruleRows(page).getByRole('cell').first()).toHaveText(place!);
  await expect(ruleRows(page).nth(1).getByRole('cell').first()).toHaveText(String(total + 1));
  await inEveryLook(page, () => expect(ruleRows(page)).toHaveCount(2));
  await wide(page);
  await page.getByRole('searchbox').fill('zzz');
  await expect(page.getByText(copy.list.nothingFound)).toBeVisible();
  await expectAccessible(page);
  await button(page, copy.list.showAll).click();
  await page.getByRole('combobox', { name: copy.list.category }).selectOption('Transportes e combustível');
  await expect(ruleRows(page).last()).toContainText('CONTINENTE COMBUSTIVEL');

  await button(page, 'Eliminar a regra «CONTINENTE COMBUSTIVEL»').click();
  await button(page, copy.deletion.submit).click();
  await expect(notice(page)).toContainText('eliminada. 1 movimento foi alterado.');
  await goTo(page, 'Movimentos');
  await expect(chosen(page, 'COMPRA 1111 CONTINENTE COMBUSTIVEL MAIA')).toHaveText(UNCATEGORIZED);
  await expect(chosen(page, 'COMPRA 2222 CONTINENTE MATOSINHOS')).toHaveText('Supermercado');
  expect(addresses.filter((address) => /CONTINENTE|MATOSINHOS|COMBUSTIVEL|zzz/i.test(address))).toEqual([]);
});

test('the whole of "Regras" with the keyboard only @a11y', async ({ importing: page }) => {
  await importAndShow(page, 'marco.csv', GYM);
  await openRules(page);
  const total = await ruleRows(page).count();
  await expect(page.getByRole('main')).toBeFocused();
  await tabTo(page, button(page, copy.create));
  await page.keyboard.press('Enter');
  await page.keyboard.type('ginasio');
  await tabTo(page, form(page, 'Nova regra').getByRole('combobox'));
  await page.keyboard.type('laz');
  await tabTo(page, button(page, copy.form.submit));
  await page.keyboard.press('Enter');
  await expect(notice(page)).toContainText('guardada. 3 movimentos foram alterados.');
  await expect(button(page, copy.create)).toBeFocused();

  await tabTo(page, page.getByRole('searchbox'));
  await page.keyboard.type('ginasio');
  await expect(ruleRows(page)).toHaveCount(1);
  await tabTo(page, button(page, 'Alterar a regra «ginasio»'));
  await page.keyboard.press('Enter');
  await expect(form(page, 'Alterar regra').getByRole('textbox')).toBeFocused();
  await page.keyboard.press('Escape');
  await expect(button(page, 'Alterar a regra «ginasio»')).toBeFocused();
  await pressTab(page);
  await expect(button(page, 'Eliminar a regra «ginasio»')).toBeFocused();
  // Enter twice deletes nothing: the second one is "Cancelar".
  await page.keyboard.press('Enter');
  await expect(button(page, 'Cancelar')).toBeFocused();
  await page.keyboard.press('Enter');
  await expect(page.getByRole('alertdialog')).toHaveCount(0);
  await expect(ruleRows(page)).toHaveCount(1);
  await page.keyboard.press('Enter');
  await pressTab(page);
  await expect(button(page, copy.deletion.submit)).toBeFocused();
  // Until the number is there the button does nothing: she reads it first.
  await expect(page.getByRole('alertdialog').getByRole('status')).toHaveText('Neste momento decide 3 movimentos.');
  await page.keyboard.press('Enter');
  await expect(notice(page)).toContainText('eliminada. 3 movimentos foram alterados.');
  await expect(step(page, copy.list.heading)).toBeFocused();
  await expect(page.getByText(copy.list.nothingFound)).toBeVisible();
  await tabTo(page, button(page, copy.list.showAll));
  await page.keyboard.press('Enter');
  await expect(ruleRows(page)).toHaveCount(total);
});

test('SP-010/TC-4: a rule declined, or lost by a reload, is asked for again from its row @a11y', async ({
  importing: page,
}) => {
  await importAndShow(page, 'marco.csv', GYM);
  await expect(page.getByRole('button', { name: /^Criar regra/ })).toHaveCount(0);
  await categoryOf(page, PORTO).selectOption(LEISURE);
  await expect(ruleText(page)).toBeFocused();
  await page.reload();
  await expect(rows(page)).toHaveCount(GYM.length);
  await expect(dialog(page)).toHaveCount(0);
  await expect(chosen(page, PORTO)).toHaveText(LEISURE);
  await expect(page.getByRole('button', { name: /^Criar regra/ })).toHaveCount(1);
  await inEveryLook(page, () => expect(askRule(page, PORTO)).toBeVisible());
  await wide(page);

  await askRule(page, PORTO).click();
  await expect(ruleText(page)).toHaveValue('GINASIO FITUP PORTO');
  await expect(preview(page)).toContainText('2 passam para a categoria «Lazer e cultura».');
  await page.keyboard.press('Escape');
  await expect(categoryOf(page, PORTO)).toBeFocused();
  // One more by hand: the numbers are the ones of now.
  await categoryOf(page, SECOND).selectOption(HEALTH);
  await expect(ruleText(page)).toBeFocused();
  await page.keyboard.press('Escape');
  await expect(dialog(page)).toHaveCount(0);
  await askRule(page, PORTO).press('Enter');
  await expect(preview(page)).toContainText('1 passa para a categoria «Lazer e cultura».');
  await page.keyboard.press('Enter');
  await expect(notice(page)).toContainText('criada. 1 movimento foi alterado.');
  await expect(chosen(page, THIRD)).toHaveText(LEISURE);
});

test('SP-010/TC-5: what repeats most comes first, over more than one page; or the most recent @a11y', async ({
  importing: page,
}) => {
  // The rarest is the most recent, and the reference numbers all differ.
  const repeated = (place: string, times: number, from: number): Row[] =>
    Array.from({ length: times }, (_, index) => [
      String(from - Math.floor(index / 8)).padStart(2, '0'),
      `COMPRA ${1000 + index * 7} ${place}`,
      '-3.00',
    ]);
  await importAndShow(page, 'repetidos.csv', [
    ...repeated('SAPATARIA INVENTADA', 1, 30),
    ...repeated('QUIOSQUE INVENTADO', 3, 28),
    ...repeated('LAVANDARIA INVENTADA', 52, 20),
  ]);
  await uncategorizedList(page);
  const order = page.getByRole('combobox', { name: transactions.order.label });
  await expect(order).toHaveValue('most_repeated');
  await expect(rows(page).first()).toContainText('LAVANDARIA');
  await expect(rows(page).filter({ hasText: 'LAVANDARIA' })).toHaveCount(50);
  await inEveryLook(page, () => expect(order).toBeVisible());
  await wide(page);
  await button(page, messages.pages.next).click();
  await expect(rows(page)).toHaveCount(6);
  const places = async () =>
    (await rows(page).getByRole('rowheader').allTextContents()).map((text) => /[A-Z]{4,} INV/.exec(text.slice(7))![0]);
  expect(await places()).toEqual([
    ...Array.from({ length: 2 }, () => 'LAVANDARIA INV'),
    ...Array.from({ length: 3 }, () => 'QUIOSQUE INV'),
    'SAPATARIA INV',
  ]);

  await order.focus();
  await order.selectOption({ label: 'Mais recentes primeiro' });
  await expect(page.getByText('Página 1 de 2')).toBeVisible();
  await expect(rows(page).first()).toContainText('SAPATARIA');
  await expect(rows(page).nth(1)).toContainText('QUIOSQUE');
  await expect(order).toBeFocused();
  // Everything has no order to choose.
  await page.getByRole('link', { name: transactions.list.showAll }).click();
  await expect(order).toHaveCount(0);
});

test('thirty corrections by keyboard: the focus is on the next movement after each', async ({ importing: page }) => {
  test.setTimeout(120_000);
  const letter = (index: number) => String.fromCharCode(65 + index).repeat(3);
  const names = Array.from({ length: 32 }, (_, index) => `LOJA ${letter(index % 8)}${letter(8 + Math.floor(index / 8))}INVENTADA`);
  const many = names.map((name, index): Row => [
    String(28 - Math.floor(index / 2)).padStart(2, '0'),
    `COMPRA ${1000 + index} ${name}`,
    '-3.00',
  ]);
  await importAndShow(page, 'lojas.csv', many);
  await uncategorizedList(page);
  await expect(rows(page)).toHaveCount(32);
  const order = await rows(page).getByRole('rowheader').allTextContents();
  await categoryOf(page, order[0]!).focus();
  for (let index = 0; index < 30; index += 1) {
    await expect(categoryOf(page, order[index]!)).toBeFocused();
    await page.keyboard.type('laz');
    await page.keyboard.press('Enter');
    await expect(ruleText(page)).toBeFocused();
    await page.keyboard.press('Enter');
    await expect(rows(page)).toHaveCount(31 - index);
    await expect(step(page, transactions.list.heading)).toBeFocused();
    await pressTab(page);
    await expect(categoryOf(page, order[index + 1]!)).toBeInViewport({ ratio: 1 });
  }
  await openRules(page);
  await expect(page.getByRole('checkbox', { name: 'Só as que criei (30)' })).toBeVisible();
});

test('two tabs correcting the same place: nothing is lost, and each sees the other', async ({
  importing: page,
  context,
  application,
  startupAddress,
}) => {
  await importAndShow(page, 'marco.csv', GYM);
  const other = await context.newPage();
  await other.goto(startupAddress);
  await expect(rows(other)).toHaveCount(GYM.length);
  await categoryOf(page, PORTO).selectOption(LEISURE);
  await expect(ruleText(page)).toBeFocused();
  await page.keyboard.press('Enter');
  await expect(notice(page)).toContainText('criada. 2 movimentos foram alterados.');

  // The other tab still shows the old list: the rule of the first is older.
  await expect(chosen(other, SECOND)).toHaveText(UNCATEGORIZED);
  await categoryOf(other, SECOND).selectOption(HEALTH);
  await expect(preview(other)).toContainText('1 não muda, porque uma regra mais antiga já o decide:');
  await other.keyboard.press('Enter');
  await expect(notice(other)).toContainText('guardada. Nenhum movimento mudou.');
  await expect(chosen(other, PORTO)).toHaveText(LEISURE);
  await expect(chosen(other, THIRD)).toHaveText(LEISURE);
  await expect(chosen(other, SHOP)).toHaveText(UNCATEGORIZED);

  // A rule deleted in one is gone, and said to be, in the other.
  await openRules(other);
  await openRules(page);
  await page.getByRole('checkbox').check();
  await other.getByRole('checkbox').check();
  await ruleRows(other).first().getByRole('button', { name: /^Eliminar/ }).click();
  await button(other, copy.deletion.submit).click();
  await expect(notice(other)).toContainText('eliminada. 1 movimento foi alterado.');
  await ruleRows(page).first().getByRole('button', { name: /^Alterar/ }).click();
  await expect(notice(page)).toContainText('Esta regra já não existe.');
  await expect(ruleRows(page)).toHaveCount(1);
  expect(new URL(page.url()).origin).toBe(application.origin);
});

test('the message of a rule names it, and says so when another correction came after it', async ({ importing: page }) => {
  await importAndShow(page, 'marco.csv', GYM);
  await categoryOf(page, PORTO).selectOption(LEISURE);
  await expect(ruleText(page)).toBeFocused();
  await page.keyboard.press('Enter');
  await expect(notice(page)).toContainText(
    'Regra «GINASIO FITUP PORTO» → Lazer e cultura criada. 2 movimentos foram alterados.',
  );
  await categoryOf(page, SHOP).selectOption(HEALTH);
  await expect(ruleText(page)).toBeFocused();
  await page.keyboard.press('Escape');
  await expect(notice(page).getByRole('paragraph')).toHaveText([
    'Regra criada antes: «GINASIO FITUP PORTO» → Lazer e cultura.',
  ]);
  await button(page, copy.created.undo).click();
  // That rule, and nothing of the correction that came after it.
  await expect(notice(page)).toContainText('Regra «GINASIO FITUP PORTO» → Lazer e cultura anulada.');
  await expect(chosen(page, SECOND)).toHaveText(UNCATEGORIZED);
  await expect(chosen(page, SHOP)).toHaveText(HEALTH);
});

for (const order of ['most_repeated', 'newest'] as const) {
  test(`SP-018/TC-1, TC-4: five pages, ${order}, a correction on each: always forward, and every movement is met`, async ({
    importing: page,
  }) => {
    test.setTimeout(90_000);
    const sizes = { 'ALFAIATE INVENTADO': 90, 'BARBEARIA INVENTADA': 55, 'CORDOARIA INVENTADA': 45, 'DROGARIA INVENTADA': 40 };
    const all = Object.entries(sizes).flatMap(([place, size], at) =>
      Array.from({ length: size }, (_, index): Row => [
        String(28 - ((index + at * 5) % 27)).padStart(2, '0'),
        `COMPRA ${1000 + index} ${place}`,
        '-3.00',
      ]),
    );
    await importAndShow(page, 'lugares.csv', all);
    await uncategorizedList(page);
    await expect(page.getByText('Página 1 de 5')).toBeVisible();
    const next = button(page, messages.pages.next);
    const shown = () => rows(page).getByRole('rowheader').allTextContents();
    const settled = () => expect(page.getByRole('table', { name: /^Movimentos/ })).not.toHaveAttribute('aria-busy');
    if (order === 'newest') {
      // Its first reading fails: "Seguinte" is then the first page of that order, not the second.
      await page.route('**/api/transactions?*order=newest*', (route) => route.abort(), { times: 1 });
      await page.getByRole('combobox', { name: transactions.order.label }).selectOption(order);
      await expect(page.getByRole('alert')).toBeVisible();
      await next.click();
      await expect(rows(page).first().getByRole('cell').first()).toHaveText('28/03/2026');
      await expect(page.getByText('Página 1 de 5')).toBeVisible();
    }
    const corrected: string[] = [];
    const met = new Set<string>();
    for (let turns = 0; ; turns += 1) {
      const [first, second] = await shown();
      (await shown()).forEach((row) => met.add(row));
      await categoryOf(page, first!).selectOption(LEISURE);
      await expect(ruleText(page)).toBeFocused();
      await page.keyboard.press('Escape');
      await expect(categoryOf(page, first!)).toHaveCount(0);
      corrected.push(first!);
      await expect(count(page, `${all.length - corrected.length} movimentos`)).toBeVisible();
      await settled();
      // The others stay in their places.
      expect((await shown())[0]).toBe(second);
      (await shown()).forEach((row) => met.add(row));
      if (all.every(([, description]) => met.has(description))) {
        expect(turns).toBeLessThanOrEqual(5);
        expect(turns).toBeGreaterThanOrEqual(4);
        break;
      }
      await next.click();
      await expect(rows(page).getByRole('rowheader').first()).not.toHaveText(second!);
      await settled();
      await expect(notice(page)).toHaveCount(0);
      await expect(step(page, transactions.list.heading)).toBeFocused();
      expect((await shown()).some((row) => !met.has(row))).toBe(true);
    }
  });
}

test('SP-018: a double click on what destroys sends one request: a rule undone, a rule and an import deleted', async ({
  importing: page,
}) => {
  const sent: string[] = [];
  page.on('request', (request) => {
    if (request.method() === 'DELETE') sent.push(new URL(request.url()).pathname.replace(/[^/]+$/, ''));
  });
  await importAndShow(page, 'marco.csv', GYM);
  await categoryOf(page, PORTO).selectOption(LEISURE);
  await button(page, copy.proposal.submit).click();
  await button(page, copy.created.undo).dblclick();
  await expect(notice(page)).toContainText('anulada. 2 movimentos foram alterados.');
  await openRules(page);
  await button(page, 'Eliminar a regra «CONTINENTE»').click();
  await button(page, copy.deletion.submit).dblclick();
  await expect(notice(page)).toContainText('Regra «CONTINENTE» → Supermercado eliminada.');
  await page.getByRole('link', { name: messages.navigation.entries.history, exact: true }).click();
  await page.getByRole('button', { name: /^Eliminar a importação/ }).click();
  await button(page, messages.history.deletion.submit).dblclick();
  await expect(notice(page)).toContainText('4 movimentos removidos.');
  await expect(page.getByText(messages.history.empty)).toBeVisible();
  expect(sent).toEqual(['/api/rules/', '/api/rules/', '/api/imports/']);
});

test('SP-018: the second click of a double click never reaches what is under a question that is gone', async ({
  importing: page,
}) => {
  await importAndShow(page, 'marco.csv', GYM);
  await page.getByRole('link', { name: messages.navigation.entries.history, exact: true }).click();
  await page.getByRole('button', { name: /^Eliminar a importação/ }).click();
  const box = (await button(page, messages.history.deletion.submit).boundingBox())!;
  const [x, y] = [box.x + box.width / 2, box.y + box.height / 2];
  await page.mouse.move(x, y);
  await page.mouse.down();
  await page.mouse.up();
  // The program can answer before the finger is down again.
  await expect(notice(page)).toContainText('4 movimentos removidos.');
  // Under the finger now is the link to import.
  expect(
    await page.evaluate(([left, top]) => document.elementFromPoint(left!, top!)?.closest('a')?.getAttribute('href'), [x, y]),
  ).toBe('/importar');
  await page.mouse.down({ clickCount: 2 });
  await page.mouse.up({ clickCount: 2 });
  await expect(page.getByRole('heading', { level: 1, name: messages.history.title })).toBeVisible();
  await expect(notice(page)).toContainText('4 movimentos removidos.');
});
