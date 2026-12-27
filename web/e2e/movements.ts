// What the tests of "Movimentos" share: the parts of the screen, and a file
// imported from wherever she is.
import type { Page } from '@playwright/test';
import { messages } from '../src/messages';
import { button, copy as columnsCopy, expectResult, read, resultCopy } from './importing';
import { bankExport, inMemory } from './statement.mjs';
import { expect } from './test';

const { summary: summaryCopy, list: listCopy } = messages.transactions;
export const UNCATEGORIZED = 'Por categorizar';
export const LEISURE = 'Lazer e cultura';

/** Day of March 2026, description and amount. */
export type Row = readonly [day: string, description: string, amount: string];

export const rows = (page: Page) =>
  page.getByRole('table', { name: new RegExp(`^${listCopy.heading}`) }).locator('tbody').getByRole('row');
export const categoryOf = (page: Page, description: string) =>
  page.getByRole('combobox', { name: `Categoria de ${description}`, exact: true });
export const chosen = (page: Page, description: string) => categoryOf(page, description).locator('option:checked');
export const count = (page: Page, text: string) => page.getByText(text, { exact: true });
export const dialog = (page: Page) => page.getByRole('dialog', { name: 'Criar uma regra?' });
export const ruleText = (page: Page) => dialog(page).getByRole('textbox');
export const preview = (page: Page) => dialog(page).getByRole('status');
export const notice = (page: Page) => page.locator('.notice');
export const spendingOf = (page: Page, category: string) =>
  page
    .getByRole('table', { name: summaryCopy.spendingByCategory })
    .getByRole('row')
    .filter({ hasText: category })
    .getByRole('cell');

/** From wherever she is to the movements, with this file imported. */
export async function importAndShow(page: Page, name: string, movements: readonly Row[]) {
  await page.getByRole('link', { name: messages.navigation.entries.import, exact: true }).click();
  await read(page, inMemory(name, bankExport(movements)));
  await button(page, columnsCopy.submit).click();
  await expectResult(page, movements.length === 1 ? '1 movimento importado.' : `${movements.length} movimentos importados.`);
  await page.getByRole('link', { name: resultCopy.transactions }).click();
  await expect(rows(page).first()).toBeVisible();
}
export const wide = (page: Page) => page.setViewportSize({ width: 1280, height: 800 });
