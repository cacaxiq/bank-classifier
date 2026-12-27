// Where she is on a page, when something changes: Safari does less than the
// others to keep it, so the product does it itself.
import type { Page } from '@playwright/test';
import { messages } from '../src/messages';
import { button, expect, test } from './importing';
import { importAndShow, notice } from './movements';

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
