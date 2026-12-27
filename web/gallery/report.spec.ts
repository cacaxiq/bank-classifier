import { expect, test, type Page } from '@playwright/test';
import { pressTab } from '../e2e/keyboard';

/** What is written in the drawing of the page, without what is out of sight in a frame that scrolls. */
const overlapping = (page: Page) =>
  page.evaluate(() =>
    [...document.querySelectorAll('.months__frame')].flatMap((frame) => {
      const texts = [...frame.querySelectorAll('text')].map((text) => ({
        said: text.textContent,
        box: text.getBoundingClientRect(),
      }));
      return texts.flatMap(({ said, box }, index) =>
        texts
          .slice(index + 1)
          .filter(
            ({ box: other }) =>
              box.left < other.right - 0.5 &&
              other.left < box.right - 0.5 &&
              box.top < other.bottom - 3 &&
              other.top < box.bottom - 3,
          )
          .map((other) => `${said} / ${other.said}`),
      );
    }),
  );

test('SP-013/TC-1: no label is over another and the page never scrolls sideways', async ({ page }) => {
  // Thirty-six pages.
  test.setTimeout(90_000);
  for (const width of [320, 375, 700, 1280]) {
    await page.setViewportSize({ width, height: 800 });
    for (const view of ['month-columns', 'evolution', 'evolution-two-months', 'evolution-halfway', 'evolution-two-cards', 'evolution-both-stopped', 'evolution-without-checking', 'evolution-unfinished', 'evolution-sixty', 'evolution-dwarfed']) {
      await page.goto(`/gallery/?view=${view}`);
      await expect(page.getByRole('img').first()).toBeVisible();
      expect(await overlapping(page), `${view}, ${width} px`).toEqual([]);
      expect(await page.evaluate(() => document.documentElement.scrollWidth)).toBeLessThanOrEqual(width);
    }
  }
});

test('with letters of twice the size the chart is still whole', async ({ page }) => {
  await page.setViewportSize({ width: 640, height: 800 });
  await page.goto('/gallery/?view=evolution');
  await page.addStyleTag({ content: 'html { font-size: 200% }' });
  await expect(page.getByRole('img')).toBeVisible();
  await page.setViewportSize({ width: 641, height: 800 });
  await expect.poll(() => overlapping(page)).toEqual([]);
  expect(await page.evaluate(() => document.documentElement.scrollWidth)).toBeLessThanOrEqual(641);
});

test('at 320 px a year fits; sixty months scroll in their frame, by keyboard too, from the most recent', async ({
  page,
}) => {
  await page.setViewportSize({ width: 320, height: 800 });
  await page.goto('/gallery/?view=evolution');
  await expect(page.getByRole('img')).toBeVisible();
  await expect(page.getByRole('region', { name: /^Gráfico/ })).toHaveCount(0);

  await page.goto('/gallery/?view=evolution-sixty');
  const frame = page.getByRole('region', { name: /^Gráfico/ });
  const left = () => frame.evaluate((element) => element.scrollLeft);
  await expect.poll(left).toBeGreaterThan(500);
  const latest = await left();
  await page.getByRole('combobox', { name: 'Categoria' }).focus();
  await pressTab(page);
  await expect(frame).toBeFocused();
  await page.keyboard.press('ArrowLeft');
  await expect.poll(left).toBeLessThan(latest);
});

test('the month under the pointer is written above, and nothing moves', async ({ page }) => {
  await page.goto('/gallery/?view=evolution');
  const chart = page.getByRole('img');
  const shown = page.locator('.months__shown');
  await expect(shown).toContainText('março de 2026');
  const before = (await chart.boundingBox())!;
  await page.mouse.move(before.x + 5, before.y + 100);
  await expect(shown).toContainText('abril de 2025');
  expect(await chart.boundingBox()).toEqual(before);
});

test('SP-012/TC-1: each bar is in a row with its name and its figure; all start at one line and share one scale', async ({
  page,
}) => {
  for (const width of [1280, 320]) {
    await page.setViewportSize({ width, height: 800 });
    await page.goto('/gallery/?view=report');
    await expect(page.getByRole('link', { name: 'Habitação' }).first()).toBeVisible();
    for (const name of ['Despesas por categoria', 'Onde gastou mais', 'Categorias que são compromissos fixos']) {
      const rows = await page
        .getByRole('table', { name })
        .locator('tbody tr')
        .evaluateAll((all) =>
          all.map((row) => {
            const track = row.querySelector('.totals__track')!.getBoundingClientRect();
            return { text: row.textContent, left: track.left, width: track.width };
          }),
        );
      expect(rows.length).toBeGreaterThan(2);
      for (const { text, left, width: room } of rows) {
        expect(text).toMatch(/\p{L}.*\d+,\d\d\s€/u);
        expect(left).toBeCloseTo(rows[0]!.left, 0);
        expect(room).toBeCloseTo(rows[0]!.width, 0);
      }
    }
  }
});

test('in the colours of the system, income is an outline and spending is full', async ({ page, browserName }) => {
  test.skip(browserName === 'webkit', 'it has no forced colours');
  await page.emulateMedia({ forcedColors: 'active' });
  await page.goto('/gallery/?view=evolution');
  const fill = (mark: string) =>
    page.locator(`.months__drawing .months__mark--${mark}`).first().evaluate((path) => {
      const { fill: inside, stroke } = getComputedStyle(path);
      return { inside, stroke };
    });
  const [income, spending] = [await fill('in'), await fill('out')];
  expect(income.stroke).toBe(spending.inside);
  expect(income.inside).not.toBe(spending.inside);
});
