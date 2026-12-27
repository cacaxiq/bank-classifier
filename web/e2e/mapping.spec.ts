// SP-007 and the import of SP-011 on the real program: the account remembers
// how its files are read, and a card file is never read the wrong way unseen.
import type { Page } from '@playwright/test';
import { formatMoney } from '../src/format';
import { messages } from '../src/messages';
import { expectAccessible, inEveryLook } from './checks';
import { button, copy, expect, expectResult, read, reading, resultCopy, select, step, tabTo, test } from './importing';
import { bankExport, cardExport, HEADER, inMemory, MOVEMENTS, table } from './statement.mjs';

const { remembered: rememberedCopy } = messages.import;
const CARD = 'Cartão CGD';
const FILE = bankExport();
const NEWER = bankExport([['30', 'COMPRA 0000 LOJA INVENTADA', '-12.30'], ...MOVEMENTS]);

const mappingStep = (page: Page) => step(page, rememberedCopy.heading);
const signBox = (page: Page) => page.getByRole('checkbox', { name: copy.sign.label });
const moneyIn = (page: Page) => page.getByRole('checkbox', { name: messages.import.moneyIn.confirm });
const facts = (page: Page) => page.locator('.mapping').getByRole('definition');
const another = async (page: Page, name: string, content: Uint8Array) => {
  await button(page, resultCopy.again).click();
  await read(page, inMemory(name, content));
};

test('S-002/AC-4, SP-007/TC-3: the second file asks for nothing; done again, another date column is warned about @a11y', async ({
  importing: page,
}) => {
  await read(page, inMemory('marco.csv', FILE));
  await button(page, copy.submit).click();
  await expectResult(page, '3 movimentos importados.');
  await another(page, 'marco-2.csv', NEWER);
  await expect(mappingStep(page)).toBeFocused();
  await expect(facts(page)).toHaveText(['13', 'Data lançamento', 'Descrição', 'Montante', rememberedCopy.negative]);
  await expect(page.getByRole('combobox', { name: copy.date })).toHaveCount(0);
  await expect(reading(page)).toHaveCount(5);
  await inEveryLook(page, () => expect(mappingStep(page)).toBeVisible());
  await page.setViewportSize({ width: 1280, height: 800 });

  await button(page, rememberedCopy.remap).click();
  await expect(step(page, copy.heading)).toBeFocused();
  await expect(select(page, copy.date)).toHaveValue('Data lançamento');
  const warning = page.getByRole('status').filter({ hasText: 'a data veio da coluna «Data lançamento»' });
  await expect(warning).toHaveCount(0);
  await select(page, copy.date).selectOption('Data valor');
  await expect(warning).toBeVisible();
  await expect(button(page, copy.submit)).toBeEnabled();
  await inEveryLook(page, () => expect(warning).toBeVisible());
  await select(page, copy.date).selectOption('Data lançamento');
  await expect(warning).toHaveCount(0);
  await expect(button(page, copy.submit)).toBeEnabled();
  await button(page, copy.submit).click();
  await expectResult(page, '1 movimento importado.');
});

test('S-002/AC-5: a file with another layout: nothing imported, asked again, and the new one is remembered @a11y', async ({
  importing: page,
}) => {
  await read(page, inMemory('marco.csv', FILE));
  await button(page, copy.submit).click();
  await expectResult(page, '3 movimentos importados.');
  const header = HEADER.map((name) => (name === 'Data lançamento' ? 'Data mov.' : name));
  const changed = (day: string) => bankExport([[day, 'COMPRA 0000 LOJA INVENTADA', '-12.30']], [], header);
  await another(page, 'abril.csv', changed('30'));
  await expect(page.getByRole('status').filter({ hasText: copy.layoutChanged })).toBeVisible();
  await expect(step(page, copy.heading)).toBeFocused();
  await inEveryLook(page, () => expect(page.getByText(copy.layoutChanged)).toBeVisible());
  for (const [name, column] of [[copy.date, 'Data mov.'], [copy.description, 'Descrição'], [copy.amount, 'Montante']] as const) {
    await select(page, name).selectOption(column);
  }
  await button(page, copy.submit).click();
  await expectResult(page, '1 movimento importado.');
  await another(page, 'maio.csv', changed('31'));
  await expect(facts(page).nth(1)).toHaveText('Data mov.');
  await button(page, copy.submit).click();
  await expectResult(page, '1 movimento importado.');
});

test('SP-007/TC-4: an import that fails after she left is told where she is, until she closes it @a11y', async ({
  importing: page,
}) => {
  await read(page, inMemory('marco.csv', FILE));
  let letGo!: () => void;
  const gate = new Promise<void>((resolve) => (letGo = resolve));
  await page.route('**/api/imports', async (route) => {
    await gate;
    await route.abort();
  });
  await button(page, copy.submit).click();
  await expect(button(page, copy.submitting)).toBeVisible();
  const goTo = async (name: string) => {
    await page.getByRole('navigation').getByRole('link', { name, exact: true }).click();
    await expect(page.getByRole('main')).toBeFocused();
  };
  await goTo(messages.navigation.entries.transactions);
  letGo();
  const failed = page.getByRole('alert');
  await expect(failed).toContainText('Não foi possível importar o ficheiro «marco.csv». Tente de novo:');
  await inEveryLook(page, () => expect(failed).toBeVisible());
  await page.setViewportSize({ width: 1280, height: 800 });
  await goTo(messages.navigation.entries.accounts);
  await expect(failed).toBeVisible();
  await button(page, messages.message.close).click();
  await expect(failed).toHaveCount(0);
});

test('S-005/AC-2, SP-011/TC-3: a card file in a card account: the sign is proposed, shown, and remembered @a11y', async ({
  importing: page,
  createAccount,
}) => {
  await createAccount({ name: CARD, type: 'credit_card' });
  await page.reload();
  await select(page, messages.import.file.account).selectOption(CARD);
  await read(page, inMemory('cartao.csv', cardExport()));
  await expect(signBox(page)).toBeChecked();
  await expect(signBox(page)).toHaveAccessibleDescription(copy.sign.proposed);
  await expect(reading(page).nth(1)).toContainText(/Saída.*-59,90/);
  await expect(reading(page).nth(3)).toContainText(/PAGAMENTO RECEBIDO.*Entrada.*94,70/);
  const sides = page.getByRole('status').filter({ hasText: 'Nestas linhas:' });
  await expect(sides).toHaveText('Nestas linhas: 4 saídas e 1 entrada.');
  await expect(moneyIn(page)).toHaveCount(0);
  await inEveryLook(page, () => expect(signBox(page)).toBeChecked());
  await page.setViewportSize({ width: 1280, height: 800 });

  // Cleared, by keyboard: every row changes, and it is not imported without a confirmation.
  await select(page, copy.amount).focus();
  await tabTo(page, signBox(page));
  await page.keyboard.press('Space');
  await expect(sides).toHaveText('Nestas linhas: 1 saída e 4 entradas.');
  await expect(reading(page).nth(1)).toContainText(/Entrada.*59,90/);
  await expect(moneyIn(page)).toBeVisible();
  await expect(button(page, copy.submit)).toBeDisabled();
  await inEveryLook(page, () => expect(moneyIn(page)).toBeVisible());
  await page.setViewportSize({ width: 1280, height: 800 });
  await signBox(page).check();
  await expect(moneyIn(page)).toHaveCount(0);
  await button(page, copy.submit).click();
  await expectResult(page, '5 movimentos importados.');

  await button(page, resultCopy.again).click();
  await select(page, messages.import.file.account).selectOption(CARD);
  await read(page, inMemory('cartao-2.csv', cardExport([['29', 'CAFE CENTRAL', '1.30'], ['22', 'LOJA INVENTADA', '8.00']])));
  await expect(facts(page).last()).toHaveText(rememberedCopy.positive);
  await expect(reading(page).nth(1)).toContainText(/Saída.*-1,30/);
  await inEveryLook(page, () => expect(mappingStep(page)).toBeVisible());
  await button(page, copy.submit).click();
  await expectResult(page, '2 movimentos importados.');
});

test('SP-011/TC-3: the same card file in a checking account: nothing is proposed, and she is stopped @a11y', async ({
  importing: page,
}) => {
  await read(page, inMemory('cartao.csv', cardExport()));
  await expect(signBox(page)).not.toBeChecked();
  await expect(page.getByText(copy.sign.proposed)).toHaveCount(0);
  await expect(page.getByText(messages.import.moneyIn.card.box)).toBeVisible();
  await expect(button(page, copy.submit)).toBeDisabled();
  await expectAccessible(page);
});

/** Of a checking account, with enough rows for its sign to be told, also in a card account. */
const SENT_TWICE = [
  ['31', 'TRF ORDENADO EMPRESA X', '1500.00'],
  ...['30', '29', '28', '27', '26'].map((day) => [day, `COMPRA ${day}`, '-12.30'] as const),
] as const;
const ORDEM = bankExport(SENT_TWICE);
const accountField = (page: Page) => select(page, messages.import.file.account);
const CHECKING = 'Conta à ordem CGD';
const elsewhere = (page: Page) => page.getByRole('checkbox', { name: messages.import.otherAccount.confirm });

test('SP-019/TC-4: a file of the checking account sent to the card: only that is said, until she confirms @a11y', async ({
  importing: page,
  createAccount,
}) => {
  await createAccount({ name: CARD, type: 'credit_card' });
  await page.reload();
  await accountField(page).selectOption(CARD);
  await read(page, inMemory('cartao.csv', cardExport()));
  await button(page, copy.submit).click();
  await expectResult(page, '5 movimentos importados.');
  await button(page, resultCopy.again).click();
  await accountField(page).selectOption(CHECKING);
  await read(page, inMemory('ordem.csv', ORDEM));
  await button(page, copy.submit).click();
  await expectResult(page, '6 movimentos importados.');

  // The card remembers other columns: the format changed too, and it is not said yet.
  await button(page, resultCopy.again).click();
  await accountField(page).selectOption(CARD);
  await read(page, inMemory('ordem.csv', ORDEM));
  await expect(step(page, copy.heading)).toBeFocused();
  const box = elsewhere(page);
  await expect(box).toHaveAccessibleDescription(
    /As linhas deste ficheiro já estão na conta «Conta à ordem CGD»\..*6 das 6 linhas entraram com o ficheiro «ordem\.csv»/,
  );
  await expect(page.getByText(copy.layoutChanged)).toHaveCount(0);
  await expect(select(page, copy.date)).toHaveCount(0);
  await expect(page.getByRole('table')).toHaveCount(0);
  await expect(button(page, copy.submit)).toBeDisabled();
  await inEveryLook(page, () => expect(box).not.toBeChecked());
  await page.setViewportSize({ width: 1280, height: 800 });

  // By keyboard: after the link to "Histórico", the box.
  await step(page, copy.heading).focus();
  await tabTo(page, box);
  await page.keyboard.press('Space');
  await expect(page.getByRole('status').filter({ hasText: messages.import.otherAccount.opened })).toHaveCount(1);
  await expect(box).toBeFocused();
  await expect(page.getByText(copy.layoutChanged)).toBeVisible();
  await expect(select(page, copy.date)).toBeVisible();
  await expect(page.getByRole('table', { name: copy.reading })).toBeVisible();
  await inEveryLook(page, () => expect(box).toBeChecked());
  await page.setViewportSize({ width: 1280, height: 800 });
  // The other way out that the message gives.
  await accountField(page).selectOption(CHECKING);
  await read(page, inMemory('ordem.csv', ORDEM));
  await expect(mappingStep(page)).toBeFocused();
  await expect(box).toHaveCount(0);
  await button(page, copy.submit).click();
  await expectResult(page, resultCopy.nothingNew);
});

test('SP-019/TC-1: a file that went to the wrong account: led to "Histórico", deleted there, and each movement counted once @a11y', async ({
  importing: page,
  createAccount,
}) => {
  await createAccount({ name: CARD, type: 'credit_card' });
  await page.reload();
  // The mistake.
  await accountField(page).selectOption(CARD);
  await read(page, inMemory('ordem.csv', ORDEM));
  await button(page, copy.submit).click();
  await expectResult(page, '6 movimentos importados.');

  // The right account, after it.
  await button(page, resultCopy.again).click();
  await accountField(page).selectOption(CHECKING);
  await read(page, inMemory('ordem.csv', ORDEM));
  const warning = page.locator('.confirmation');
  await expect(warning).toContainText('As linhas deste ficheiro já estão na conta «Cartão CGD».');
  await expect(warning).toContainText(/entraram com o ficheiro «ordem\.csv», importado em \d\d\/\d\d\/\d{4}\./);
  await expect(warning).toContainText(
    'Se este ficheiro é de «Conta à ordem CGD», o engano foi nessa importação: elimine-a primeiro no Histórico',
  );
  // Nothing says that the file is of the card.
  await expect(page.getByText('parece ser da conta')).toHaveCount(0);
  await page.getByRole('link', { name: messages.import.otherAccount.history }).click();
  await page.getByRole('button', { name: /^Eliminar a importação do ficheiro «ordem\.csv»/ }).click();
  await button(page, messages.history.deletion.submit).click();
  await expect(page.getByText('6 movimentos removidos.')).toBeVisible();

  await page.getByRole('navigation').getByRole('link', { name: messages.navigation.entries.import, exact: true }).click();
  await accountField(page).selectOption(CHECKING);
  await read(page, inMemory('ordem.csv', ORDEM));
  await expect(step(page, copy.heading)).toBeFocused();
  await expect(elsewhere(page)).toHaveCount(0);
  await expect(moneyIn(page)).toHaveCount(0);
  await button(page, copy.submit).click();
  await expectResult(page, '6 movimentos importados.');
  await page.getByRole('link', { name: resultCopy.transactions }).click();
  await expect(page.getByText('6 movimentos', { exact: true })).toBeVisible();
  const cents = SENT_TWICE.map(([, , amount]) => Math.round(Number(amount) * 100));
  const total = cents.reduce((sum, amount) => sum + amount, 0);
  await expect(page.locator('.figure--featured .figure__value')).toHaveText(formatMoney(total));
});

test('SP-019/TC-5: another amount column clears "os valores positivos são despesas", and says so @a11y', async ({
  importing: page,
}) => {
  await read(page, inMemory('marco.csv', FILE));
  await signBox(page).check();
  const said = page.getByRole('status').filter({ hasText: copy.sign.otherColumn });
  await expect(page.getByText('Nestas linhas: 1 saída e 2 entradas.')).toBeVisible();
  await select(page, copy.amount).selectOption('Saldo');
  await expect(said).toBeVisible();
  await expect(signBox(page)).not.toBeChecked();
  await expect(signBox(page)).toHaveAccessibleDescription(copy.sign.otherColumn);
  await inEveryLook(page, () => expect(said).toBeVisible());
  await signBox(page).check();
  await expect(said).toHaveCount(0);
});

test('a file of a checking account never imported before, sent to the card: she is told what it looks like @a11y', async ({
  importing: page,
  createAccount,
}) => {
  await createAccount({ name: CARD, type: 'credit_card' });
  await page.reload();
  await select(page, messages.import.file.account).selectOption(CARD);
  const days = ['30', '29', '28', '27', '26'].map((day) => [day, `COMPRA ${day}`, '-12.30'] as const);
  await read(page, inMemory('ordem.csv', bankExport([['31', 'TRF ORDENADO EMPRESA X', '1500.00'], ...days])));
  await expect(signBox(page)).not.toBeChecked();
  await expect(signBox(page)).toHaveAccessibleDescription(
    /como num extrato da conta à ordem\. Confirme que é mesmo o extrato de «Cartão CGD»; se não for, troque a conta/,
  );
  await expect(reading(page).nth(1)).toContainText(/TRF ORDENADO EMPRESA X.*Entrada/);
  await inEveryLook(page, () => expect(signBox(page)).toBeVisible());
});

test('QA 2, QA 4: a card file that does not show its sign is asked about; a wrong answer remembered says how to correct it @a11y', async ({
  importing: page,
  createAccount,
}) => {
  await createAccount({ name: CARD, type: 'credit_card' });
  await page.reload();
  const account = select(page, messages.import.file.account);
  await account.selectOption(CARD);
  await read(page, inMemory('cartao.csv', cardExport([['20', 'LOJA INVENTADA', '30.00'], ['12', 'PAGAMENTO CARTAO DE CREDITO', '-30.00']])));
  const question = page.getByRole('group', { name: copy.sign.question });
  await expect(question).toBeVisible();
  await expect(question.getByRole('radio', { checked: true })).toHaveCount(0);
  await expect(page.getByText(copy.sign.missing)).toBeVisible();
  await expect(button(page, copy.submit)).toBeDisabled();
  await inEveryLook(page, () => expect(question).toBeVisible());
  await page.setViewportSize({ width: 1280, height: 800 });
  await question.getByRole('radio', { name: copy.sign.spending }).check();
  await expect(reading(page).nth(1)).toContainText(/LOJA INVENTADA.*Saída/);
  // The wrong one after all, and remembered.
  await question.getByRole('radio', { name: copy.sign.received }).check();
  await expect(reading(page).nth(1)).toContainText(/LOJA INVENTADA.*Entrada/);
  await button(page, copy.submit).click();
  await expectResult(page, '2 movimentos importados.');

  await button(page, resultCopy.again).click();
  await account.selectOption(CARD);
  await read(page, inMemory('cartao-2.csv', cardExport(['28', '27', '26', '25', '24'].map((day) => [day, `CAFE ${day}`, '1.20'] as const))));
  await expect(mappingStep(page)).toBeFocused();
  await expect(page.getByText(messages.import.moneyIn.card.remembered)).toBeVisible();
  await inEveryLook(page, () => expect(moneyIn(page)).toBeVisible());
  await page.setViewportSize({ width: 1280, height: 800 });
  await button(page, rememberedCopy.remap).click();
  await signBox(page).check();
  await expect(moneyIn(page)).toHaveCount(0);
  await expect(reading(page).nth(1)).toContainText(/Saída/);
  await button(page, copy.submit).click();
  await expectResult(page, '5 movimentos importados.');
});

test('review 2: columns that another file could not recognise are not remembered, and she is told why @a11y', async ({
  importing: page,
}) => {
  const file = (day: string) => table([['Data', 'Descrição', 'Valor', 'Valor'], [`${day}/03/2026`, 'CAFE CENTRAL', '-1,20', '-6,10']]);
  const why = page.getByText(messages.import.notRemembered.column_name_repeated);
  for (const [name, day] of [['um.csv', '05'], ['dois.csv', '06']] as const) {
    await read(page, inMemory(name, file(day)));
    await expect(step(page, copy.heading)).toBeFocused();
    for (const [label, column] of [[copy.date, 'Data'], [copy.description, 'Descrição'], [copy.amount, 'Valor (2)']] as const) {
      await select(page, label).selectOption(column);
    }
    await expect(why).toBeVisible();
    await expectAccessible(page);
    await button(page, copy.submit).click();
    await expectResult(page, '1 movimento importado.');
    await expect(why).toBeVisible();
    await button(page, resultCopy.again).click();
  }
});
