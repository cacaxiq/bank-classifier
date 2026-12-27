// SP-005 on the real program, as she sees it: Excel files, another line for the
// header, debit and credit apart, and the files that cannot be read.
import type { Page } from '@playwright/test';
import { formatMoney } from '../src/format';
import { messages } from '../src/messages';
import { inEveryLook } from './checks';
import { button, copy, expect, expectResult, fileCopy, fileField, problems, read, reading, resultCopy, select, step, tabTo, test } from './importing';
import { rows as movementRows } from './movements';
import { inMemory, spreadsheet, table } from './statement.mjs';
import { WITH_PASSWORD, workbook } from './workbook.mjs';

const { remembered: rememberedCopy, reasons } = messages.import;
const option = (page: Page, name: string) => page.getByRole('radio', { name, exact: true });
const line = (page: Page, row: number) => page.getByRole('radio', { name: new RegExp(`^Linha ${row}: `) });
const openHeader = (page: Page) => button(page, copy.header.wrong);
const wide = (page: Page) => page.setViewportSize({ width: 1280, height: 800 });
/** The movements as the list shows them: name, and amount with its sign. */
async function expectMovements(page: Page, expected: readonly (readonly [description: string, cents: number])[]) {
  await page.getByRole('link', { name: resultCopy.transactions }).click();
  await expect(movementRows(page).getByRole('rowheader')).toHaveText(expected.map(([description]) => description));
  for (const [index, [, cents]] of expected.entries()) {
    await expect(movementRows(page).nth(index)).toContainText(formatMoney(cents));
  }
}

for (const kind of ['xlsx', 'xls']) {
  test(`S-002/AC-1, AC-2: an .${kind} with lines above its table is read and imported like a CSV @a11y`, async ({ importing: page }) => {
    await expect(fileField(page)).toHaveAccessibleDescription(/em formato CSV ou Excel/);
    await read(page, spreadsheet(`synthetic-statement.${kind}`));
    await expect(step(page, copy.heading)).toBeFocused();
    await expect(page.getByText(copy.recognised)).toBeVisible();
    await expect(page.getByText(/^A tabela começa na linha 6\./)).toBeVisible();
    await expect(page.getByText('TITULAR INVENTADO')).toHaveCount(0);
    await expect(reading(page).nth(1)).toContainText(/05\/03\/2026.*Saída.*-45,10/);
    // What begins as a formula is a text like any other.
    await expect(reading(page).nth(5)).toContainText('=1+1');
    await inEveryLook(page, () => expect(reading(page).nth(5)).toBeVisible());
    await wide(page);
    await button(page, copy.submit).click();
    await expectResult(page, '5 movimentos importados.');
    await expect(page.getByText(`Ficheiro: «synthetic-statement.${kind}»`)).toBeVisible();
    await expectMovements(page, [
      ['SUPERMERCADO INVENTADO', -4510],
      ['ORDENADO INVENTADO', 123456],
      ['FARMÁCIA SÃO JOÃO', -105050],
      ['CAFÉ INVENTADO', -80],
      ['=1+1', -300],
    ]);
  });
}

/** The line above the first movement says nothing of the columns: it is the one found. */
const WRONG_HEADER = [
  ['Extrato', '', '', ''],
  ['Quando', 'Descrição', 'Quanto', 'Saldo'],
  ['por ordem', 'inversa', 'em euros', 'em euros'],
  ['06-03-2026', 'CAFE CENTRAL', '-1,20', '10,00'],
  ['05-03-2026', 'LOJA INVENTADA', '-20,00', '11,20'],
];

test('S-002/AC-2: the header found is not right: by keyboard she chooses the line, and only then the columns @a11y', async ({
  importing: page,
}) => {
  await read(page, inMemory('extrato.csv', table(WRONG_HEADER)));
  await expect(step(page, copy.heading)).toBeFocused();
  await tabTo(page, openHeader(page));
  await page.keyboard.press('Enter');
  await expect(openHeader(page)).toHaveAttribute('aria-expanded', 'true');
  await expect(page.getByRole('group', { name: copy.header.label })).toBeVisible();
  await expect(line(page, 3)).toBeChecked();
  await tabTo(page, line(page, 3));
  await page.keyboard.press('ArrowUp');
  await expect(line(page, 2)).toBeChecked();
  await expect(page.getByText('O cabeçalho é agora a linha 2.')).toBeVisible();
  await expect(line(page, 2)).toBeFocused();
  await inEveryLook(page, () => expect(line(page, 2)).toBeChecked());
  await wide(page);

  for (const [name, column] of [[copy.date, 'Quando'], [copy.description, 'Descrição'], [copy.amount, 'Quanto']] as const) {
    await select(page, name).selectOption(column);
  }
  // What was the header is a line like any other, and is said to be left out.
  await expect(reading(page).nth(1)).toContainText('Data ilegível: a linha 3 não vai ser importada.');
  await expect(reading(page).nth(2)).toContainText('CAFE CENTRAL');
  await button(page, copy.submit).click();
  await expectResult(page, '2 movimentos importados.');

  // SP-005/TC-9: the header she chose is found again by its names, on another line.
  await button(page, resultCopy.again).click();
  await read(page, inMemory('abril.csv', table([['Conta', 'x'], ...WRONG_HEADER, ['04-03-2026', 'PADARIA INVENTADA', '-2,00', '31,20']])));
  await expect(step(page, rememberedCopy.heading)).toBeFocused();
  await expect(page.locator('.mapping').getByRole('definition').first()).toHaveText('3');
  await button(page, copy.submit).click();
  await expectResult(page, '1 movimento importado.');
});

const TWO_COLUMNS = [
  ['Data', 'Descrição', 'Débito', 'Crédito', 'Saldo'],
  ['2026-03-07', 'TRF ORDENADO EMPRESA X', '', '1.500,00', '1.478,80'],
  ['2026-03-06', 'LOJA INVENTADA', '20,00', '', '-21,20'],
  ['2026-03-05', 'CAFE CENTRAL', '1,20', '', '-1,20'],
  ['2026-03-04', 'LINHA COM OS DOIS', '3,00', '4,00', '0,00'],
];

test('S-002/AC-3, SP-005/TC-7, TC-9: money out in one column and money in in the other, and remembered so @a11y', async ({
  importing: page,
}) => {
  await read(page, inMemory('marco.csv', table(TWO_COLUMNS)));
  await expect(option(page, copy.amountMode.debit_credit)).toBeChecked();
  await expect(select(page, copy.debit)).toHaveValue('Débito');
  await expect(select(page, copy.credit)).toHaveValue('Crédito');
  await expect(page.getByRole('checkbox', { name: copy.sign.label })).toHaveCount(0);
  await expect(reading(page).nth(1)).toContainText(/Entrada.*1\s500,00/);
  await expect(reading(page).nth(2)).toContainText(/Saída.*-20,00/);
  await expect(reading(page).nth(4)).toContainText(`${reasons.debit_and_credit_both_filled}: a linha 5 não vai ser importada.`);
  await inEveryLook(page, () => expect(select(page, copy.credit)).toBeVisible());
  await wide(page);

  // One of the two as the only amount would read spending as money in: refused, and the way out is in sight.
  await option(page, copy.amountMode.signed).check();
  await expect(button(page, copy.submit)).toBeDisabled();
  await select(page, copy.amount).selectOption('Débito');
  await expect(page.getByRole('alert')).toHaveText(problems.debit_credit_columns);
  await expect(select(page, copy.amount)).toHaveAccessibleDescription(problems.debit_credit_columns);
  await expect(button(page, copy.submit)).toBeDisabled();
  await inEveryLook(page, () => expect(page.getByRole('alert')).toBeVisible());
  await wide(page);
  await option(page, copy.amountMode.debit_credit).check();
  await expect(button(page, copy.submit)).toBeEnabled();

  await button(page, copy.submit).click();
  await expectResult(page, '3 movimentos importados.');
  await expect(page.getByRole('rowheader', { name: reasons.debit_and_credit_both_filled })).toBeVisible();
  await button(page, resultCopy.again).click();
  await read(page, inMemory('marco-2.csv', table([['Conta', 'x'], ...TWO_COLUMNS])));
  await expect(step(page, rememberedCopy.heading)).toBeFocused();
  await expect(page.locator('.mapping').getByRole('term')).toHaveText([
    rememberedCopy.headerRow, 'Data', 'Descrição', 'Débito', 'Crédito',
  ]);
  await inEveryLook(page, () => expect(page.locator('.mapping')).toBeVisible());
  await wide(page);
  await button(page, copy.submit).click();
  await expectResult(page, resultCopy.nothingNew);
  await expectMovements(page, [['TRF ORDENADO EMPRESA X', 150000], ['LOJA INVENTADA', -2000], ['CAFE CENTRAL', -120]]);
});

test('SP-005/TC-4, TC-11: a file without a header, and a web page called .xls: beside the field, what to do @a11y', async ({
  importing: page,
}) => {
  const movements = [['05-03-2026', 'CAFE', '-1,20'], ['04-03-2026', 'LOJA', '-2,20'], ['03-03-2026', 'PADARIA', '-3,20']];
  await read(page, inMemory('sem-cabecalho.csv', table(movements)));
  const alert = page.getByRole('alert');
  await expect(alert).toHaveText(problems.header_missing);
  await expect(fileField(page)).toBeFocused();
  await expect(fileField(page)).toHaveAccessibleDescription(/Acrescente-a por cima do primeiro movimento/);
  await inEveryLook(page, () => expect(alert).toBeVisible());
  await wide(page);

  await read(page, inMemory('extrato.xls', table([['<html><table><tr><td>Data</td></tr></table></html>']])));
  await expect(alert).toContainText(`${problems.file_not_readable} ${problems.openedByExcel}`);
  await expect(step(page, copy.heading)).toHaveCount(0);

  // The line that was missing, as the message says.
  await read(page, inMemory('com-cabecalho.csv', table([['Quando', 'O quê', 'Quanto'], ...movements])));
  await expect(step(page, copy.heading)).toBeFocused();
  await expect(page.getByText(copy.unknown)).toBeVisible();
  for (const [name, column] of [[copy.date, 'Quando'], [copy.description, 'O quê'], [copy.amount, 'Quanto']] as const) {
    await select(page, name).selectOption(column);
  }
  await expect(page.getByText(messages.import.notRemembered.column_name_like_data)).toBeVisible();
  await button(page, copy.submit).click();
  await expectResult(page, '3 movimentos importados.');
});

test('SP-005/TC-8: no row can be read: it says why, in place of what was recognised, and nothing is imported @a11y', async ({
  importing: page,
}) => {
  await read(
    page,
    inMemory('datas.csv', table([['Data', 'Descrição', 'Montante'], ['5 de março', 'CAFE CENTRAL', '-1,20'], ['6 de março', 'LOJA', '-2,20']])),
  );
  await expect(step(page, copy.heading)).toBeFocused();
  const said = page.getByRole('status').filter({ hasText: copy.nothingReadable.title });
  await expect(said).toContainText(copy.nothingReadable.date_unreadable);
  await expect(page.getByText(copy.recognised)).toHaveCount(0);
  await expect(button(page, copy.submit)).toBeDisabled();
  await inEveryLook(page, () => expect(said).toBeVisible());
  await expect(page.getByText(fileCopy.heading)).toBeVisible();
});

const MONTH = (day: string, name: string) => [
  ['Data', 'Descrição', 'Montante'],
  [`${day}/03/2026`, `LOJA ${name}`, '-2,20'],
  [`${day}/03/2026`, `CAFE ${name}`, '-1,20'],
];

test('QA 3: a workbook with a password, and one whose first sheet has no table: what works in Excel, each in its line @a11y', async ({
  importing: page,
}) => {
  const alert = page.getByRole('alert');
  for (const [name, content] of [
    ['extrato-com-senha.xlsx', WITH_PASSWORD],
    ['extrato-com-senha.xls', WITH_PASSWORD],
    ['segunda-folha.xlsx', workbook([['Resumo', [['Banco Inventado']]], ['Movimentos', MONTH('05', 'INVENTADA')]])],
  ] as const) {
    await read(page, inMemory(name, content));
    await expect(fileField(page)).toHaveAccessibleDescription(new RegExp(name.replace('.', '\\.')));
    await expect(alert).toContainText(problems.password);
    await expect(alert).toContainText(problems.firstSheet);
    await expect(step(page, copy.heading)).toHaveCount(0);
  }
  await inEveryLook(page, () => expect(alert).toBeVisible());
  await wide(page);
  // A CSV has neither sheets nor a password.
  await read(page, inMemory('extrato.csv', table([['nada', 'disto'], ['é', 'um extrato']])));
  await expect(alert).toHaveText(problems.file_not_readable);
});

test('QA 4: rows left out after the tenth are told before importing, with which and why @a11y', async ({ importing: page }) => {
  const day = (index: number) => (index < 15 ? `${String(index + 1).padStart(2, '0')}/03/2026` : `${index + 1}-3-2026`);
  const lines = Array.from({ length: 28 }, (_, index) => [day(index), `LOJA ${index} INVENTADA`, '-1,20']);
  await read(page, inMemory('marco.csv', table([['Data', 'Descrição', 'Montante'], ...lines])));
  await expect(reading(page)).toHaveCount(11);
  await expect(page.getByText(/a linha \d+ não vai ser importada/)).toHaveCount(0);
  const told = page.getByRole('status').filter({ hasText: '13 linhas não vão ser importadas.' });
  await expect(told).toBeVisible();
  // Also beside the button, whatever part of the step is in sight.
  await expect(page.locator('.step__actions')).toContainText('13 linhas não vão ser importadas.');
  await expect(button(page, copy.submit)).toBeEnabled();
  const which = page.getByRole('table', { name: copy.willBeLeftOut.caption });
  await expect(which).toBeHidden();
  await page.getByText(copy.willBeLeftOut.see).press('Enter');
  await expect(which.locator('tbody tr')).toHaveCount(13);
  await expect(which.locator('tbody tr').first()).toContainText(/17.*Data ilegível.*16-3-2026/);
  await inEveryLook(page, () => expect(which).toBeVisible());
  await wide(page);
  await button(page, copy.submit).click();
  await expectResult(page, '15 movimentos importados.');
  await expect(page.getByRole('table', { name: '13 linhas não foram importadas:' })).toBeVisible();

  // A file that is read whole says nothing of this, remembered or not.
  await button(page, resultCopy.again).click();
  await read(page, inMemory('inteiro.csv', table([['Data', 'Descrição', 'Montante'], ...lines.slice(0, 15)])));
  await expect(step(page, rememberedCopy.heading)).toBeFocused();
  await expect(page.getByText(/não vão? ser importad/)).toHaveCount(0);
  await read(page, inMemory('marco.csv', table([['Data', 'Descrição', 'Montante'], ...lines])));
  await expect(told).toBeVisible();
});

test('QA 5: a workbook with a month in each sheet: which was read, how many were not, and how to bring them @a11y', async ({
  importing: page,
}) => {
  const [march, april] = [MONTH('05', 'DE MARCO'), MONTH('06', 'DE ABRIL')];
  await read(page, inMemory('ano.xlsx', workbook([['Março', march], ['Abril', april], ['Vazia', []]])));
  const told = page.getByRole('status').filter({ hasText: 'Só foi lida a folha «Março».' });
  await expect(told).toContainText(copy.sheets.unread.one);
  await expect(told).toContainText(copy.sheets.wayOut.one);
  await expect(reading(page)).toHaveCount(3);
  await inEveryLook(page, () => expect(told).toBeVisible());
  await wide(page);
  await button(page, copy.submit).click();
  await expectResult(page, '2 movimentos importados.');

  // As the message says: the other one first. Now the columns are remembered, and it is told there too.
  await button(page, resultCopy.again).click();
  await read(page, inMemory('ano.xlsx', workbook([['Abril', april], ['Março', march]])));
  await expect(step(page, rememberedCopy.heading)).toBeFocused();
  await expect(page.getByRole('status').filter({ hasText: 'Só foi lida a folha «Abril».' })).toBeVisible();
  await button(page, copy.submit).click();
  await expectResult(page, '2 movimentos importados.');

  await button(page, resultCopy.again).click();
  await read(page, inMemory('so-uma.xlsx', workbook([['Abril', april]])));
  await expect(step(page, rememberedCopy.heading)).toBeFocused();
  await expect(page.getByText(/^Só foi lida a folha/)).toHaveCount(0);
});
