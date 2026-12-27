import { test as base, expect } from '@playwright/test';
import { readToken, START_LIMIT_MS, sharedApplication, startApplication, type Application } from './harness.mjs';

type Fixtures = {
  /** The instance under test. */
  application: Application;
  /** The only addresses a page may reach. */
  allowedOrigins: Set<string>;
  outsideRequests: string[];
  startupAddress: string;
};

/**
 * The `test` of every end-to-end test. The network is blocked: a request to
 * anything but the application under test is aborted and fails the test.
 * All tests share one instance; one that changes data uses `testOnFreshData`.
 */
export const test = base.extend<Fixtures>({
  application: async ({}, use) => {
    await use(sharedApplication());
  },
  baseURL: async ({ application }, use) => {
    await use(application.origin);
  },
  allowedOrigins: async ({ application }, use) => {
    await use(new Set([application.origin]));
  },
  outsideRequests: [
    async ({ context, allowedOrigins }, use) => {
      const outside: string[] = [];
      await context.route(
        (address) => !allowedOrigins.has(address.origin),
        async (route) => {
          outside.push(new URL(route.request().url()).host);
          await route.abort();
        },
      );
      await context.routeWebSocket(/.*/, (socket) => {
        outside.push(new URL(socket.url()).host);
        void socket.close();
      });
      await use(outside);
      expect(outside, 'requests that would have left the loopback address').toEqual([]);
    },
    { auto: true },
  ],
  startupAddress: async ({ application }, use) => {
    await use(`${application.origin}/#token=${readToken(application.folder)}`);
  },
});

/** Each test has an instance of its own, on a new and empty data folder. */
export const testOnFreshData = test.extend({
  application: [
    async ({}, use) => {
      const { stop, ...application } = await startApplication({ dataDir: null });
      await use(application);
      await stop();
    },
    // A slow start is not taken from the time of the test.
    { scope: 'test', timeout: START_LIMIT_MS + 30_000 },
  ],
});

export { expect };
