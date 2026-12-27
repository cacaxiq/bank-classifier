// SP-011 on the real program: "Contas", and the movements of one account.
import type { Page } from '@playwright/test';
import { messages } from '../src/messages';
import { expectAccessible, inEveryLook } from './checks';
import { button, copy as columnsCopy, expect, expectResult, read, select, step, tabTo, test } from './importing';
import { count, rows } from './movements';
import { bankExport, cardExport, inMemory } from './statement.mjs';

const { accounts: copy, transactions } = messages;
const { internalTransfers: internal } = transactions.summary;
const goTo = async (page: Page, name: string) => {
  await page.getByRole('navigation').getByRole('link', { name, exact: true }).click();
  await expect(page.getByRole('heading', { level: 1, name, exact: true })).toBeVisible();
};
const accountRows = (page: Page) => page.getByRole('table', { name: copy.title }).locator('tbody').getByRole('row');
const apart = (page: Page) => page.getByRole('region', { name: internal.heading });
const filter = (page: Page) => select(page, transactions.account.label);

test('S-005/AC-1: two accounts of each type, one of them by keyboard, each with what is known of it @a11y', async ({
  importing: page,
}) => {
  await goTo(page, copy.title);
  const form = page.getByRole('dialog', { name: copy.form.title });
  await tabTo(page, button(page, copy.create));
  await page.keyboard.press('Enter');
  await expect(form.getByRole('textbox')).toBeFocused();
  await page.keyboard.type('Cartão A');
  await page.keyboard.press('Tab');
  await page.keyboard.press('ArrowRight');
  await expect(form.getByRole('radio', { name: copy.types.credit_card })).toBeChecked();
  await inEveryLook(page, () => expect(form).toBeVisible());
  await page.setViewportSize({ width: 1280, height: 800 });
  await page.keyboard.press('Enter');
  await expect(form).toHaveCount(0);
  await expect(page.getByRole('status').filter({ hasText: 'Conta «Cartão A» criada.' })).toBeVisible();
  await expect(button(page, copy.create)).toBeFocused();

  for (const [name, type] of [['Cartão B', copy.types.credit_card], ['Conta da casa', copy.types.checking]] as const) {
    await button(page, copy.create).click();
    await form.getByRole('textbox').fill(name);
    await form.getByRole('radio', { name: type }).check();
    await button(page, copy.form.submit).click();
    await expect(form).toHaveCount(0);
  }
  await button(page, copy.create).click();
  await form.getByRole('textbox').fill('cartão b');
  await page.keyboard.press('Enter');
  await expect(form.getByRole('alert')).toHaveText(copy.form.nameTaken);
  await expectAccessible(page);
  await page.keyboard.press('Escape');

  await expect(accountRows(page).getByRole('rowheader')).toHaveText(['Cartão A', 'Cartão B', 'Conta à ordem CGD', 'Conta da casa']);
  await page.getByRole('main').getByRole('link', { name: copy.import }).click();
  // QA 5: the account just created is the one chosen.
  await expect(select(page, messages.import.file.account).locator('option:checked')).toHaveText('Conta da casa');
  await select(page, messages.import.file.account).selectOption('Cartão A');
  await read(page, inMemory('cartao.csv', cardExport()));
  await button(page, columnsCopy.submit).click();
  await expectResult(page, '5 movimentos importados.');
  await goTo(page, copy.title);
  await expect(accountRows(page).first().getByRole('cell')).toHaveText([copy.types.credit_card, '5', 'Sim']);
  await expect(accountRows(page).nth(1).getByRole('cell')).toHaveText([copy.types.credit_card, '0', 'Não']);
  await inEveryLook(page, () => expect(accountRows(page)).toHaveCount(4));
});

test('S-005/AC-7, AC-9, SP-011/TC-4, TC-5: the bill of the card is apart, with the reason; one account at a time @a11y', async ({
  importing: page,
  createAccount,
}) => {
  test.setTimeout(90_000);
  await createAccount({ name: 'Cartão CGD', type: 'credit_card' });
  await page.reload();
  const importInto = async (account: string, name: string, content: Uint8Array, result: string) => {
    await goTo(page, messages.import.title);
    await select(page, messages.import.file.account).selectOption(account);
    await read(page, inMemory(name, content));
    await button(page, columnsCopy.submit).click();
    await expectResult(page, result);
    await goTo(page, transactions.title);
  };
  await importInto(
    'Conta à ordem CGD',
    'ordem.csv',
    bankExport([
      ['30', 'VIS PAGAMENTO CARTAO DE CREDITO', '-80.00'],
      ['12', 'COMPRA CONTINENTE MATOSINHOS', '-45.10'],
    ]),
    '2 movimentos importados.',
  );
  await expect(apart(page)).toContainText(internal.why);
  await expect(apart(page)).toContainText(internal.cardMissing);
  const bill = rows(page).filter({ hasText: 'VIS PAGAMENTO CARTAO DE CREDITO' });
  await expect(bill).toContainText(transactions.list.notCounted);
  await expect(page.getByText(transactions.list.notCounted, { exact: true })).toHaveCount(1);

  await importInto(
    'Cartão CGD',
    'cartao.csv',
    cardExport([
      ['20', 'COMPRA CONTINENTE MAIA', '30.00'],
      ['18', 'LOJA INVENTADA', '50.00'],
      ['15', 'CAFE CENTRAL', '1.20'],
      ['14', 'CINEMA INVENTADO', '7.00'],
      ['02', 'PAGAMENTO CARTAO DE CREDITO', '-80.00'],
    ]),
    '5 movimentos importados.',
  );
  await expect(apart(page)).toContainText(internal.cardThere);
  await expect(apart(page)).not.toContainText(internal.cardMissing);
  // The card begins first: no bill is older than its purchases.
  await expect(apart(page)).not.toContainText('ainda não foram importadas');
  await expect(count(page, '7 movimentos')).toBeVisible();
  await expect(rows(page).first().getByRole('cell').nth(1)).toHaveText('Conta à ordem CGD');
  await inEveryLook(page, () => expect(apart(page)).toBeVisible());
  await page.setViewportSize({ width: 1280, height: 800 });

  await filter(page).focus();
  await filter(page).selectOption('Cartão CGD');
  await expect(count(page, '5 movimentos')).toBeVisible();
  await expect(filter(page)).toBeFocused();
  await expect(page).toHaveURL(/\/movimentos\?account_id=[^&]+$/);
  await page.getByRole('table', { name: transactions.summary.spendingByCategory }).getByRole('link', { name: 'Supermercado' }).click();
  await expect(count(page, '1 movimento')).toBeVisible();
  await expect(rows(page).getByRole('rowheader')).toHaveText(['COMPRA CONTINENTE MAIA']);
  await expect(step(page, transactions.list.heading)).toBeFocused();
  await expect(page.getByText('Só a categoria «Supermercado»')).toBeVisible();
  await inEveryLook(page, () => expect(rows(page)).toHaveCount(1));
  await page.setViewportSize({ width: 1280, height: 800 });
  await page.getByRole('link', { name: transactions.list.showAll }).click();
  await expect(count(page, '5 movimentos')).toBeVisible();
  // The address has both, so the page read again, and "back", are the same list.
  await page.goBack();
  await expect(count(page, '1 movimento')).toBeVisible();
  await page.reload();
  await expect(count(page, '1 movimento')).toBeVisible();
  await expect(filter(page).locator('option:checked')).toHaveText('Cartão CGD');
  await filter(page).selectOption(transactions.account.all);
  await expect(count(page, '2 movimentos')).toBeVisible();
});

test('QA 3: bills from before the card begins: how many, how much and what is missing, in the accounts that have them @a11y', async ({
  importing: page,
  createAccount,
}) => {
  await createAccount({ name: 'Cartão CGD', type: 'credit_card' });
  const importInto = async (account: string, name: string, content: Uint8Array) => {
    await goTo(page, messages.import.title);
    await select(page, messages.import.file.account).selectOption(account);
    await read(page, inMemory(name, content));
    await button(page, columnsCopy.submit).click();
    await expect(step(page, messages.import.result.heading)).toBeFocused();
    await goTo(page, transactions.title);
  };
  await importInto(
    'Conta à ordem CGD',
    'ordem.csv',
    bankExport([
      ['30', 'VIS PAGAMENTO CARTAO DE CREDITO', '-80.00'],
      ['08', 'VIS PAGAMENTO CARTAO DE CREDITO', '-120.50'],
      ['05', 'VIS PAGAMENTO CARTAO DE CREDITO', '-300.00'],
    ]),
  );
  // Without the card, the sentence is the one that says so.
  await expect(apart(page)).toContainText(internal.cardMissing);
  await expect(apart(page)).not.toContainText('ainda não foram importadas');
  await importInto(
    'Cartão CGD',
    'cartao.csv',
    cardExport(['28', '26', '24', '22', '20'].map((day) => [day, `LOJA INVENTADA ${day}`, '10.00'] as const)),
  );
  const older = page.getByText(
    /^2 pagamentos do cartão, no total de 420,50\s€, são anteriores a 20\/03\/2026, o primeiro dia de «Cartão CGD»\. .* as despesas dessa altura estão incompletas\./,
  );
  await expect(older).toBeVisible();
  await inEveryLook(page, () => expect(older).toBeVisible());
});
