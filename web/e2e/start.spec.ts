import AxeBuilder from '@axe-core/playwright';
import type { Page } from '@playwright/test';
import { messages } from '../src/messages';
import { openingPage, readToken } from './harness.mjs';
import { expect, test } from './test';

async function expectAccessible(page: Page) {
  const { violations } = await new AxeBuilder({ page })
    .withTags(['wcag2a', 'wcag2aa', 'wcag21a', 'wcag21aa', 'wcag22aa', 'best-practice'])
    .analyze();
  const severe = violations.filter(({ impact }) => impact === 'serious' || impact === 'critical');
  expect(severe.map(({ id, nodes }) => `${id} (${nodes.length})`)).toEqual([]);
}

const heading = (page: Page, name: string) => page.getByRole('heading', { level: 1, name, exact: true });

test('SP-001/TC-7: the start-up address opens the home screen in pt-PT @a11y', async ({
  page,
  application,
  startupAddress,
}) => {
  const complaints: string[] = [];
  page.on('console', (message) => {
    if (message.type() === 'error') complaints.push(message.text());
  });
  page.on('pageerror', (error) => complaints.push(error.message));

  await page.goto(startupAddress);
  await expect(heading(page, messages.firstRun.title)).toBeVisible();
  await expect(page).toHaveTitle(messages.product.name);
  expect(await page.locator('html').getAttribute('lang')).toBe('pt-PT');
  expect(page.url()).toBe(`${application.origin}/`);
  await expectAccessible(page);

  // The tab keeps its session when the page is loaded again.
  await page.reload();
  await expect(heading(page, messages.firstRun.title)).toBeVisible();
  // Nothing was refused by the content security policy, nothing failed.
  expect(complaints).toEqual([]);
});

test('SP-001/TC-7: without the token only the "open from the start-up address" screen appears @a11y', async ({
  page,
}) => {
  await page.goto('/');
  await expect(heading(page, messages.openFromStart.title)).toBeVisible();
  await expect(page.getByText(messages.openFromStart.hint)).toBeVisible();
  await expect(page.getByRole('textbox')).toHaveCount(0);
  await expectAccessible(page);
});

test('the start-up address opened in the same tab continues to the home screen', async ({
  page,
  application,
  startupAddress,
}) => {
  await page.goto('/');
  await expect(heading(page, messages.openFromStart.title)).toBeVisible();
  await page.goto(startupAddress);
  await expect(heading(page, messages.firstRun.title)).toBeVisible();
  expect(page.url()).toBe(`${application.origin}/`);
});

test('no answer from the application shows that it stopped @a11y', async ({ page, startupAddress }) => {
  await page.route('**/api/session', (route) => route.abort());
  await page.goto(startupAddress);
  await expect(heading(page, messages.notResponding.title)).toBeVisible();
  await expectAccessible(page);
});

test('SP-001/TC-4: the API refuses a request without the token', async ({ request, application }) => {
  const without = await request.get('/api/session');
  expect(without.status()).toBe(401);
  expect(await without.json()).toMatchObject({ code: 'session_required' });
  const withToken = await request.get('/api/session', {
    headers: { Authorization: `Bearer ${readToken(application.folder)}` },
  });
  expect(withToken.status()).toBe(204);
});

test('SP-001/TC-7: a wrong or old token shows only how to open the application', async ({ page, application }) => {
  await page.goto(`/#token=${'0'.repeat(64)}`);
  await expect(heading(page, messages.openFromStart.title)).toBeVisible();
  await expect(page.getByRole('textbox')).toHaveCount(0);
  expect(page.url()).toBe(`${application.origin}/`);
});

test('every screen fits a width of 320 px without scrolling sideways @a11y', async ({
  page,
  startupAddress,
}) => {
  await page.setViewportSize({ width: 320, height: 640 });
  const expectToFit = async (name: string) => {
    await expect(heading(page, name)).toBeVisible();
    expect(await page.evaluate(() => document.documentElement.scrollWidth), name).toBeLessThanOrEqual(320);
  };
  await page.goto('/');
  await expectToFit(messages.openFromStart.title);
  await page.goto(startupAddress);
  await expectToFit(messages.firstRun.title);
  await page.route('**/api/session', (route) => route.abort());
  await page.reload();
  await expectToFit(messages.notResponding.title);
});

test('SP-017/TC-1: the page the program leaves in its folder, opened as a file, shows the product @a11y', async ({
  page,
  application,
  allowedOrigins,
}) => {
  const { address, content } = openingPage(application.folder);
  allowedOrigins.add(new URL('file:///').origin);
  await page.goto(address);
  await expect(heading(page, messages.firstRun.title)).toBeVisible();
  // With the token taken from the address.
  expect(page.url()).toBe(`${application.origin}/`);
  await page.reload();
  await expect(heading(page, messages.firstRun.title)).toBeVisible();

  // In a browser that does not go there by itself, the link does.
  expect(content).not.toMatch(/<script/i);
  await page.goto('about:blank');
  await page.setContent(content.replace(/<meta http-equiv="refresh"[^>]*>/, ''));
  await expectAccessible(page);
  await page.getByRole('link', { name: 'Abrir o Classificador Bancário' }).click();
  await expect(heading(page, messages.firstRun.title)).toBeVisible();
});
