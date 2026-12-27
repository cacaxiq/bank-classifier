// The checks the other tests rely on, shown to fail.
import { expectAccessible } from './checks';
import { expect, test } from './test';

test('the accessibility scan of the real program sees what is wrong @a11y', async ({ page, startupAddress }) => {
  await page.goto(startupAddress);
  await expect(page.getByRole('heading', { level: 1 })).toBeVisible();
  await expectAccessible(page);
  await page.evaluate(() => document.querySelector('main')!.append(document.createElement('input')));
  await expect(expectAccessible(page)).rejects.toThrow(/label \(1\)/);
});
