import AxeBuilder from '@axe-core/playwright';
import { expect, test as base, type Page } from '@playwright/test';

/** Fails on any request to another origin and on any error in the page. */
const test = base.extend<{ clean: void }>({
  clean: [
    async ({ page, baseURL }, use) => {
      const problems: string[] = [];
      page.on('request', (request) => {
        const { origin, protocol } = new URL(request.url());
        if (protocol !== 'data:' && origin !== baseURL) problems.push(`request to ${origin}`);
      });
      page.on('console', (message) => {
        if (message.type() === 'error') problems.push(message.text());
      });
      page.on('pageerror', (error) => problems.push(error.message));
      await use();
      expect(problems).toEqual([]);
    },
    { auto: true },
  ],
});

async function expectAccessible(page: Page) {
  const { violations } = await new AxeBuilder({ page })
    .withTags(['wcag2a', 'wcag2aa', 'wcag21a', 'wcag21aa', 'wcag22aa', 'best-practice'])
    .analyze();
  expect(violations.map(({ id, nodes }) => `${id}: ${nodes.map(({ html }) => html).join(' ')}`)).toEqual([]);
}

const VIEWS = [
  'components',
  'first-run',
  'accounts',
  'import-file',
  'import-columns',
  'import-unknown',
  'import-money-in',
  'import-result',
  'import-nothing-new',
  'transactions',
  'transactions-year',
  'transactions-uncategorized',
  'transactions-empty',
  'transactions-loading',
  'transactions-failed',
];
const DIALOGS = ['Abrir confirmação', 'Abrir confirmação ocupada', 'Abrir confirmação com erro', 'Abrir formulário'];

for (const theme of ['light', 'dark']) {
  for (const width of [1280, 320]) {
    test(`every component and composition, ${theme}, ${width} px`, async ({ page }) => {
      // Many views, each one scanned.
      test.setTimeout(90_000);
      await page.setViewportSize({ width, height: 720 });
      // Without this the scan can catch a dialog halfway through its entrance.
      await page.emulateMedia({ reducedMotion: 'reduce' });
      for (const view of VIEWS) {
        await test.step(view, async () => {
          await page.goto(`/gallery/?view=${view}&theme=${theme}`);
          await expect(page.getByRole('heading', { level: 1 })).toBeVisible();
          expect(await page.evaluate(() => document.documentElement.scrollWidth)).toBeLessThanOrEqual(width);
          await expectAccessible(page);
        });
      }
      await page.goto(`/gallery/?theme=${theme}`);
      for (const name of DIALOGS) {
        await test.step(name, async () => {
          await page.getByRole('button', { name, exact: true }).click();
          const dialog = page.locator('dialog[open]');
          await expect(dialog).toBeVisible();
          expect(await dialog.evaluate((element) => element.scrollWidth <= element.clientWidth)).toBe(true);
          await expectAccessible(page);
          await page.reload();
        });
      }
    });
  }
}

test('a dialog holds the focus, closes with Escape and gives the focus back', async ({ page }) => {
  await page.goto('/gallery/');
  const opener = page.getByRole('button', { name: 'Abrir confirmação', exact: true });
  await opener.focus();
  await page.keyboard.press('Enter');
  const dialog = page.getByRole('alertdialog', { name: 'Eliminar esta importação?' });
  await expect(dialog.getByRole('button', { name: 'Cancelar' })).toBeFocused();
  await page.keyboard.press('Tab');
  await expect(dialog.getByRole('button', { name: 'Eliminar importação' })).toBeFocused();
  // Nothing behind the dialog can take the focus.
  await opener.evaluate((element: HTMLElement) => element.focus());
  await expect(opener).not.toBeFocused();
  await page.keyboard.press('Escape');
  await expect(dialog).toHaveCount(0);
  await expect(opener).toBeFocused();
});

test('first run with the keyboard only: order, visible focus, error', async ({ page }) => {
  await page.goto('/gallery/?view=first-run');
  const field = page.getByRole('textbox', { name: 'Nome da conta' });
  const submit = page.getByRole('button', { name: 'Criar conta' });
  const order = [
    page.getByRole('link', { name: 'Saltar para o conteúdo' }),
    page.getByRole('link', { name: 'Classificador Bancário' }),
    page.getByRole('link', { name: 'Movimentos' }),
    page.getByRole('link', { name: 'Importar' }),
    field,
    submit,
  ];
  for (const stop of order) {
    await page.keyboard.press('Tab');
    await expect(stop).toBeFocused();
    await expect(stop).toBeInViewport();
    expect(await stop.evaluate((element) => getComputedStyle(element).outlineStyle)).toBe('solid');
  }
  await page.keyboard.press('Enter');
  await expect(field).toBeFocused();
  await expect(field).toHaveAccessibleDescription(/Indique um nome para a conta\.$/);
});

test('in a narrow window the menu opens, and a table keeps its meaning', async ({ page }) => {
  await page.setViewportSize({ width: 320, height: 720 });
  await page.goto('/gallery/?view=transactions');
  const nav = page.getByRole('navigation', { name: 'Navegação principal' });
  await expect(nav).toBeHidden();
  await page.getByRole('button', { name: 'Menu' }).click();
  await expect(nav.getByRole('link')).toHaveCount(10);
  expect(await page.evaluate(() => document.documentElement.scrollWidth)).toBeLessThanOrEqual(320);
  await expectAccessible(page);
  const table = page.getByRole('table', { name: 'Movimentos' });
  await expect(table.getByRole('columnheader')).toHaveCount(4);
  await expect(table.getByRole('row')).toHaveCount(38);
});

test('the typefaces are the local ones', async ({ page }) => {
  await page.goto('/gallery/');
  await page.evaluate(() => document.fonts.ready);
  const loaded = await page.evaluate(() =>
    [...document.fonts].filter(({ status }) => status === 'loaded').map(({ family }) => family.replaceAll('"', '')),
  );
  expect(loaded.sort()).toEqual(['Bricolage Grotesque', 'Hanken Grotesk']);
});
