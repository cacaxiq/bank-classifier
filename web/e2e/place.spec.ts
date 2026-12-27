// Where she is on a page, when something changes: Safari does less than the
// others to keep it, so the product does it itself.
import type { Page, Route } from '@playwright/test';
import { navigation } from '../src/components/navigation';
import { messages } from '../src/messages';
import { askingDirectly, fillAccount } from './filling';
import { button, copy as columnsCopy, expect, fileCopy, read, select, test } from './importing';
import { importAndShow, notice, rows } from './movements';
import { bankExport, cardExport, inMemory } from './statement.mjs';
import { CARD, CHECKING, history, rowsOfFile } from './year';

const { categories, rules, transactions } = messages;
const MARCH = [['09', 'COMPRA 2222 CONTINENTE MATOSINHOS', '-45.10']] as const;

const goTo = async (page: Page, name: string) => {
  await page.getByRole('navigation').getByRole('link', { name, exact: true }).click();
  await expect(page.getByRole('heading', { level: 1, name, exact: true })).toBeVisible();
};
const placeOf = (page: Page) => page.evaluate(() => Math.round(window.scrollY));

test('a category that goes to another table is followed there, also when the browser does not scroll to the focus', async ({
  importing: page,
}) => {
  // Safari scrolls to it some time later, and not when the page changed meanwhile.
  await page.addInitScript(() => {
    const focus = HTMLElement.prototype.focus;
    HTMLElement.prototype.focus = function (this: HTMLElement) {
      focus.call(this, { preventScroll: true });
    };
  });
  await page.reload();
  await importAndShow(page, 'marco.csv', MARCH);
  await goTo(page, categories.title);
  const opener = button(page, 'Mudar o tipo da categoria «Supermercado»');
  const question = page.getByRole('dialog');
  for (const kind of ['Transferência interna', 'Despesa']) {
    await opener.click();
    await question.getByRole('radio', { name: kind }).check();
    await expect(question.getByRole('status')).toContainText('1 movimento');
    await button(page, categories.kindChange.submit).click();
    await expect(notice(page)).toContainText('Tipo alterado.');
    await expect(opener).toBeFocused();
    await expect(opener).toBeInViewport({ ratio: 1 });
  }
});

test('a new screen starts at its beginning, wherever she was in the one before', async ({ importing: page }) => {
  await page.setViewportSize({ width: 1280, height: 600 });
  await importAndShow(page, 'marco.csv', MARCH);
  await goTo(page, rules.title);
  await button(page, 'Alterar a regra «PLAYSTATION»').scrollIntoViewIfNeeded();
  expect(await placeOf(page)).toBeGreaterThan(3000);
  await goTo(page, categories.title);
  await expect(button(page, 'Mudar o tipo da categoria «Supermercado»')).toBeAttached();
  await expect.poll(() => placeOf(page)).toBe(0);
  await expect(page.getByRole('main')).toBeFocused();
  await page.evaluate(() => window.scrollTo(0, 800));
  await goTo(page, transactions.title);
  await expect.poll(() => placeOf(page)).toBe(0);
});

test('a window made narrower and wider again does not go back to the top of the page', async ({ importing: page }) => {
  await page.setViewportSize({ width: 1280, height: 720 });
  await goTo(page, rules.title);
  await button(page, 'Alterar a regra «PLAYSTATION»').scrollIntoViewIfNeeded();
  const start = await placeOf(page);
  expect(start).toBeGreaterThan(3000);
  for (const width of [1000, 320, 1280]) {
    await page.setViewportSize({ width, height: 720 });
    await expect.poll(() => page.evaluate(() => window.innerWidth)).toBe(width);
    // Two frames: the page has been drawn at its new width.
    await page.evaluate(() => new Promise((done) => requestAnimationFrame(() => requestAnimationFrame(done))));
    expect(await placeOf(page), `${width} px`).toBeGreaterThan(start / 2);
  }
});

test('an import refused for what another window did: the box to confirm is in sight, and not under "Importar"', async ({
  importing: page,
  application,
}) => {
  const ask = askingDirectly(page.request, application);
  const box = page.getByRole('checkbox', { name: messages.import.otherAccount.confirm });
  const submit = button(page, columnsCopy.submit);
  // Wherever the window ends: at some of these heights the box comes under the bar.
  for (const height of [500, 560, 620, 680, 720, 760, 800, 840, 900]) {
    // Movements that no account has yet, so that nothing is said when she reads them.
    const file = bankExport(
      Array.from({ length: 6 }, (_, index) => [String(index + 10), `COMPRA ${index} LOJA`, `-${height}.${10 + index}`] as const),
    );
    await page.setViewportSize({ width: 1280, height });
    await page.reload();
    await goTo(page, messages.navigation.entries.import);
    await select(page, fileCopy.account).selectOption('Conta à ordem CGD');
    await read(page, inMemory('ordem.csv', file));
    await expect(submit).toBeEnabled();
    await expect(box).toHaveCount(0);
    // The other window. Done for real, and not by changing the answer to the
    // first one: WebKit does not show an upload to the test, which would ask
    // again without the file.
    await fillAccount(ask, {
      name: `Outra conta ${height}`,
      type: 'checking',
      file,
      headerRow: 13,
      columns: ['Data lançamento', 'Descrição', 'Montante'],
      rows: 6,
    });
    await page.evaluate(() => window.scrollTo(0, 0));
    await submit.evaluate((element: HTMLElement) => element.focus({ preventScroll: true }));
    await page.keyboard.press('Enter');
    await expect(box).toBeFocused();
    const onTop = await box.evaluate((element) => {
      const { left, top, width, height: tall } = element.getBoundingClientRect();
      return element.closest('label, .checkbox')?.contains(document.elementFromPoint(left + width / 2, top + tall / 2));
    });
    expect(onTop, `${height} px`).toBe(true);
  }
});

/** The screens with something to go back to, wide and narrow. */
for (const width of [1280, 320]) {
  test(`going back keeps the place in every screen, also while its data is still on its way, ${width} px`, async ({
    page,
    application,
    startupAddress,
  }) => {
    const ask = askingDirectly(page.request, application);
    const [order, card] = [rowsOfFile(history(), CHECKING), rowsOfFile(history(), CARD)];
    const columns = (date: string) => [date, 'Descrição', 'Montante'] as const;
    await fillAccount(ask, { name: CHECKING, type: 'checking', file: bankExport(order), headerRow: 13, columns: columns('Data lançamento'), rows: order.length });
    await fillAccount(ask, { name: CARD, type: 'credit_card', file: cardExport(card), headerRow: 11, columns: columns('Data de lançamento'), rows: card.length });
    await page.setViewportSize({ width, height: 640 });
    await page.goto(startupAddress);
    await expect(rows(page).first()).toBeVisible();
    const whole = () => expect(page.locator('main').locator('[aria-busy="true"], .skeleton, .loading')).toHaveCount(0);
    let held: Route[] | undefined;
    await page.route('**/api/**', async (route) => {
      if (held && route.request().method() === 'GET') held.push(route);
      else await route.continue();
    });
    const open = async (label: string) => {
      // Pressed from where she is: the test would first bring the menu into sight,
      // at the top of the page, and that would be the place she leaves.
      await page
        .locator('nav')
        .getByRole('link', { name: label, exact: true, includeHidden: true })
        .evaluate((link: HTMLElement) => link.click());
      await expect(page.getByRole('heading', { level: 1 })).toContainText(label);
    };
    const entries = navigation.flatMap((group) => group.entries).filter(({ ready }) => ready);
    let kept = 0;
    for (const { label, path } of entries) {
      await test.step(label, async () => {
        const next = entries.find((one) => one.path !== path)!;
        await open(label);
        await whole();
        await page.evaluate(() => window.scrollTo(0, (document.documentElement.scrollHeight - innerHeight) * 0.8));
        await expect.poll(() => placeOf(page)).toBeGreaterThanOrEqual(0);
        const place = await placeOf(page);
        // One more frame: the browser tells of the scroll in it.
        await page.evaluate(() => new Promise((done) => requestAnimationFrame(() => requestAnimationFrame(done))));
        await open(next.label);
        await whole();
        expect(await placeOf(page)).toBe(0);

        // The answers come one at a time, and late.
        held = [];
        await page.goBack();
        await expect(page.getByRole('heading', { level: 1 })).toContainText(label);
        for (let quiet = 0; quiet < 3; ) {
          const one = held.shift();
          quiet = one ? 0 : quiet + 1;
          await one?.continue();
          await page.waitForTimeout(one ? 60 : 120);
        }
        held = undefined;
        await whole();
        await expect.poll(async () => Math.abs((await placeOf(page)) - place), label).toBeLessThanOrEqual(2);
        if (place > 200) kept += 1;
        // From here the place is hers.
        await page.mouse.move(width / 2, 300);
        await page.mouse.wheel(0, -100);
        // From a place kept to less than two pixels, as above.
        await expect.poll(async () => Math.abs((await placeOf(page)) - Math.max(0, place - 100))).toBeLessThanOrEqual(2);
      });
    }
    expect(kept).toBeGreaterThan(5);
  });
}

test('from a group back to the list: the same page, the same row, by the link and by the browser', async ({
  page,
  application,
  startupAddress,
}) => {
  // Places that are told apart by letters: numbers do not count in a name.
  const letters = 'ABCDEFGHIJKLMNOPQRSTUVWXYZ';
  const file = Array.from({ length: 70 }, (_, index) => [
    String((index % 28) + 1).padStart(2, '0'),
    `LOJA ${letters[index % 26]}${letters[Math.floor(index / 26)]}${letters[(index * 7) % 26]}INVENTADA`,
    `-${200 - index}.00`,
  ] as const);
  await fillAccount(askingDirectly(page.request, application), {
    name: CHECKING,
    type: 'checking',
    file: bankExport(file),
    headerRow: 13,
    columns: ['Data lançamento', 'Descrição', 'Montante'],
    rows: file.length,
  });
  for (const width of [1280, 320]) {
    await page.setViewportSize({ width, height: 640 });
    await page.goto(startupAddress);
    await expect(rows(page).first()).toBeVisible();
    await page.goto('/grupos?page=2');
    const row = page.getByRole('link', { name: file.at(-3)![1], exact: true });
    await row.scrollIntoViewIfNeeded();
    const place = await placeOf(page);
    expect(place).toBeGreaterThan(300);
    await row.click();
    await expect(page.getByRole('heading', { level: 1, name: file.at(-3)![1] })).toBeVisible();
    await expect.poll(() => placeOf(page)).toBe(0);
    await page.goBack();
    await expect(page).toHaveURL(/page=2$/);
    await expect(row).toBeInViewport({ ratio: 1 });
    await expect.poll(async () => Math.abs((await placeOf(page)) - place)).toBeLessThanOrEqual(2);
    await row.click();
    await page.getByRole('link', { name: messages.groups.detail.back }).click();
    await expect(page).toHaveURL(/page=2$/);
    await expect(row).toBeFocused();
    await expect(row).toBeInViewport({ ratio: 1 });
  }
});
