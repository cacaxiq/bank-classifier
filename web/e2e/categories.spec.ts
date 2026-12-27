// SP-008 on the real program: the categories are made her own.
// Every request to another host fails the test (`test.ts`).
import type { Page } from '@playwright/test';
import { messages } from '../src/messages';
import { expectAccessible, inEveryLook } from './checks';
import { button, tabTo, test } from './importing';
import { listsAreOfTheSystem, pressTab } from './keyboard';
import {
  categoryOf,
  chosen,
  importAndShow,
  LEISURE,
  notice,
  preview,
  ruleText,
  UNCATEGORIZED,
  wide,
  type Row,
} from './movements';
import { expect } from './test';

const { categories: copy, report, rules: rulesCopy } = messages;
const GYM = 'COMPRA 1234 GINASIO FITUP PORTO';
const SECOND_GYM = 'COMPRA 4821 GINASIO FITUP PORTO';
const MARKET = 'COMPRA 2222 CONTINENTE MATOSINHOS';
const MARCH: readonly Row[] = [
  ['28', 'TRF ORDENADO EMPRESA X', '1500.00'],
  ['20', SECOND_GYM, '-29.90'],
  ['15', GYM, '-31.00'],
  ['09', MARKET, '-45.10'],
];

const goTo = async (page: Page, name: string) => {
  await page.getByRole('navigation').getByRole('link', { name, exact: true }).click();
  await expect(page.getByRole('heading', { level: 1, name })).toBeVisible();
};
const openCategories = async (page: Page) => {
  await goTo(page, copy.title);
  await expect(row(page, UNCATEGORIZED)).toBeVisible();
};
const table = (page: Page, name: string) => page.getByRole('table', { name, exact: true });
const row = (page: Page, category: string) =>
  page
    .getByRole('main')
    .getByRole('row')
    .filter({ has: page.getByRole('button', { name: `Mudar o nome da categoria «${category}»`, exact: true }) });
const numberOf = (page: Page, category: string) => row(page, category).locator('.table__cell--end');
const mark = (page: Page, category: string) =>
  page.getByRole('checkbox', { name: `Compromisso fixo de «${category}»`, exact: true });
const field = (page: Page) => page.getByRole('textbox', { name: copy.form.name });
const figure = (page: Page, label: string) =>
  page.locator('.figure').filter({ hasText: label }).locator('.figure__value').first();

test('S-004/AC-1, AC-2, AC-3, AC-6: a category created is there to choose, and its new name shows everywhere @a11y', async ({
  importing: page,
}) => {
  test.setTimeout(120_000);
  await importAndShow(page, 'marco.csv', MARCH);
  await openCategories(page);
  await expect(table(page, 'Despesas').getByRole('row')).toHaveCount(19);
  await expect(table(page, 'Receitas').getByRole('row')).toHaveCount(7);
  await expect(table(page, 'Transferências internas').getByRole('row')).toHaveCount(3);
  await expect(numberOf(page, 'Supermercado')).toHaveText(/^1 movimento\b/);
  await expect(mark(page, 'Habitação')).toBeChecked();
  await expect(row(page, UNCATEGORIZED)).toContainText('Por categorizar (conta como receita ou despesa conforme o sinal)');
  await expect(row(page, UNCATEGORIZED)).toContainText(copy.list.protected);
  await expect(row(page, UNCATEGORIZED).getByRole('button')).toHaveCount(1);
  await inEveryLook(page, () => expect(row(page, UNCATEGORIZED)).toBeVisible());
  await wide(page);

  // A name that is there already, whatever the case and the accents.
  await button(page, copy.create).click();
  await expect(field(page)).toBeFocused();
  await page.keyboard.type('SAUDE');
  await page.keyboard.press('Enter');
  await expect(field(page)).toHaveAccessibleDescription(/Já existe uma categoria com esse nome\.$/);
  await expect(field(page)).toBeFocused();
  await inEveryLook(page, () => expect(button(page, copy.form.submit)).toBeInViewport({ ratio: 1 }));
  await wide(page);
  await field(page).fill('Ginásio');
  await button(page, copy.form.submit).click();
  await expect(notice(page)).toContainText('Categoria «Ginásio» criada.');
  await expect(numberOf(page, 'Ginásio')).toHaveText('0 movimentos');
  await expect(button(page, copy.create)).toBeFocused();

  // From the message to the movement she came to correct.
  await notice(page).getByRole('link', { name: messages.transactions.title, exact: true }).click();
  await categoryOf(page, GYM).selectOption('Ginásio');
  await expect(ruleText(page)).toBeFocused();
  await expect(preview(page)).toContainText('1 passa para a categoria «Ginásio».');
  await page.keyboard.press('Enter');
  await expect(chosen(page, SECOND_GYM)).toHaveText('Ginásio');

  await openCategories(page);
  await expect(numberOf(page, 'Ginásio')).toHaveText(/^2 movimentos\b/);
  await button(page, 'Mudar o nome da categoria «Ginásio»').click();
  await expect(field(page)).toBeFocused();
  await expectAccessible(page);
  await field(page).fill('Desporto e bem-estar');
  await page.keyboard.press('Enter');
  await expect(notice(page)).toContainText('A categoria «Ginásio» chama-se agora «Desporto e bem-estar».');
  await expect(button(page, 'Mudar o nome da categoria «Desporto e bem-estar»')).toBeFocused();

  await goTo(page, messages.transactions.title);
  await expect(chosen(page, GYM)).toHaveText('Desporto e bem-estar');
  await goTo(page, rulesCopy.title);
  await expect(page.getByRole('row').filter({ hasText: 'GINASIO FITUP PORTO' })).toContainText('Desporto e bem-estar');
  await button(page, rulesCopy.create).click();
  await page.getByRole('dialog').getByRole('combobox').selectOption('Desporto e bem-estar');
  await page.keyboard.press('Escape');
  await goTo(page, report.title);
  await expect(page.getByRole('table', { name: report.spendingByCategory })).toContainText('Desporto e bem-estar');
  // The protected one can be renamed.
  await openCategories(page);
  await button(page, `Mudar o nome da categoria «${UNCATEGORIZED}»`).click();
  await field(page).fill('Sem categoria');
  await button(page, copy.rename.submit).click();
  await expect(notice(page)).toContainText('chama-se agora «Sem categoria»');
});

test('S-004/AC-4: "compromisso fixo" is saved when pressed, and the report follows it', async ({ importing: page }) => {
  await importAndShow(page, 'marco.csv', MARCH);
  await openCategories(page);
  await mark(page, 'Supermercado').check();
  await expect(page.getByText('«Supermercado» é agora um compromisso fixo.')).toBeAttached();
  await expect(table(page, 'Receitas').getByRole('checkbox')).toHaveCount(0);
  await goTo(page, report.title);
  await expect(page.getByRole('table', { name: report.fixed.categories })).toContainText('Supermercado');
  await openCategories(page);
  await expect(mark(page, 'Supermercado')).toBeChecked();
  await mark(page, 'Supermercado').uncheck();
  await expect(page.getByText('«Supermercado» já não é um compromisso fixo.')).toBeAttached();
  await goTo(page, report.title);
  await expect(page.getByText(report.fixed.none)).toBeVisible();
});

test('S-004/AC-11: another kind, after a question that says what it changes @a11y', async ({ importing: page }) => {
  test.setTimeout(90_000);
  const spending = () => figure(page, messages.transactions.summary.spending);
  await importAndShow(page, 'marco.csv', MARCH);
  await expect(spending()).toHaveText(/^106,00/);
  await openCategories(page);
  await mark(page, 'Supermercado').check();
  await expect(page.getByText('«Supermercado» é agora um compromisso fixo.')).toBeAttached();
  const opener = button(page, 'Mudar o tipo da categoria «Supermercado»');
  await opener.click();
  const question = page.getByRole('dialog');
  await question.getByRole('radio', { name: 'Transferência interna' }).check();
  await expect(question).toHaveAccessibleName(
    'Mudar o tipo da categoria «Supermercado» de Despesa para Transferência interna?',
  );
  await expect(question.getByRole('status').getByRole('paragraph')).toHaveText([
    '1 movimento passa a contar de forma diferente nos totais e relatórios.',
    'A marca «Compromisso fixo» será removida.',
    'Os movimentos e as regras ficam nesta categoria.',
  ]);
  await inEveryLook(page, () => expect(button(page, copy.kindChange.submit)).toBeInViewport({ ratio: 1 }));
  await wide(page);
  await page.keyboard.press('Escape');
  await expect(question).toHaveCount(0);
  await expect(opener).toBeFocused();
  await expect(mark(page, 'Supermercado')).toBeChecked();

  await opener.click();
  await question.getByRole('radio', { name: 'Transferência interna' }).check();
  await expect(question.getByRole('status')).toContainText('1 movimento');
  await button(page, copy.kindChange.submit).click();
  await expect(notice(page)).toContainText('Tipo alterado.');
  await expect(table(page, 'Transferências internas')).toContainText('Supermercado');
  await expect(opener).toBeFocused();
  await expect(opener).toBeInViewport({ ratio: 1 });
  await goTo(page, messages.transactions.title);
  await expect(spending()).toHaveText(/^60,90/);
  await expect(chosen(page, MARKET)).toHaveText('Supermercado');
  // Back to what it was, and without the mark it lost.
  await openCategories(page);
  await opener.click();
  await question.getByRole('radio', { name: 'Despesa' }).check();
  await expect(question.getByRole('status')).toContainText('1 movimento');
  await button(page, copy.kindChange.submit).click();
  await expect(mark(page, 'Supermercado')).not.toBeChecked();
});

test('S-004/AC-5: deleting: how many, which rules and where to; cancelled, then done; two joined @a11y', async ({
  importing: page,
}) => {
  test.setTimeout(120_000);
  await importAndShow(page, 'marco.csv', MARCH);
  await categoryOf(page, GYM).selectOption(LEISURE);
  await expect(ruleText(page)).toBeFocused();
  await page.keyboard.press('Enter');
  await expect(notice(page)).toContainText('1 movimento foi alterado.');
  await openCategories(page);
  await button(page, `Eliminar a categoria «${LEISURE}»`).click();
  const question = page.getByRole('alertdialog', { name: `Eliminar a categoria «${LEISURE}»?` });
  await expect(question).toContainText(/Serão movidos 2 movimentos e eliminadas? \d+ regras? da categoria «Lazer e cultura»\./);
  await expect(question.getByRole('listitem').filter({ hasText: '«GINASIO FITUP PORTO» → Lazer e cultura' })).toHaveCount(1);
  await expect(question.getByRole('combobox').locator('option:checked')).toHaveText(UNCATEGORIZED);
  await expect(question.getByRole('button', { name: 'Cancelar' })).toBeFocused();
  await inEveryLook(page, () => expect(button(page, copy.deletion.submit)).toBeInViewport({ ratio: 1 }));
  await wide(page);
  await page.keyboard.press('Enter');
  await expect(question).toHaveCount(0);
  await expect(numberOf(page, LEISURE)).toHaveText(/^2 movimentos\b/);

  // Joined with another: that one receives all of them, whatever the rules say.
  await button(page, `Eliminar a categoria «${LEISURE}»`).click();
  await question.getByRole('combobox').selectOption('Saúde');
  // The rules follow, unless she says otherwise.
  await expect(question).toContainText(/Serão movidos 2 movimentos e \d+ regras? da categoria «Lazer e cultura»\./);
  await expect(question.getByRole('radio', { name: /^Passam? para «Saúde»$/ })).toBeChecked();
  await inEveryLook(page, () => expect(question).toBeVisible());
  await wide(page);
  await button(page, copy.deletion.submit).dblclick();
  await expect(notice(page)).toContainText(/Categoria eliminada\. 2 movimentos movidos, \d+ regras? movidas?\./);
  await expect(page.getByRole('heading', { level: 2, name: 'Despesas' })).toBeFocused();
  await expect(row(page, LEISURE)).toHaveCount(0);
  await expect(numberOf(page, 'Saúde')).toHaveText(/^2 movimentos\b/);
  await inEveryLook(page, () => expect(notice(page)).toBeVisible());
  await wide(page);
  await notice(page).getByRole('link', { name: 'Ver os movimentos de «Saúde»' }).click();
  await expect(chosen(page, GYM)).toHaveText('Saúde');
  await expect(chosen(page, SECOND_GYM)).toHaveText('Saúde');
  await expect(categoryOf(page, GYM).locator('option', { hasText: LEISURE })).toHaveCount(0);
  await goTo(page, rulesCopy.title);
  await expect(page.getByRole('row').filter({ hasText: 'GINASIO FITUP PORTO' })).toContainText('Saúde');

  // To "Por categorizar": also the one she had chosen, which a later rule can take.
  await openCategories(page);
  await button(page, 'Eliminar a categoria «Saúde»').click();
  await expect(page.getByRole('alertdialog')).toContainText('também os que escolheu à mão');
  await expect(page.getByRole('alertdialog').getByRole('radio')).toHaveCount(0);
  await button(page, copy.deletion.submit).click();
  await expect(notice(page)).toContainText(/2 movimentos movidos, \d+ regras? eliminadas?/);
  await goTo(page, messages.transactions.title);
  await expect(chosen(page, GYM)).toHaveText(UNCATEGORIZED);
  await categoryOf(page, SECOND_GYM).selectOption('Compras');
  await expect(preview(page)).toContainText('1 passa para a categoria «Compras».');
  await button(page, rulesCopy.proposal.submit).click();
  await expect(chosen(page, GYM)).toHaveText('Compras');
});

test('the whole of "Categorias" with the keyboard only @a11y', async ({ importing: page }) => {
  test.setTimeout(90_000);
  await openCategories(page);
  await expect(page.getByRole('main')).toBeFocused();
  await tabTo(page, button(page, copy.create));
  await page.keyboard.press('Enter');
  await page.keyboard.type('Animais');
  await tabTo(page, page.getByRole('dialog').getByRole('radio', { name: 'Despesa' }));
  await tabTo(page, page.getByRole('dialog').getByRole('checkbox'));
  await page.keyboard.press('Space');
  await tabTo(page, button(page, copy.form.submit));
  await page.keyboard.press('Enter');
  await expect(notice(page)).toContainText('Categoria «Animais» criada.');
  await expect(mark(page, 'Animais')).toBeChecked();

  // The first row of the first table is hers now.
  await expect(button(page, copy.create)).toBeFocused();
  await tabTo(page, mark(page, 'Animais'));
  await page.keyboard.press('Space');
  await expect(page.getByText('«Animais» já não é um compromisso fixo.')).toBeAttached();
  await tabTo(page, button(page, 'Mudar o nome da categoria «Animais»'));
  await page.keyboard.press('Enter');
  await expect(field(page)).toBeFocused();
  await page.keyboard.type('Bichos');
  await page.keyboard.press('Escape');
  await expect(button(page, 'Mudar o nome da categoria «Animais»')).toBeFocused();
  await page.keyboard.press('Enter');
  await page.keyboard.type('Bichos');
  await page.keyboard.press('Enter');
  await expect(button(page, 'Mudar o nome da categoria «Bichos»')).toBeFocused();

  await pressTab(page);
  await page.keyboard.press('Enter');
  const question = page.getByRole('dialog');
  // The first of the two is reached, and Space chooses it.
  await expect(question.getByRole('radio', { name: 'Receita' })).toBeFocused();
  await page.keyboard.press('Space');
  await expect(question.getByRole('status')).toContainText(copy.kindChange.countsNone);
  await tabTo(page, button(page, copy.kindChange.submit));
  await page.keyboard.press('Enter');
  await expect(notice(page)).toContainText('Tipo alterado.');
  await expect(button(page, 'Mudar o tipo da categoria «Bichos»')).toBeFocused();

  await pressTab(page);
  // Enter twice deletes nothing: the second one is "Cancelar".
  await page.keyboard.press('Enter');
  await expect(button(page, 'Cancelar')).toBeFocused();
  await page.keyboard.press('Enter');
  await expect(button(page, 'Eliminar a categoria «Bichos»')).toBeFocused();
  await page.keyboard.press('Enter');
  await expect(page.getByRole('alertdialog').getByRole('status')).toHaveText(
    'A categoria «Bichos» não tem movimentos nem regras.',
  );
  await tabTo(page, button(page, copy.deletion.submit));
  await page.keyboard.press('Enter');
  await expect(notice(page)).toContainText(copy.deletion.doneNothing);
  await expect(page.getByRole('heading', { level: 2, name: 'Receitas' })).toBeFocused();
  await pressTab(page);
  await expect(button(page, 'Mudar o nome da categoria «Juros e rendimentos»')).toBeFocused();
});

test('where the movements go, chosen with the keyboard', async ({ importing: page }) => {
  await importAndShow(page, 'marco.csv', MARCH);
  await openCategories(page);
  await button(page, 'Eliminar a categoria «Pagamento do cartão de crédito»').click();
  await expect(page.getByRole('alertdialog')).toContainText(copy.deletion.cardPayments);
  await page.keyboard.press('Escape');
  await expect(page.getByRole('alertdialog')).toHaveCount(0);
  await button(page, 'Eliminar a categoria «Supermercado»').press('Enter');
  const receiver = page.getByRole('alertdialog').getByRole('combobox');
  await expect(receiver).toBeVisible();
  await pressTab(page, 'back');
  // Before "Cancelar" are the link to "Regras", the frame of the rules when they are many, and the select.
  for (let presses = 0; presses < 3 && !(await receiver.evaluate((one) => one === document.activeElement)); presses += 1) {
    await pressTab(page, 'back');
  }
  await expect(receiver).toBeFocused();
  // An open list of the system is out of reach of these keys: letters choose with it closed.
  if (!listsAreOfTheSystem(page)) {
    await page.keyboard.type('compr');
    await expect(receiver.locator('option:checked')).toHaveText('Compras');
  } else {
    await receiver.selectOption('Compras');
  }
  await tabTo(page, button(page, copy.deletion.submit));
  await page.keyboard.press('Enter');
  await expect(notice(page)).toContainText('Os movimentos e as regras de «Supermercado» estão agora em «Compras».');
});

test('QA 5, QA 6: the bill of the card would count twice; a category gone in another window is told for what it is @a11y', async ({
  importing: page,
  context,
  startupAddress,
}) => {
  await importAndShow(page, 'marco.csv', [...MARCH, ['05', 'VIS PAGAMENTO CARTAO DE CREDITO', '-80.00']]);
  const other = await context.newPage();
  await other.goto(startupAddress);
  await expect(categoryOf(other, GYM)).toBeVisible();

  await openCategories(page);
  await button(page, 'Eliminar a categoria «Pagamento do cartão de crédito»').click();
  const question = page.getByRole('alertdialog');
  await expect(question.getByText(copy.deletion.cardCountsTwice.spending)).toBeVisible();
  await expect(question.getByText(copy.deletion.final)).toBeInViewport({ ratio: 1 });
  await inEveryLook(page, () => expect(question).toBeVisible());
  await wide(page);
  await page.keyboard.press('Escape');

  await button(page, 'Eliminar a categoria «Viagens»').click();
  await button(page, copy.deletion.submit).click();
  await expect(notice(page)).toContainText('Categoria eliminada.');
  await categoryOf(other, GYM).selectOption('Viagens');
  await expect(notice(other)).toContainText(messages.transactions.category.categoryGone);
  await expect(categoryOf(other, GYM).locator('option', { hasText: 'Viagens' })).toHaveCount(0);
});
