import type { Page } from '@playwright/test';
import { messages } from '../src/messages';
import { expectAccessible, expectToFit, inEveryLook } from './checks';
import { newDataDir, readToken, removeDataDir, startApplication } from './harness.mjs';
import { button, expectResult, read } from './importing';
import { bankExport, inMemory, MOVEMENTS } from './statement.mjs';
import { expect, test as testOnAnyData, testOnFreshData as test } from './test';
import { pressTab } from './keyboard';

const copy = messages.accounts.form;

const heading = (page: Page, name: string) => page.getByRole('heading', { level: 1, name, exact: true });
const nameField = (page: Page) => page.getByRole('textbox', { name: copy.name });

test('S-001/AC-1: the first start invites her to create an account, and then lists it @a11y', async ({
  page,
  startupAddress,
}) => {
  const complaints: string[] = [];
  page.on('console', (message) => {
    if (message.type() === 'error') complaints.push(message.text());
  });
  await page.goto(startupAddress);
  await expect(heading(page, 'Bem-vindo ao Classificador Bancário')).toBeVisible();
  await expect(nameField(page)).toHaveAccessibleDescription('por exemplo, "Conta à ordem CGD"');
  await expect(page.getByRole('radio', { name: 'Conta à ordem' })).toBeChecked();
  // The typefaces of the design system arrive under the product's own policy.
  expect(
    await page.evaluate(async () => {
      await document.fonts.ready;
      return [...document.fonts].filter(({ status }) => status === 'loaded').length;
    }),
  ).toBe(2);

  await nameField(page).fill('Conta à ordem CGD');
  await page.getByRole('button', { name: 'Criar conta' }).click();
  await expect(heading(page, 'Contas')).toBeVisible();
  await expect(page).toHaveTitle('Contas · Classificador Bancário');
  const row = page.getByRole('table', { name: 'Contas' }).getByRole('row').nth(1);
  await expect(row.getByRole('rowheader')).toHaveText('Conta à ordem CGD');
  await expect(row.getByRole('cell')).toHaveText(['Conta à ordem', '0', 'Não', messages.accounts.delete]);
  await expect(page.getByRole('main')).toBeFocused();
  await expectAccessible(page);

  // It was stored: a new load of the page shows it, not the first run.
  await page.reload();
  await expect(page.getByRole('rowheader', { name: 'Conta à ordem CGD' })).toBeVisible();
  expect(complaints).toEqual([]);
  // Nothing but the token is kept by the browser.
  expect(
    await page.evaluate(() => [Object.keys(sessionStorage), localStorage.length, document.cookie]),
  ).toEqual([['startup-token'], 0, '']);
});

test('the first account with the keyboard only, errors included @a11y', async ({ page, startupAddress }) => {
  await page.goto(startupAddress);
  await expect(nameField(page)).toBeVisible();
  for (const stop of [
    page.getByRole('link', { name: messages.shell.skip }),
    page.getByRole('link', { name: messages.product.name }),
    page.getByRole('link', { name: messages.navigation.entries.transactions }),
    page.getByRole('link', { name: messages.navigation.entries.import }),
    page.getByRole('link', { name: messages.navigation.entries.groups }),
    page.getByRole('link', { name: messages.navigation.entries.report }),
    page.getByRole('link', { name: messages.navigation.entries.evolution }),
    page.getByRole('link', { name: messages.navigation.entries.categories }),
    page.getByRole('link', { name: messages.navigation.entries.rules }),
    page.getByRole('link', { name: messages.navigation.entries.accounts }),
    page.getByRole('link', { name: messages.navigation.entries.history }),
    page.getByRole('link', { name: messages.navigation.entries.settings }),
    nameField(page),
    page.getByRole('radio', { name: 'Conta à ordem' }),
    page.getByRole('button', { name: copy.submit }),
  ]) {
    await pressTab(page);
    await expect(stop).toBeFocused();
    await expect(stop).toBeInViewport();
    // The box around a radio button shows the focus, and not the dot.
    expect(
      await stop.evaluate((element) => getComputedStyle(element.closest('.choice__option') ?? element).outlineStyle),
    ).toBe('solid');
  }
  await page.keyboard.press('Enter');
  await expect(page.getByRole('alert')).toHaveText(copy.nameMissing);
  await expect(nameField(page)).toBeFocused();
  await expect(nameField(page)).toHaveAccessibleDescription(new RegExp(`${copy.nameMissing}$`));
  await expectAccessible(page);

  await page.keyboard.type('n'.repeat(81));
  await page.keyboard.press('Enter');
  await expect(page.getByRole('alert')).toHaveText(copy.nameTooLong);
  await page.keyboard.press('Backspace');
  await page.keyboard.press('Enter');
  await expect(heading(page, messages.accounts.title)).toBeVisible();
  await expect(page.getByRole('rowheader')).toHaveText('n'.repeat(80));
  await page.setViewportSize({ width: 320, height: 640 });
  await expectToFit(page, 320);
});

test('SP-002/TC-4: a name taken meanwhile in another window is refused beside the field @a11y', async ({
  page,
  context,
  startupAddress,
}) => {
  const other = await context.newPage();
  await page.goto(startupAddress);
  await other.goto(startupAddress);
  await expect(nameField(page)).toBeVisible();
  await nameField(other).fill('Conta à ordem CGD');
  await nameField(other).press('Enter');
  await expect(heading(other, messages.accounts.title)).toBeVisible();

  await nameField(page).fill(' conta à ORDEM cgd ');
  await nameField(page).press('Enter');
  await expect(page.getByRole('alert')).toHaveText(copy.nameTaken);
  await expect(nameField(page)).toBeFocused();
  await nameField(page).fill('Poupança');
  await nameField(page).press('Enter');
  await expect(page.getByRole('rowheader')).toHaveText(['Conta à ordem CGD', 'Poupança']);
});

test('both screens, light and dark, 1280 and 320 px @a11y', async ({ page, application, startupAddress }) => {
  const everyLook = async (name: string) => {
    for (const colorScheme of ['light', 'dark'] as const) {
      for (const width of [1280, 320]) {
        await test.step(`${name}, ${colorScheme}, ${width} px`, async () => {
          await page.emulateMedia({ colorScheme, reducedMotion: 'reduce' });
          await page.setViewportSize({ width, height: 720 });
          await expect(heading(page, name)).toBeVisible();
          await expectToFit(page, width);
          await expectAccessible(page);
        });
      }
    }
  };
  await page.goto(startupAddress);
  await everyLook(messages.firstRun.title);
  const created = await page.request.post(`${application.origin}/api/accounts`, {
    headers: {
      Authorization: `Bearer ${readToken(application.folder)}`,
      Origin: application.origin,
    },
    data: { name: 'Cartão Millennium', type: 'credit_card' },
  });
  expect(created.status()).toBe(201);
  await page.reload();
  await everyLook(messages.accounts.title);
  await expect(page.getByRole('cell')).toHaveText([messages.accounts.types.credit_card, '0', 'Não', messages.accounts.delete]);
});

test('SP-015/TC-9: the start offers the import once, until there is a movement @a11y', async ({
  page,
  application,
  startupAddress,
}) => {
  const created = await page.request.post(`${application.origin}/api/accounts`, {
    headers: { Authorization: `Bearer ${readToken(application.folder)}`, Origin: application.origin },
    data: { name: 'Conta à ordem CGD', type: 'checking' },
  });
  expect(created.status()).toBe(201);
  await page.goto(startupAddress);
  const { noTransactions } = messages.accounts;
  const importFile = page.getByRole('main').getByRole('link', { name: messages.accounts.import });
  await inEveryLook(page, async () => {
    await expect(page.getByText(noTransactions.title)).toBeVisible();
    await expect(page.getByText(noTransactions.text)).toBeVisible();
    await expect(importFile).toHaveCount(1);
  });
  await importFile.click();
  await read(page, inMemory('extrato.csv', bankExport()));
  await button(page, messages.import.columns.submit).click();
  await expectResult(page, `${MOVEMENTS.length} movimentos importados.`);
  await page.getByRole('link', { name: messages.product.name }).click();
  await expect(heading(page, messages.transactions.title)).toBeVisible();
  await expect(page.getByText(noTransactions.title)).toHaveCount(0);
});

testOnAnyData('S-001/AC-1: the account is still there after closing the program and starting it again', async ({
  page,
  allowedOrigins,
}) => {
  const folder = newDataDir();
  const stops: (() => Promise<void>)[] = [];
  const open = async () => {
    const running = await startApplication({ dataDir: folder });
    stops.push(running.stop);
    allowedOrigins.add(running.origin);
    await page.goto(`${running.origin}/#token=${readToken(folder)}`);
    return running;
  };
  try {
    const first = await open();
    await nameField(page).fill('Conta à ordem CGD');
    await nameField(page).press('Enter');
    await expect(page.getByRole('rowheader')).toHaveText(['Conta à ordem CGD']);
    await first.stop();

    await open();
    await expect(heading(page, messages.accounts.title)).toBeVisible();
    await expect(page.getByRole('rowheader')).toHaveText(['Conta à ordem CGD']);
  } finally {
    for (const stop of stops) {
      await stop();
    }
    removeDataDir(folder);
  }
});
