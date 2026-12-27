// SP-016 on the real program: what was imported is seen, and an import is
// undone without losing the rules or the other files.
import type { Page } from '@playwright/test';
import { messages } from '../src/messages';
import { expectAccessible, inEveryLook } from './checks';
import { button, copy as columnsCopy, expectResult, read, step, tabTo, test } from './importing';
import {
  categoryOf,
  chosen,
  count,
  importAndShow,
  LEISURE,
  notice,
  rows,
  ruleText,
  UNCATEGORIZED,
  wide,
  type Row,
} from './movements';
import { bankExport, inMemory } from './statement.mjs';
import { expect } from './test';
import { pressTab } from './keyboard';

const { history: copy, transactions } = messages;
const ACCOUNT = 'Conta à ordem CGD';
const FIRST: readonly Row[] = [
  ['16', 'COMPRA 4821 GINASIO FITUP PORTO', '-29.90'],
  ['12', 'COMPRA CONTINENTE MATOSINHOS', '-45.10'],
  ['02', 'COMPRA 0000 LOJA INVENTADA', '-59.90'],
];
/** Has the first two of the other file, one of them twice. */
const SECOND: readonly Row[] = [
  ['28', 'COMPRA 9999 GINASIO FITUP PORTO', '-29.90'],
  ['16', 'COMPRA 4821 GINASIO FITUP PORTO', '-29.90'],
  ['12', 'COMPRA CONTINENTE MATOSINHOS', '-45.10'],
  ['12', 'COMPRA CONTINENTE MATOSINHOS', '-45.10'],
];

const importRows = (page: Page) =>
  page.getByRole('table', { name: new RegExp(`^${copy.heading}`) }).locator('tbody').getByRole('row');
const openHistory = async (page: Page) => {
  await page.getByRole('navigation').getByRole('link', { name: 'Histórico', exact: true }).click();
  await expect(page.getByRole('heading', { level: 1, name: copy.title })).toBeVisible();
};
const deletionOf = (page: Page, file: string) =>
  importRows(page).filter({ hasText: file }).getByRole('button', { name: /^Eliminar/ });
const question = (page: Page, file: string) =>
  page.getByRole('alertdialog', { name: `Eliminar a importação do ficheiro «${file}» na conta «${ACCOUNT}»?` });
/** The moment of an import is kept to the second: the next one is a later one. */
const another = () => new Promise((resolve) => setTimeout(resolve, 1000 - (Date.now() % 1000)));
const importFile = async (page: Page, name: string, movements: readonly Row[], result: string) => {
  await page.getByRole('navigation').getByRole('link', { name: 'Importar', exact: true }).click();
  await read(page, inMemory(name, bankExport(movements)));
  await button(page, columnsCopy.submit).click();
  await expectResult(page, result);
};

test('S-002/AC-10, S-008/AC-1 to AC-3, SP-016/TC-3: two files that overlap, a rule taught, the first one deleted and the second imported again @a11y', async ({
  importing: page,
}) => {
  test.setTimeout(120_000);
  await openHistory(page);
  await expect(page.getByText(copy.empty)).toBeVisible();
  await inEveryLook(page, () => expect(page.getByText(copy.empty)).toBeVisible());
  await wide(page);

  await importAndShow(page, 'primeira-quinzena.csv', FIRST);
  await categoryOf(page, 'COMPRA 4821 GINASIO FITUP PORTO').selectOption(LEISURE);
  await expect(ruleText(page)).toBeFocused();
  await page.keyboard.press('Enter');
  await expect(notice(page)).toBeVisible();
  // One set by hand and no rule: what deleting loses.
  await categoryOf(page, 'COMPRA 0000 LOJA INVENTADA').selectOption('Saúde');
  await expect(ruleText(page)).toBeFocused();
  await page.keyboard.press('Escape');
  await another();
  await importFile(page, 'março.csv', SECOND, '2 movimentos importados.');

  await openHistory(page);
  const cells = (index: number) => importRows(page).nth(index).locator('th, td');
  await expect(importRows(page)).toHaveCount(2);
  await expect(cells(0)).toHaveText([/^\d{2}\/\d{2}\/\d{4}\s\d{2}:\d{2}$/, 'março.csv', ACCOUNT, '2', '2', '0', 'Eliminar']);
  await expect(cells(1)).toHaveText([/^\d{2}\/\d{2}\/\d{4}/, 'primeira-quinzena.csv', ACCOUNT, '3', '0', '0', 'Eliminar']);
  // The time is the one of the clock beside her, to the minute or so.
  const written = await cells(0).first().textContent();
  const [day, month, year, hour, minute] = written!.match(/\d+/g)!.map(Number) as [number, number, number, number, number];
  const now = await page.evaluate(
    ([y, m, d, h, min]) => Math.abs(Date.now() - new Date(y!, m! - 1, d, h, min).getTime()),
    [year, month, day, hour, minute],
  );
  expect(now).toBeLessThan(5 * 60_000);
  await inEveryLook(page, () => expect(importRows(page)).toHaveCount(2));
  await wide(page);

  // What will happen, and cancelling changes nothing.
  const requests: string[] = [];
  page.on('request', (request) => requests.push(request.method()));
  await deletionOf(page, 'primeira-quinzena.csv').click();
  await expect(question(page, 'primeira-quinzena.csv').getByRole('paragraph')).toHaveText([
    'Serão removidos 3 movimentos.',
    copy.deletion.keeps,
    copy.deletion.again,
  ]);
  await expect(button(page, 'Cancelar')).toBeFocused();
  await inEveryLook(page, () => expect(question(page, 'primeira-quinzena.csv')).toBeVisible());
  await wide(page);
  await button(page, 'Cancelar').click();
  await expect(page.getByRole('alertdialog')).toHaveCount(0);
  await expect(importRows(page)).toHaveCount(2);
  expect(requests).toEqual([]);

  await deletionOf(page, 'primeira-quinzena.csv').click();
  await button(page, copy.deletion.submit).click();
  await expect(notice(page).getByRole('status')).toContainText('Importação eliminada. 3 movimentos removidos.');
  await expect(step(page, copy.heading)).toBeFocused();
  await expect(importRows(page)).toHaveCount(1);
  await expect(page.getByText('primeira-quinzena.csv')).toHaveCount(0);
  await inEveryLook(page, () => expect(notice(page)).toBeVisible());
  await wide(page);

  await page.getByRole('link', { name: 'Movimentos', exact: true }).click();
  await expect(count(page, '2 movimentos')).toBeVisible();
  await expect(page.getByText(/ainda não tem categoria/)).toHaveCount(0);

  // The second file again: only what is missing comes back, by the rule taught.
  await importFile(page, 'março.csv', SECOND, '2 movimentos importados.');
  await page.getByRole('link', { name: 'Ver movimentos' }).click();
  await expect(rows(page).getByRole('rowheader')).toHaveText(SECOND.map(([, description]) => description));
  await expect(chosen(page, 'COMPRA 4821 GINASIO FITUP PORTO')).toHaveText(LEISURE);
  await expect(chosen(page, 'COMPRA 9999 GINASIO FITUP PORTO')).toHaveText(LEISURE);
  await expect(page.getByText('Definida manualmente')).toHaveCount(0);

  // S-008/AC-2: and the first one is new again.
  await importFile(page, 'primeira-quinzena.csv', FIRST, '1 movimento importado.');
  await page.getByRole('link', { name: 'Ver movimentos' }).click();
  await expect(chosen(page, 'COMPRA 0000 LOJA INVENTADA')).toHaveText(UNCATEGORIZED);
});

test('SP-016: the deletion with the keyboard only; an import that added nothing; one already gone @a11y', async ({
  importing: page,
  context,
  startupAddress,
}) => {
  await importFile(page, 'marco.csv', FIRST, '3 movimentos importados.');
  await another();
  await importFile(page, 'outra-vez.csv', FIRST, 'Nenhum movimento novo.');
  await openHistory(page);
  await expect(importRows(page)).toHaveCount(2);
  const other = await context.newPage();
  await other.goto(startupAddress);
  await openHistory(other);
  await expect(importRows(other)).toHaveCount(2);

  await expect(page.getByRole('main')).toBeFocused();
  await tabTo(page, deletionOf(page, 'outra-vez.csv'));
  await page.keyboard.press('Enter');
  await expect(question(page, 'outra-vez.csv').getByRole('paragraph')).toHaveText(['Não há movimentos para remover.']);
  await page.keyboard.press('Escape');
  await expect(deletionOf(page, 'outra-vez.csv')).toBeFocused();
  await page.keyboard.press('Enter');
  await tabTo(page, button(page, copy.deletion.submit));
  await page.keyboard.press('Enter');
  await expect(notice(page)).toContainText('Importação eliminada. Não tinha movimentos.');
  await expect(step(page, copy.heading)).toBeFocused();
  await pressTab(page);
  await expect(deletionOf(page, 'marco.csv')).toBeFocused();

  await deletionOf(other, 'outra-vez.csv').click();
  await button(other, copy.deletion.submit).click();
  await expect(notice(other)).toContainText('Esta importação já não existe.');
  await expect(importRows(other)).toHaveCount(1);
  await expectAccessible(other);

  // The last one: nothing is left, and she is told both things.
  await page.keyboard.press('Enter');
  await tabTo(page, button(page, copy.deletion.submit));
  await page.keyboard.press('Enter');
  await expect(notice(page)).toContainText('Importação eliminada. 3 movimentos removidos.');
  await expect(page.getByText(copy.empty)).toBeVisible();
  await expectAccessible(page);
});

test('SP-016/TC-2: an import deleted in another window while she turns the pages @a11y', async ({
  importing: page,
  context,
  startupAddress,
}) => {
  test.setTimeout(90_000);
  const batch = (place: string, howMany: number): Row[] =>
    Array.from({ length: howMany }, (_, index) => [
      String(28 - Math.floor(index / 5)).padStart(2, '0'),
      `COMPRA ${1000 + index} ${place}`,
      '-3.00',
    ]);
  const stay = batch('LOJA INVENTADA', 110);
  await importFile(page, 'ficam.csv', stay, '110 movimentos importados.');
  await importAndShow(page, 'saem.csv', batch('QUIOSQUE INVENTADO', 30));
  await expect(page.getByText('Página 1 de 3')).toBeVisible();

  const other = await context.newPage();
  await other.goto(startupAddress);
  await openHistory(other);
  await deletionOf(other, 'saem.csv').click();
  await button(other, copy.deletion.submit).click();
  await expect(notice(other)).toContainText('30 movimentos removidos.');

  await button(page, messages.pages.next).click();
  await expect(notice(page)).toContainText(transactions.takenBack.changedElsewhere);
  await expect(page.getByText('Página 1 de 3')).toBeVisible();
  await expect(count(page, '110 movimentos')).toBeVisible();
  await expect(step(page, transactions.list.heading)).toBeFocused();
  await inEveryLook(page, () => expect(notice(page)).toBeVisible());
  await wide(page);
  const seen = await rows(page).getByRole('rowheader').allTextContents();
  for (const position of ['Página 2 de 3', 'Página 3 de 3']) {
    await button(page, messages.pages.next).click();
    await expect(page.getByText(position)).toBeVisible();
    seen.push(...(await rows(page).getByRole('rowheader').allTextContents()));
  }
  expect(seen.sort()).toEqual(stay.map(([, description]) => description).sort());

  // Her own correction, on the last page, does not move her.
  const last = (await rows(page).getByRole('rowheader').first().textContent())!;
  await categoryOf(page, last).selectOption(LEISURE);
  await expect(ruleText(page)).toBeFocused();
  await page.keyboard.press('Escape');
  await expect(page.getByText('Página 3 de 3')).toBeVisible();
  await expect(categoryOf(page, last)).toBeFocused();
});

test('a movement whose import was deleted in another window is said to be gone when she corrects it @a11y', async ({
  importing: page,
  context,
  startupAddress,
}) => {
  await importFile(page, 'ficam.csv', [['20', 'COMPRA 1111 LAVANDARIA INVENTADA', '-3.00']], '1 movimento importado.');
  await importAndShow(page, 'saem.csv', [['28', 'COMPRA 0000 LOJA INVENTADA', '-59.90']]);
  const other = await context.newPage();
  await other.goto(startupAddress);
  await openHistory(other);
  await deletionOf(other, 'saem.csv').click();
  await button(other, copy.deletion.submit).click();
  await expect(notice(other)).toContainText('1 movimento removido.');

  await categoryOf(page, 'COMPRA 0000 LOJA INVENTADA').selectOption(LEISURE);
  await expect(notice(page).getByRole('paragraph')).toHaveText([transactions.category.gone]);
  await expect(rows(page)).toHaveCount(1);
  await expect(categoryOf(page, 'COMPRA 0000 LOJA INVENTADA')).toHaveCount(0);
  await expectAccessible(page);
});
