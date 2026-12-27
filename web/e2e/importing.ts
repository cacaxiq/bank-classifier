// What the tests of the import screen share: an account, files to choose and
// the parts of the screen.
import type { Locator, Page } from '@playwright/test';
import { messages } from '../src/messages';
import { readToken } from './harness.mjs';
import { filesFolder, type FilesFolder } from './statement.mjs';
import { expect, testOnFreshData } from './test';
import { pressTab } from './keyboard';

export { expect };

export const { file: fileCopy, columns: copy, result: resultCopy, problems } = messages.import;
type Account = { name: string; type: 'checking' | 'credit_card' };
type Fixtures = {
  /** Creates an account without the screen. */
  createAccount: (account: Account) => Promise<void>;
  /** Writes a file for the browser to choose; it goes away with the test. */
  save: FilesFolder['save'];
  /** The import screen, with one account created. */
  importing: Page;
};
export const test = testOnFreshData.extend<Fixtures>({
  save: async ({}, use) => {
    const files = filesFolder();
    await use(files.save);
    files.remove();
  },
  createAccount: async ({ page, application }, use) => {
    await use(async (account) => {
      const created = await page.request.post(`${application.origin}/api/accounts`, {
        headers: { Authorization: `Bearer ${readToken(application.folder)}`, Origin: application.origin },
        data: account,
      });
      expect(created.status()).toBe(201);
    });
  },
  importing: async ({ page, createAccount, startupAddress }, use) => {
    await createAccount({ name: 'Conta à ordem CGD', type: 'checking' });
    const complaints: string[] = [];
    page.on('pageerror', (error) => complaints.push(error.message));
    await page.goto(startupAddress);
    await page.getByRole('link', { name: messages.accounts.import }).click();
    await expect(page.getByRole('heading', { level: 1, name: 'Importar' })).toBeVisible();
    await use(page);
    expect(complaints).toEqual([]);
  },
});

export const step = (page: Page, name: string) => page.getByRole('heading', { level: 2, name });
export const fileField = (page: Page) => page.getByLabel(fileCopy.field);
export const button = (page: Page, name: string) => page.getByRole('button', { name, exact: true });
// Exact: "Categoria" is also how the name of each movement's list begins, and
// for a moment two screens can be in the page.
export const select = (page: Page, name: string) => page.getByRole('combobox', { name, exact: true });
export const reading = (page: Page) => page.getByRole('table', { name: copy.reading }).getByRole('row');

export async function read(page: Page, file: Parameters<Locator['setInputFiles']>[0]) {
  await fileField(page).setInputFiles(file);
  await button(page, fileCopy.submit).click();
}
export async function expectResult(page: Page, text: string) {
  await expect(step(page, resultCopy.heading)).toBeFocused();
  await expect(page.getByText(text)).toBeVisible();
}

/** Presses Tab until the element has the focus, which must be in sight. */
export async function tabTo(page: Page, target: Locator) {
  // On a slow machine the screen can still be reading: Tab would go past where it will be.
  await expect(target).toBeEnabled();
  for (let presses = 0; presses < 12; presses += 1) {
    await pressTab(page);
    if (await target.evaluate((element) => element === document.activeElement)) {
      await expect(target).toBeInViewport();
      return;
    }
  }
  throw new Error('Not reached with the keyboard.');
}
