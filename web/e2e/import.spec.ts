import type { Page } from '@playwright/test';
import { messages } from '../src/messages';
import { expectAccessible, inEveryLook } from './checks';
import { readToken } from './harness.mjs';
import {
  ACCOUNT_NUMBER,
  bankExport,
  filesFolder,
  FOOTER,
  HEADER,
  IMAGE,
  MOVEMENTS,
  OPENING_BALANCE,
  ROW_BALANCE,
  table,
  type FilesFolder,
} from './statement.mjs';
import { expect, testOnFreshData } from './test';

const { file: fileCopy, columns: copy, result: resultCopy, problems } = messages.import;
const NBSP = '\u00a0';

type Fixtures = {
  /** Writes a file for the browser to choose; it goes away with the test. */
  save: FilesFolder['save'];
  /** The import screen, with one account created. */
  importing: Page;
};
const test = testOnFreshData.extend<Fixtures>({
  save: async ({}, use) => {
    const files = filesFolder();
    await use(files.save);
    files.remove();
  },
  importing: async ({ page, application, startupAddress }, use) => {
    const created = await page.request.post(`${application.origin}/api/accounts`, {
      headers: { Authorization: `Bearer ${readToken(application.folder)}`, Origin: application.origin },
      data: { name: 'Conta à ordem CGD', type: 'checking' },
    });
    expect(created.status()).toBe(201);
    const complaints: string[] = [];
    page.on('pageerror', (error) => complaints.push(error.message));
    await page.goto(startupAddress);
    await page.getByRole('link', { name: messages.accounts.import }).click();
    await expect(page.getByRole('heading', { level: 1, name: 'Importar' })).toBeVisible();
    await use(page);
    expect(complaints).toEqual([]);
  },
});

const step = (page: Page, name: string) => page.getByRole('heading', { level: 2, name });
const fileField = (page: Page) => page.getByLabel(fileCopy.field);
const button = (page: Page, name: string) => page.getByRole('button', { name, exact: true });
const select = (page: Page, name: string) => page.getByRole('combobox', { name });
const reading = (page: Page) => page.getByRole('table', { name: copy.reading }).getByRole('row');

async function read(page: Page, file: string) {
  await fileField(page).setInputFiles(file);
  await button(page, fileCopy.submit).click();
}
async function expectResult(page: Page, text: string) {
  await expect(step(page, resultCopy.heading)).toBeFocused();
  await expect(page.getByText(text)).toBeVisible();
}
/** Nothing of the lines around the table is in the page, not even hidden. */
async function expectNothingOfTheAccount(page: Page) {
  const content = await page.content();
  for (const text of [ACCOUNT_NUMBER, OPENING_BALANCE, FOOTER, 'Banco Inventado']) {
    expect(content.includes(text)).toBe(false);
  }
}

test('S-001/AC-12, AC-13, AC-14: the export of the bank is imported as proposed', async ({ importing: page, save }) => {
  await read(page, save('extrato.csv', bankExport()));
  await expect(step(page, copy.heading)).toBeFocused();
  await expect(page.getByText(copy.recognised)).toBeVisible();
  await expect(page.getByText(/^A tabela começa na linha 13\. 10 linhas fora da tabela/)).toBeVisible();
  await expect(select(page, copy.date)).toHaveValue('Data lançamento');
  await expect(select(page, copy.description)).toHaveValue('Descrição');
  await expect(select(page, copy.amount)).toHaveValue('Montante');
  // S-001/AC-9, S-001/AC-3: accents, dates and amounts, before anything is stored.
  await expect(reading(page).nth(1)).toContainText(/28\/03\/2026COMPRA 4821 GINASIO INVENTADO.*-29,90/);
  await expect(reading(page).nth(2)).toContainText(/05\/03\/2026FARMÁCIA SÃO JOÃO/);
  await expect(reading(page).nth(2)).toContainText(`-1${NBSP}234,56${NBSP}€`);
  await expect(reading(page)).toHaveCount(1 + MOVEMENTS.length);
  await expectNothingOfTheAccount(page);

  await button(page, copy.submit).click();
  await expectResult(page, '3 movimentos importados.');
  await expectNothingOfTheAccount(page);
  expect((await page.content()).includes(ROW_BALANCE)).toBe(false);

  await page.getByRole('link', { name: resultCopy.accounts }).click();
  await expect(page.getByRole('row', { name: /Conta à ordem CGD/ }).getByRole('cell')).toHaveText(['Conta à ordem', '3']);
});

test('S-001/AC-2, AC-3: columns with unknown names are chosen by hand', async ({ importing: page, save }) => {
  await read(
    page,
    save(
      'outro-banco.csv',
      table([
        ['Quando', 'O quê', 'Quanto'],
        ['05/03/2026', 'CAFÉ DE LADO NENHUM', '-1.234,56'],
        ['06/03/2026', 'REEMBOLSO', '45,1'],
      ]),
    ),
  );
  await expect(page.getByText(copy.unknown)).toBeVisible();
  await expect(button(page, copy.submit)).toBeDisabled();
  await select(page, copy.date).selectOption('Quando');
  await select(page, copy.description).selectOption('O quê');
  await select(page, copy.amount).selectOption('Quanto');
  await expect(reading(page).nth(1)).toContainText(`-1${NBSP}234,56${NBSP}€`);
  await expect(reading(page).nth(2)).toContainText(`45,10${NBSP}€`);
  await button(page, copy.submit).click();
  await expectResult(page, '2 movimentos importados.');
});

test('S-001/AC-13: a proposed column can be changed before importing', async ({ importing: page, save }) => {
  await read(page, save('extrato.csv', bankExport()));
  await expect(reading(page).nth(1)).toContainText('28/03/2026');
  await select(page, copy.date).selectOption('Data valor');
  await expect(reading(page).nth(1)).toContainText('01/04/2026');

  await select(page, copy.date).selectOption('Montante');
  await expect(page.getByRole('alert')).toHaveText(problems.mapping_invalid);
  await expect(button(page, copy.submit)).toBeDisabled();
  await select(page, copy.date).selectOption('Data valor');
  await expect(reading(page).nth(1)).toContainText('01/04/2026');
  await button(page, copy.submit).click();
  await expectResult(page, '3 movimentos importados.');
});

test('S-001/AC-7: rows left out are shown before and after, with the reason', async ({ importing: page, save }) => {
  const file = bankExport(MOVEMENTS, [
    ['01-03-2026', '01-03-2026', 'POR CONFIRMAR', 'n/d', '', ''],
    ['01-03-2026', '01-03-2026', '', '-1.00', '', ''],
    ['Saldo final', '', '', '10.00', '', ''],
  ]);
  await read(page, save('extrato.csv', file));
  await expect(reading(page).nth(4)).toHaveText('Montante ilegível: a linha 17 não vai ser importada.');
  await button(page, copy.submit).click();
  await expectResult(page, '3 movimentos importados.');
  const rows = page.getByRole('table', { name: '3 linhas não foram importadas:' }).getByRole('row');
  await expect(rows.nth(1)).toContainText('17');
  await expect(rows.nth(1)).toContainText('01-03-2026 · 01-03-2026 · POR CONFIRMAR · n/d');
  await expect(rows.getByRole('rowheader')).toHaveText(['Montante ilegível', 'Descrição em falta', 'Data ilegível']);

  await button(page, resultCopy.again).click();
  await expect(page.getByText(messages.file.none)).toBeVisible();
  await expect(step(page, copy.heading)).toHaveCount(0);
});

test('S-001/AC-9: accents of a file in Windows-1252 are intact', async ({ importing: page, save }) => {
  const rows = [HEADER.slice(0, 4), ['05-03-2026', '05-03-2026', 'FARMÁCIA SÃO JOÃO', '-1,00']];
  await read(page, save('antigo.csv', table(rows, 'latin1')));
  await expect(reading(page).getByRole('rowheader')).toHaveText('FARMÁCIA SÃO JOÃO');
  await button(page, copy.submit).click();
  await expectResult(page, '1 movimento importado.');
});

test('S-001/AC-8, SP-003/TC-6: a file that cannot be read says what to do @a11y', async ({ importing: page, save }) => {
  const sent: string[] = [];
  page.on('request', (request) => {
    if (request.url().includes('/imports')) sent.push(request.url());
  });
  await button(page, fileCopy.submit).click();
  await expect(page.getByRole('alert')).toHaveText(fileCopy.missing);
  await expect(fileField(page)).toBeFocused();

  // Refused as soon as it is chosen, and never sent.
  await fileField(page).setInputFiles(save('grande.csv', 'a'.repeat(10 * 1024 * 1024 + 1)));
  await expect(page.getByRole('alert')).toHaveText(problems.file_too_large);
  await button(page, fileCopy.submit).click();
  await expect(fileField(page)).toBeFocused();
  expect(sent).toEqual([]);

  for (const [name, content, problem] of [
    ['imagem.csv', IMAGE, problems.file_not_readable],
    ['vazio.csv', '', problems.file_not_readable],
    ['linhas.csv', 'a;b;c\n'.repeat(50_001), problems.file_too_large],
  ] as const) {
    await read(page, save(name, content));
    await expect(page.getByRole('alert')).toHaveText(problem);
    await expect(fileField(page)).toHaveAccessibleDescription(new RegExp(name.replace('.', '\\.')));
    await expect(step(page, copy.heading)).toHaveCount(0);
  }
  await inEveryLook(page, () => expect(page.getByRole('alert')).toBeVisible());
});

test('S-001/AC-8: columns with which nothing can be read import nothing', async ({ importing: page, save }) => {
  await read(page, save('extrato.csv', bankExport()));
  await select(page, copy.amount).selectOption('Tipo');
  await expect(reading(page).nth(1)).toContainText('Montante ilegível');
  await button(page, copy.submit).click();
  await expect(page.getByRole('alert')).toContainText(problems.no_readable_rows);
  await expect(select(page, copy.amount)).toHaveValue('Tipo');
  await page.getByRole('link', { name: messages.product.name }).click();
  await expect(page.getByRole('row', { name: /Conta à ordem CGD/ }).getByRole('cell').last()).toHaveText('0');
});

test('every step, light and dark, 1280 and 320 px, with a very long description @a11y', async ({ importing: page, save }) => {
  const long = `TRF ${'ABCDEFGHIJ'.repeat(30)} FIM`;
  const file = bankExport([['28', long, '-1234567.89'], ...MOVEMENTS], [['Saldo final', '', long, '', '', '']]);
  await fileField(page).setInputFiles(save('um-nome-de-ficheiro-muito-comprido-que-o-banco-escolheu-01-03-2026.csv', file));
  await inEveryLook(page, () => expect(step(page, fileCopy.heading)).toBeVisible());
  await button(page, fileCopy.submit).click();
  await inEveryLook(page, () => expect(step(page, copy.heading)).toBeVisible());
  await button(page, copy.submit).click();
  await inEveryLook(page, () => expect(step(page, resultCopy.heading)).toBeVisible());
});

test('the whole import with the keyboard only @a11y', async ({ importing: page, save }) => {
  const file = save('extrato.csv', bankExport());
  // From the start: the browser takes a moment to hand its dialog to the test.
  page.on('filechooser', (chooser) => void chooser.setFiles(file));
  /** Presses Tab until the element has the focus, which must be visible. */
  const tabTo = async (target: ReturnType<typeof button>) => {
    for (let presses = 0; presses < 12; presses += 1) {
      await page.keyboard.press('Tab');
      if (await target.evaluate((element) => element === document.activeElement)) {
        await expect(target).toBeInViewport();
        return;
      }
    }
    throw new Error('Not reached with the keyboard.');
  };
  await tabTo(fileField(page));
  // The input itself is invisible: the box around it shows the focus.
  expect(
    await fileField(page).evaluate((element) => getComputedStyle(element.parentElement!).outlineStyle),
  ).toBe('solid');
  await page.keyboard.press('Enter');
  await expect(fileField(page)).toHaveAccessibleDescription(/extrato\.csv/);
  await tabTo(button(page, fileCopy.submit));
  await page.keyboard.press('Enter');
  await expect(step(page, copy.heading)).toBeFocused();
  await tabTo(select(page, copy.date));
  await tabTo(page.getByRole('region', { name: copy.raw }));
  await tabTo(button(page, copy.submit));
  await expectAccessible(page);
  await page.keyboard.press('Enter');
  await expectResult(page, '3 movimentos importados.');
  await tabTo(page.getByRole('link', { name: resultCopy.accounts }));
  await page.keyboard.press('Enter');
  await expect(page.getByRole('heading', { level: 1, name: messages.accounts.title })).toBeVisible();
  await expect(page.getByRole('main')).toBeFocused();
});
