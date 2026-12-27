import type { Page, Route } from '@playwright/test';
import { messages } from '../src/messages';
import { inEveryLook } from './checks';
import { newDataDir, readToken, removeDataDir, startApplication } from './harness.mjs';
import { bankExport, filesFolder } from './statement.mjs';
import { expect, test as base } from './test';

const { accounts, errors, notResponding } = messages;

/** An application on a folder of its own, which the test stops and starts. */
const test = base.extend<{ program: { start: () => Promise<{ address: string; stop: () => Promise<void> }> } }>({
  program: async ({ allowedOrigins }, use) => {
    const folder = newDataDir();
    const stops: (() => Promise<void>)[] = [];
    await use({
      start: async () => {
        const { origin, stop } = await startApplication({ dataDir: folder });
        stops.push(stop);
        allowedOrigins.add(origin);
        return { address: `${origin}/#token=${readToken(folder)}`, stop };
      },
    });
    for (const stop of stops) {
      await stop();
    }
    removeDataDir(folder);
  },
});

const heading = (page: Page, name: string) => page.getByRole('heading', { level: 1, name, exact: true });
const nameField = (page: Page) => page.getByRole('textbox', { name: accounts.form.name });

/** The whole page says that the application stopped, with nothing to retry. */
async function expectTheEnd(page: Page) {
  await expect(heading(page, notResponding.title)).toBeFocused();
  await expect(page.getByText(notResponding.openAgain)).toBeVisible();
  await expect(page.getByText(notResponding.importing)).toBeVisible();
  await expect(page.getByRole('button')).toHaveCount(0);
  await expect(page.getByRole('navigation')).toHaveCount(0);
  await expect(page.getByText(errors.unexpected)).toHaveCount(0);
}

test('SP-003/TC-5: first run open, the program stops and is started again @a11y', async ({
  page,
  context,
  program,
}) => {
  const first = await program.start();
  const other = await context.newPage();
  for (const tab of [page, other]) {
    await tab.goto(first.address);
    await nameField(tab).fill('Conta à ordem CGD');
  }
  await first.stop();
  await nameField(page).press('Enter');
  await expectTheEnd(page);
  await inEveryLook(page, () => expectTheEnd(page));

  // The tab that had not noticed: its program does not come back either.
  const second = await program.start();
  await nameField(other).press('Enter');
  await expectTheEnd(other);

  await page.goto(second.address);
  await nameField(page).fill('Conta à ordem CGD');
  await nameField(page).press('Enter');
  await expect(heading(page, accounts.title)).toBeVisible();
});

test('SP-003/TC-5: a request that fails while the program answers keeps the screen', async ({ page, program }) => {
  const { address } = await program.start();
  await page.goto(address);
  await nameField(page).fill('Conta à ordem CGD');
  await page.route('**/api/accounts', (route) => route.abort());
  await nameField(page).press('Enter');
  await expect(page.getByRole('alert')).toContainText(errors.unexpected);
  await expect(nameField(page)).toHaveValue('Conta à ordem CGD');
  await page.unroute('**/api/accounts');
  await nameField(page).press('Enter');
  await expect(heading(page, accounts.title)).toBeVisible();
});

test('SP-003/TC-5: home screen and step 2 of an import open, the program stops', async ({
  page,
  context,
  program,
}) => {
  const { file, columns } = messages.import;
  const first = await program.start();
  await page.goto(first.address);
  await nameField(page).fill('Conta à ordem CGD');
  await nameField(page).press('Enter');
  await expect(heading(page, accounts.title)).toBeVisible();

  const importing = await context.newPage();
  await importing.goto(first.address);
  await importing.getByRole('link', { name: accounts.import }).click();
  const files = filesFolder();
  await importing.getByLabel(file.field).setInputFiles(files.save('extrato.csv', bankExport()));
  await importing.getByRole('button', { name: file.submit }).click();
  await expect(importing.getByRole('table', { name: columns.reading })).toBeVisible();
  files.remove();

  await first.stop();
  await importing.getByRole('button', { name: columns.submit, exact: true }).click();
  await expectTheEnd(importing);
  const second = await program.start();
  await page.getByRole('link', { name: accounts.import }).click();
  await expectTheEnd(page);

  await page.goto(second.address);
  await expect(page.getByRole('row', { name: /Conta à ordem CGD/ }).getByRole('cell').nth(1)).toHaveText('0');
});

test('leaving a page whose requests are on their way is not a program that stopped', async ({
  page,
  program,
  browserName,
}) => {
  const { address } = await program.start();
  const { origin } = new URL(address);
  // Safari complains of a request made while the page goes away.
  const complaints: string[] = [];
  // Not of the request that this test makes up while the page goes away.
  page.on('pageerror', (error) => error.message.includes('/test/') || complaints.push(error.message));
  await page.goto(address);
  await nameField(page).fill('Conta à ordem CGD');
  await nameField(page).press('Enter');
  await expect(heading(page, accounts.title)).toBeVisible();

  // On their way: a request of the product, one of this test and the next page.
  // The one that leaves is still there until the next one comes.
  const held = new Map<string, Route>();
  const hold = (route: Route) => void held.set(new URL(route.request().url()).pathname, route);
  await page.route('**/api/categories', hold);
  await page.getByRole('navigation').getByRole('link', { name: messages.navigation.entries.transactions }).click();
  await expect.poll(() => held.has('/api/categories')).toBe(true);
  await page.route(`${origin}/test/*`, hold);
  await page.evaluate(() => void fetch('/test/held').catch(() => fetch('/test/heard')).catch(() => {}));
  await expect.poll(() => held.has('/test/held')).toBe(true);
  await page.route(`${origin}/contas`, hold);
  const questions: string[] = [];
  page.on('request', (request) => {
    if (new URL(request.url()).pathname === '/api/session') questions.push(request.url());
  });
  const arrived = page.goto(`${origin}/contas`);
  await expect.poll(() => held.has('/contas')).toBe(true);
  if (browserName === 'chromium') {
    // Firefox and Safari give the requests up by themselves. Here they fail one
    // after the other: once the page answers to the second, it has to the first.
    await held.get('/api/categories')!.abort();
    await held.get('/test/held')!.abort();
    await expect.poll(() => held.has('/test/heard')).toBe(true);
  }
  await held.get('/contas')!.continue();
  await arrived;
  await expect(heading(page, accounts.title)).toBeVisible();
  // The one of the new page, when it opens. The one that left asked nothing.
  expect(questions).toHaveLength(1);
  expect(complaints).toEqual([]);
});
