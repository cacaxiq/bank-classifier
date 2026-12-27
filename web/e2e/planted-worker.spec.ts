import { messages } from '../src/messages';
import { newDataDir, readToken, removeDataDir, START_LIMIT_MS, startApplication } from './harness.mjs';
import { holdAddress, PLANTED, type Seen } from './planted-worker.mjs';
import { expect, test } from './test';

/** What the worker saw, without the icon that some browsers ask for by themselves when they like. */
const visits = (seen: readonly Seen[]) => seen.filter(({ url }) => new URL(url).pathname !== '/favicon.ico');

test('SP-002/TC-9: a worker planted on the address of an earlier start never sees the product', async ({
  page,
  context,
  allowedOrigins,
  browserName,
}) => {
  // It starts the program twice.
  test.setTimeout(30_000 + 2 * START_LIMIT_MS);
  const folder = newDataDir();
  const seen: Seen[] = [];
  const cleanUp: (() => unknown)[] = [() => removeDataDir(folder)];
  try {
    const first = await startApplication({ dataDir: folder });
    cleanUp.push(first.stop);
    const firstToken = readToken(folder);
    await first.stop();

    cleanUp.push(await holdAddress(first.origin, seen));
    allowedOrigins.add(first.origin);
    await page.goto(first.origin);
    if (!(await page.evaluate(() => 'serviceWorker' in navigator))) {
      console.warn(`NOT VERIFIED in ${browserName}: SP-002/TC-9, it has no service workers here`);
      test.skip(true, `${browserName} has no service workers under the harness`);
    }
    await page.evaluate(async () => {
      await navigator.serviceWorker.register('/worker.js');
      await navigator.serviceWorker.ready;
    });
    // Without this the rest would prove nothing: the worker does control the
    // pages of its address, and sees the token of whoever comes back there.
    await page.goto(`${first.origin}/again`);
    await expect(page.getByText(PLANTED)).toBeVisible();
    await page.evaluate(
      (token) => fetch('/api/session', { headers: { Authorization: `Bearer ${token}` } }),
      firstToken,
    );
    expect(visits(seen).map(({ url }) => new URL(url).pathname)).toEqual(['/again', '/api/session']);
    expect(visits(seen)[1]?.authorization).toBe(`Bearer ${firstToken}`);

    const second = await startApplication({ dataDir: folder });
    cleanUp.push(second.stop);
    const secondToken = readToken(folder);
    expect(second.origin).not.toBe(first.origin);
    expect(secondToken).not.toBe(firstToken);

    allowedOrigins.add(second.origin);
    const product = await context.newPage();
    await product.goto(`${second.origin}/#token=${secondToken}`);
    await expect(product.getByRole('heading', { level: 1, name: messages.firstRun.title })).toBeVisible();
    await expect(product.getByText(PLANTED)).toHaveCount(0);
    expect(
      await product.evaluate(async () => ({
        controlled: navigator.serviceWorker.controller !== null,
        registered: (await navigator.serviceWorker.getRegistrations()).length,
      })),
    ).toEqual({ controlled: false, registered: 0 });

    // The worker is still alive and reporting: the next thing it saw is this
    // visit to its own address, and nothing of the product in between.
    await page.goto(`${first.origin}/last`);
    await expect(page.getByText(PLANTED)).toBeVisible();
    expect(visits(seen).map(({ url }) => new URL(url).pathname)).toEqual(['/again', '/api/session', '/last']);
    expect(JSON.stringify(seen)).not.toContain(secondToken);
  } finally {
    for (const step of cleanUp.reverse()) {
      await step();
    }
  }
});
