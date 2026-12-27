import AxeBuilder from '@axe-core/playwright';
import { expect, test as base, type Page } from '@playwright/test';
import { pressTab } from '../e2e/keyboard';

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
    // The same rules on the whole page, which has no frames: run at once in it, and
    // without listing every element that passed. That took most of the time.
    .setLegacyMode(true)
    .options({ resultTypes: ['violations'] })
    .withTags(['wcag2a', 'wcag2aa', 'wcag21a', 'wcag21aa', 'wcag22aa', 'best-practice'])
    .analyze();
  expect(violations.map(({ id, nodes }) => `${id}: ${nodes.map(({ html }) => html).join(' ')}`)).toEqual([]);
}

const VIEWS = [
  'components',
  'first-run',
  'first-run-after-deletion',
  'settings',
  'settings-readable',
  'settings-loading',
  'settings-failed',
  'accounts',
  'accounts-start',
  'accounts-loading',
  'accounts-failed',
  'import-file',
  'import-columns',
  'import-unknown',
  'import-money-in',
  'import-remembered',
  'import-layout-changed',
  'import-other-date',
  'import-other-account',
  'import-other-account-remembered',
  'import-some-in-other-account',
  'import-sign',
  'import-like-checking',
  'import-card',
  'import-card-wrong-sign',
  'import-card-remembered',
  'import-failed-elsewhere',
  'import-two-columns',
  'import-two-columns-swapped',
  'import-two-columns-remembered',
  'import-left-out',
  'import-nothing-readable',
  'import-nothing-readable-remembered',
  'import-result',
  'import-nothing-new',
  'transactions',
  'transactions-card',
  'transactions-card-account',
  'transactions-empty-account',
  'transactions-year',
  'transactions-uncategorized',
  'transactions-empty',
  'transactions-loading',
  'transactions-failed',
  'transactions-corrected',
  'transactions-earlier-rule',
  'transactions-not-saved',
  'transactions-nothing-yet',
  'transactions-held-back',
  'transactions-filtered',
  'transactions-all-categorized',
  'transactions-behind-category',
  'transactions-behind-group',
  'transactions-group-gone',
  'transactions-any-card',
  'rule',
  'rule-held-back',
  'rule-alone',
  'rule-short',
  'rule-long',
  'rules',
  'rules-none-own',
  'rules-many',
  'rules-none',
  'rules-loading',
  'rules-failed',
  'categories',
  'categories-few',
  'categories-loading',
  'categories-failed',
  'history',
  'history-many',
  'history-none',
  'history-loading',
  'history-failed',
  'month-columns',
  'report-totals',
  'report',
  'report-halfway',
  'report-dwarfed',
  'report-one-month',
  'report-empty-month',
  'report-empty-account',
  'report-none',
  'report-loading',
  'report-failed',
  'evolution',
  'evolution-category',
  'evolution-halfway',
  'evolution-dwarfed',
  'evolution-unfinished',
  'evolution-unfinished-category',
  'evolution-halfway-category',
  'evolution-halfway-income',
  'evolution-two-cards',
  'evolution-replaced-card',
  'evolution-card-stopped',
  'evolution-card-stopped-category',
  'evolution-both-stopped',
  'report-card-stopped',
  'report-card-proven',
  'evolution-card-proven',
  'evolution-without-checking',
  'evolution-one-month',
  'evolution-two-months',
  'evolution-sixty',
  'evolution-empty-account',
  'evolution-none',
  'evolution-loading',
  'evolution-failed',
  'groups',
  'groups-month',
  'groups-range',
  'groups-in',
  'groups-empty',
  'groups-empty-account',
  'groups-none',
  'groups-loading',
  'groups-failed',
  'group',
  'group-mixed',
  'group-without-category',
  'group-long-name',
  'group-nothing',
  'group-gone',
  'group-loading',
  'group-failed',
];
/** By `confirm`: only the dialog, what follows it, or (null) a button that asks nothing. What opens on top of "Regras" and "Histórico", and what is said afterwards. */
const TASKS: readonly [view: string, opener: RegExp, confirm?: string | null][] = [
  ['accounts', /^Nova conta$/],
  ['accounts', /^Nova conta$/, 'Criar conta'],
  ['accounts-refused', /^Nova conta$/, 'Criar conta'],
  ['accounts', /^Eliminar conta «Cartão da empresa/],
  ['accounts', /^Eliminar conta «Conta da casa»$/, 'Eliminar conta'],
  ['accounts-refused', /^Eliminar conta «Conta da casa»$/, 'Eliminar conta'],
  ['transactions-undo', /^Anular regra$/, null],
  ['rules-held-back', /^Nova regra$/],
  ['rules-held-back', /^Alterar a regra «GINASIO INVENTADO»$/],
  ['rules-held-back', /^Alterar a regra «GINASIO INVENTADO»$/, 'Guardar regra'],
  ['rules-left', /^Alterar a regra «GINASIO INVENTADO»$/, 'Guardar regra'],
  ['rules-left', /^Eliminar a regra «GINASIO INVENTADO»$/, 'Eliminar regra'],
  ['categories', /^Nova categoria$/],
  ['categories', /^Mudar o nome da categoria «Explicações/, null],
  ['categories', /^Mudar o tipo da categoria «Habitação»$/],
  ['categories', /^Mudar o tipo da categoria «SemEspaços_/],
  ['categories', /^Eliminar a categoria «Supermercado»$/],
  ['categories', /^Eliminar a categoria «Pagamento do cartão/],
  ['categories', /^Eliminar a categoria «Explicações/, 'Eliminar categoria'],
  ['categories-refused', /^Eliminar a categoria «Seguros»$/, 'Eliminar categoria'],
  ['rules-refused', /^Alterar a regra «GINASIO INVENTADO»$/, 'Guardar regra'],
  ['rules', /^Alterar a regra «PAGAMENTO_SEM_QUEBRAS_/],
  ['rules', /^Eliminar a regra «PAGAMENTO_SEM_QUEBRAS_/],
  ['rules', /^Eliminar a regra «CONTINENTE»$/, 'Eliminar regra'],
  ['rules-refused', /^Eliminar a regra «CONTINENTE»$/, 'Eliminar regra'],
  ['history', /^Eliminar a importação do ficheiro «Movimentos_da_conta/],
  ['history', /^Eliminar a importação do ficheiro «um-só/, 'Eliminar importação'],
  ['history-refused', /^Eliminar a importação do ficheiro «um-só/, 'Eliminar importação'],
];
const DIALOGS = ['Abrir confirmação', 'Abrir confirmação ocupada', 'Abrir confirmação com erro', 'Abrir formulário'];

/** A category chosen for a whole group: the rule it asks for, what is said afterwards, and a refusal. */
const CHOICES: readonly [view: string, name: RegExp, end?: '.notice' | '.message--danger'][] = [
  ['groups-month', /^Escolher categoria para COMPRA OFICINA/],
  ['groups-month', /^Escolher categoria para COMPRA OFICINA/, '.notice'],
  ['groups-refused', /^Escolher categoria para COMPRA OFICINA/, '.message--danger'],
  ['group-without-category', /^Escolher categoria/, '.notice'],
  ['group-long-name', /^Escolher categoria/],
  ['group-taken-in-part', /^Escolher categoria/],
  ['group-taken-in-part', /^Escolher categoria/, '.notice'],
  ['groups-month', /^Escolher categoria para COMPRA LOJA AZUL$/, '.notice'],
];

/** Everything there is to look at, each one opened and scanned by itself. */
const LOOKS: readonly { name: string; open: (page: Page, theme: string) => Promise<void> }[] = [
  ...VIEWS.map((view) => ({
    name: view,
    open: async (page: Page, theme: string) => {
      await page.goto(`/gallery/?view=${view}&theme=${theme}`);
      // Behind an open dialog it is there, but not for a screen reader.
      await expect(page.locator('h1')).toBeVisible();
    },
  })),
  ...TASKS.map(([view, opener, confirm]) => ({
    name: `${view}: ${opener.source} ${confirm ?? ''}`,
    open: async (page: Page, theme: string) => {
      await page.goto(`/gallery/?view=${view}&theme=${theme}`);
      await page.getByRole('button', { name: opener }).click();
      if (confirm === null) {
        await expect(page.getByRole('button', { name: opener })).toHaveCount(0);
        return;
      }
      const dialog = page.locator('dialog[open]');
      await expect(dialog).toBeVisible();
      if (confirm) {
        const name = dialog.getByRole('textbox', { name: 'Nome da conta' });
        if ((await name.count()) > 0) await name.fill('Cartão novo');
        await dialog.getByRole('button', { name: confirm }).click();
        await expect(page.locator('.message').first()).toBeVisible();
      } else {
        expect(await dialog.evaluate((element) => element.scrollWidth <= element.clientWidth)).toBe(true);
      }
    },
  })),
  ...CHOICES.map(([view, name, end]) => ({
    name: `${view}: ${name.source} ${end ?? ''}`,
    open: async (page: Page, theme: string) => {
      await page.goto(`/gallery/?view=${view}&theme=${theme}`);
      await page.getByRole('combobox', { name }).selectOption({ label: 'Transportes e combustível' });
      const dialog = page.locator('dialog[open]');
      await expect(dialog.getByText(/^\d+ passam? para/)).toBeVisible();
      expect(await dialog.evaluate((element) => element.scrollWidth <= element.clientWidth)).toBe(true);
      if (end) {
        await dialog.getByRole('button', { name: 'Criar regra', exact: true }).click();
        await expect(page.locator(end)).toBeVisible();
      }
    },
  })),
  // The lines that can be the header, behind their question.
  ...['import-columns', 'import-two-columns'].map((view) => ({
    name: `${view}: header`,
    open: async (page: Page, theme: string) => {
      await page.goto(`/gallery/?view=${view}&theme=${theme}`);
      await page.getByRole('button', { name: 'O cabeçalho não está certo?', exact: true }).click();
      await expect(page.getByRole('group', { name: 'Linha de cabeçalho' })).toBeVisible();
    },
  })),
  ...DIALOGS.map((name) => ({
    name,
    open: async (page: Page, theme: string) => {
      await page.goto(`/gallery/?theme=${theme}`);
      await page.getByRole('button', { name, exact: true }).click();
      const dialog = page.locator('dialog[open]');
      await expect(dialog).toBeVisible();
      expect(await dialog.evaluate((element) => element.scrollWidth <= element.clientWidth)).toBe(true);
    },
  })),
];
/** In groups, so that they run at the same time; mixed, because some take much longer. */
const GROUPS = 6;

for (const theme of ['light', 'dark']) {
  for (const width of [1280, 320]) {
    for (let group = 0; group < GROUPS; group += 1) {
      test(`every component and composition, ${theme}, ${width} px, part ${group + 1} of ${GROUPS}`, async ({ page }) => {
        test.setTimeout(120_000);
        await page.setViewportSize({ width, height: 720 });
        // Without this the scan can catch a dialog halfway through its entrance.
        await page.emulateMedia({ reducedMotion: 'reduce' });
        for (const { name, open } of LOOKS.filter((_, index) => index % GROUPS === group)) {
          await test.step(name, async () => {
            await open(page, theme);
            expect(await page.evaluate(() => document.documentElement.scrollWidth)).toBeLessThanOrEqual(width);
            await expectAccessible(page);
          });
        }
      });
    }
  }
}

test('a dialog holds the focus, closes with Escape and gives the focus back', async ({ page }) => {
  await page.goto('/gallery/');
  const opener = page.getByRole('button', { name: 'Abrir confirmação', exact: true });
  await opener.focus();
  await page.keyboard.press('Enter');
  const dialog = page.getByRole('alertdialog', { name: 'Eliminar esta importação?' });
  await expect(dialog.getByRole('button', { name: 'Cancelar' })).toBeFocused();
  await pressTab(page);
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
    page.getByRole('link', { name: 'Grupos' }),
    page.getByRole('link', { name: 'Relatório' }),
    page.getByRole('link', { name: 'Evolução' }),
    page.getByRole('link', { name: 'Categorias' }),
    page.getByRole('link', { name: 'Regras' }),
    page.getByRole('link', { name: 'Contas' }),
    page.getByRole('link', { name: 'Histórico' }),
    page.getByRole('link', { name: 'Definições' }),
    field,
    page.getByRole('radio', { name: 'Conta à ordem' }),
    submit,
  ];
  // A key pressed before the screen is there goes nowhere.
  await expect(field).toBeVisible();
  for (const stop of order) {
    await pressTab(page);
    await expect(stop).toBeFocused();
    await expect(stop).toBeInViewport();
    // The box around a radio button shows the focus, and not the dot.
    expect(
      await stop.evaluate((element) => getComputedStyle(element.closest('.choice__option') ?? element).outlineStyle),
    ).toBe('solid');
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
  await expect(table.getByRole('columnheader')).toHaveCount(5);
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
  await pressTab(page);
  await expect(page.getByRole('radio', { name: 'Saídas' })).toBeFocused();
  await page.keyboard.press('ArrowRight');
  await expect(page.getByRole('radio', { name: 'Ambas' })).toBeChecked();
  await pressTab(page);
  await expect(page.getByRole('button', { name: 'Não criar regra' })).toBeFocused();
  await pressTab(page);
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
      await pressTab(page, 'back');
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

test('SP-010, SP-016: the button that takes away never has the focus first, and is in sight', async ({ page }) => {
  for (const [view, opener, confirm] of [
    ['rules', /^Eliminar a regra «PAGAMENTO_SEM_QUEBRAS_/, 'Eliminar regra'],
    ['history', /^Eliminar a importação do ficheiro «Movimentos_da_conta/, 'Eliminar importação'],
  ] as const) {
    for (const size of [{ width: 1280, height: 720 }, { width: 320, height: 568 }]) {
      await page.setViewportSize(size);
      await page.goto(`/gallery/?view=${view}`);
      const open = page.getByRole('button', { name: opener });
      await open.focus();
      const before = await open.boundingBox();
      await page.keyboard.press('Enter');
      const dialog = page.getByRole('alertdialog');
      await expect(dialog.getByRole('button', { name: 'Cancelar' })).toBeFocused();
      await expect(dialog.getByRole('button', { name: 'Cancelar' })).toBeInViewport({ ratio: 1 });
      await expect(dialog.getByRole('button', { name: confirm })).toBeInViewport({ ratio: 1 });
      // And what she is asked, from its first line.
      expect(await dialog.evaluate((element) => element.scrollTop)).toBe(0);
      // Enter once more changes nothing, and she is where she was.
      await page.keyboard.press('Enter');
      await expect(dialog).toHaveCount(0);
      await expect(open).toBeFocused();
      expect((await open.boundingBox())!.y).toBeCloseTo(before!.y, 0);
    }
  }
});

test('SP-010: far down a long list, changing and deleting keep the place', async ({ page }) => {
  await page.goto('/gallery/?view=rules-many');
  const change = (number: number) => page.getByRole('button', { name: `Alterar a regra «LOJA INVENTADA ${number}»` });
  await change(150).scrollIntoViewIfNeeded();
  await change(150).click();
  await page.getByRole('dialog').getByRole('button', { name: 'Guardar regra' }).click();
  await expect(page.locator('.notice')).toBeInViewport({ ratio: 0.9 });
  await expect(change(150)).toBeFocused();
  await expect(change(150)).toBeInViewport({ ratio: 1 });
  const place = (await change(150).boundingBox())!.y;
  await page.getByRole('button', { name: 'Eliminar a regra «LOJA INVENTADA 150»' }).click();
  await page.getByRole('alertdialog').getByRole('button', { name: 'Eliminar regra' }).click();
  await expect(change(150)).toHaveCount(0);
  await expect(page.getByRole('heading', { level: 2, name: 'Lista de regras' })).toBeFocused();
  expect(Math.abs((await change(151).boundingBox())!.y - place)).toBeLessThan(80);
  await pressTab(page);
  await expect(change(151)).toBeFocused();
});

test('the scan sees what is wrong: a field without a name, and a text too faint', async ({ page }) => {
  await page.goto('/gallery/?view=rules');
  await expect(page.locator('h1')).toBeVisible();
  await page.evaluate(() => {
    document.querySelector('main')!.append(document.createElement('input'));
    document.querySelector('h1')!.style.color = 'silver';
  });
  const failure = await expectAccessible(page).then(
    () => '',
    (error: Error) => error.message,
  );
  expect(failure).toContain('label: <input>');
  expect(failure).toContain('color-contrast: <h1');
});
