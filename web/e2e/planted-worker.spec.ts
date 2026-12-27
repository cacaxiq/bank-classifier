import { messages } from '../src/messages';
import { newDataDir, readToken, removeDataDir, startApplication } from './harness.mjs';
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
      const { active } = await navigator.serviceWorker.ready;
      // Ready is said while it is still taking over.
      await new Promise<void>((resolve) => {
        const look = () => active!.state === 'activated' && resolve();
        active!.addEventListener('statechange', look);
        look();
      });
    });
    // Without this the rest would prove nothing: the worker does control the
    // pages of its address, and sees the token of whoever comes back there.
    // In a tab of its own, and another one when that does not answer: once, on
    // a Mac, Firefox left the first one hanging for the whole time of the test.
    let there = page;
    await expect(async () => {
      there = await context.newPage();
      await there.goto(`${first.origin}/again`, { timeout: 15_000 });
      await expect(there.getByText(PLANTED)).toBeVisible({ timeout: 5_000 });
    }).toPass({ timeout: 100_000 });
    // Only what it sees from here on is the proof.
    expect(visits(seen).map(({ url }) => new URL(url).pathname)).toContain('/again');
    seen.length = 0;
    await there.evaluate(
      (token) => fetch('/api/session', { headers: { Authorization: `Bearer ${token}` } }),
      firstToken,
    );
    expect(visits(seen).map(({ url }) => new URL(url).pathname)).toEqual(['/api/session']);
    expect(visits(seen)[0]?.authorization).toBe(`Bearer ${firstToken}`);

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
    await there.goto(`${first.origin}/last`);
    await expect(there.getByText(PLANTED)).toBeVisible();
    expect(visits(seen).map(({ url }) => new URL(url).pathname)).toEqual(['/api/session', '/last']);
    expect(JSON.stringify(seen)).not.toContain(secondToken);
  } finally {
    for (const step of cleanUp.reverse()) {
      await step();
    }
  }
});
