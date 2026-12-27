import AxeBuilder from '@axe-core/playwright';
import type { Page } from '@playwright/test';
import { expect } from './test';

export async function expectAccessible(page: Page) {
  // Halfway through its entrance a dialog is still faint, and slow machines are seen there.
  await page.emulateMedia({ reducedMotion: 'reduce' });
  // While something is read again the old rows are faded, for a moment.
  await expect(page.locator('main [aria-busy="true"]')).toHaveCount(0);
  // What is drawn to measure still has the size of the window before, for a moment,
  // and scrolls in the new one. If it goes on scrolling, the check below tells.
  await expect
    .poll(
      () =>
        page.evaluate(() =>
          [...document.querySelectorAll<HTMLElement>('.months__scroll:not([tabindex])')].some(
            ({ scrollWidth, clientWidth }) => scrollWidth > clientWidth,
          ),
        ),
      { message: 'a chart that scrolls and that the keyboard does not reach' },
    )
    .toBe(false);
  const { violations } = await new AxeBuilder({ page })
    // The same rules on the whole page, which has no frames: run at once in it, and
    // without listing every element that passed. That took most of the time.
    .setLegacyMode(true)
    .options({ resultTypes: ['violations'] })
    .withTags(['wcag2a', 'wcag2aa', 'wcag21a', 'wcag21aa', 'wcag22aa', 'best-practice'])
    .analyze();
  expect(violations.map(({ id, nodes }) => `${id} (${nodes.length})`)).toEqual([]);
}

/** The page has no sideways scroll at this width. */
export const expectToFit = (page: Page, width: number) =>
  // What is drawn to measure follows the window a moment later.
  expect.poll(() => page.evaluate(() => document.documentElement.scrollWidth)).toBeLessThanOrEqual(width);

/** Runs a check in both themes and in a wide and a narrow window. */
export async function inEveryLook(page: Page, check: (look: string) => Promise<void>) {
  for (const colorScheme of ['light', 'dark'] as const) {
    for (const width of [1280, 320]) {
      await page.emulateMedia({ colorScheme, reducedMotion: 'reduce' });
      await page.setViewportSize({ width, height: 720 });
      await check(`${colorScheme}-${width}`);
      await expectToFit(page, width);
      await expectAccessible(page);
    }
  }
}
