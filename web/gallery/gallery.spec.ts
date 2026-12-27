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
  'transactions-corrected',
  'transactions-not-saved',
  'transactions-nothing-yet',
  'transactions-held-back',
  'transactions-filtered',
  'transactions-all-categorized',
  'rule',
  'rule-held-back',
  'rule-alone',
  'rule-short',
  'rule-long',
];
const DIALOGS = ['Abrir confirmação', 'Abrir confirmação ocupada', 'Abrir confirmação com erro', 'Abrir formulário'];

for (const theme of ['light', 'dark']) {
  for (const width of [1280, 320]) {
    test(`every component and composition, ${theme}, ${width} px`, async ({ page }) => {
      // Many views, each one scanned.
      test.setTimeout(180_000);
      await page.setViewportSize({ width, height: 720 });
      // Without this the scan can catch a dialog halfway through its entrance.
      await page.emulateMedia({ reducedMotion: 'reduce' });
      for (const view of VIEWS) {
        await test.step(view, async () => {
          await page.goto(`/gallery/?view=${view}&theme=${theme}`);
          // Behind an open dialog it is there, but not for a screen reader.
          await expect(page.locator('h1')).toBeVisible();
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

for (const theme of ['light', 'dark']) {
  test(`SP-015/TC-10: the strip of tiles of the first run, ${theme}`, async ({ page }) => {
    const measure = () =>
      page.locator('.welcome__tiles').evaluate((strip) => {
        const box = strip.getBoundingClientRect();
        const edge = parseFloat(getComputedStyle(strip).borderBottomWidth);
        const shown = [...strip.querySelectorAll('.azulejo')].filter((wall) => wall.getClientRects().length > 0);
        const tiles = shown
          .flatMap((wall) => [...wall.querySelectorAll('rect')])
          .map((tile) => tile.getBoundingClientRect());
        // A tile is drawn half a unit larger than its place, to close the seam.
        const place = tiles[0]!.width * (40 / 40.5);
        const columns = new Set(tiles.map(({ left }) => Math.round(left))).size;
        const rows = new Set(tiles.map(({ top }) => Math.round(top))).size;
        return {
          walls: shown.length,
          tile: place,
          width: box.width,
          height: box.height - edge,
          columns,
          rows,
          edge,
          top: Math.min(...tiles.map(({ top }) => top)) - box.top,
          left: Math.min(...tiles.map(({ left }) => left)) - box.left,
          hidden: shown.every((wall) => wall.getAttribute('aria-hidden') === 'true'),
        };
      });
    for (const width of [640, 768, 831]) {
      await page.setViewportSize({ width, height: 720 });
      await page.goto(`/gallery/?view=first-run&theme=${theme}`);
      await expect(page.getByRole('heading', { level: 1 })).toBeVisible();
      const strip = await measure();
      expect(strip.walls).toBe(1);
      expect(strip.hidden).toBe(true);
      expect(strip.tile).toBeLessThanOrEqual(56);
      expect(strip.tile).toBeGreaterThan(36);
      // The strip is exactly its tiles: none is cut, on any side.
      expect(Math.abs(strip.left)).toBeLessThan(0.5);
      expect(Math.abs(strip.top)).toBeLessThan(0.5);
      expect(Math.abs(strip.columns * strip.tile - strip.width)).toBeLessThan(1);
      expect(Math.abs(strip.rows * strip.tile - strip.height)).toBeLessThan(1);
      expect(strip.edge).toBeGreaterThanOrEqual(3);
      await expectAccessible(page);
    }
    // As before on both sides of it: the wall of 6 by 7, without an edge.
    for (const width of [639, 832]) {
      await page.setViewportSize({ width, height: 720 });
      await page.goto(`/gallery/?view=first-run&theme=${theme}`);
      await expect(page.getByRole('heading', { level: 1 })).toBeVisible();
      const wall = await measure();
      expect([wall.walls, wall.columns, wall.rows, wall.edge]).toEqual([1, 6, 7, 0]);
      if (width === 639) expect(wall.height).toBe(96);
    }
  });
}

test('SP-006: the proposal by keyboard: the text, the choice with the arrows, the two buttons', async ({ page }) => {
  await page.goto('/gallery/?view=rule');
  const field = page.getByRole('textbox', { name: /^Aplicar esta categoria/ });
  await expect(field).toBeFocused();
  // Shortening starts at the end.
  await page.keyboard.press('Backspace');
  await expect(field).toHaveValue('GINASIO INVENTAD');
  await page.keyboard.press('Tab');
  await expect(page.getByRole('radio', { name: 'Saídas' })).toBeFocused();
  await page.keyboard.press('ArrowRight');
  await expect(page.getByRole('radio', { name: 'Ambas' })).toBeChecked();
  await page.keyboard.press('Tab');
  await expect(page.getByRole('button', { name: 'Não criar regra' })).toBeFocused();
  await page.keyboard.press('Tab');
  await expect(page.getByRole('button', { name: 'Criar regra', exact: true })).toBeFocused();
});

test('SP-006: a message about a rule stays in sight down the list, and never covers it', async ({ page }) => {
  for (const width of [1280, 320]) {
    await page.setViewportSize({ width, height: 720 });
    await page.goto('/gallery/?view=transactions-held-back');
    const last = page.getByRole('combobox').last();
    await last.focus();
    const notice = page.locator('.notice');
    await expect(notice).toBeInViewport({ ratio: 0.9 });
    expect((await notice.boundingBox())!.height).toBeLessThanOrEqual(0.4 * 720 + 1);
    // Going back up, what takes the focus is not left under it.
    for (let times = 0; times < 12; times += 1) {
      await page.keyboard.press('Shift+Tab');
      const [select, message] = await Promise.all([page.locator(':focus').boundingBox(), notice.boundingBox()]);
      expect(select!.y).toBeGreaterThanOrEqual(message!.y + message!.height);
    }
  }
});

test('SP-006: whatever the proposal shows, "Criar regra" is in sight', async ({ page }) => {
  for (const view of ['rule', 'rule-held-back', 'rule-long']) {
    for (const size of [{ width: 1280, height: 720 }, { width: 320, height: 568 }]) {
      await page.setViewportSize(size);
      await page.goto(`/gallery/?view=${view}`);
      await expect(page.getByRole('button', { name: 'Criar regra', exact: true })).toBeInViewport({ ratio: 1 });
      await expect(page.getByRole('textbox')).toBeInViewport({ ratio: 1 });
    }
  }
});
