import { test as base, expect } from '@playwright/test';
import { ORIGIN, readToken } from './harness.mjs';

/**
 * The `test` of every end-to-end test. The network is blocked: a request to
 * anything but the application under test is aborted and fails the test.
 */
export const test = base.extend<{ outsideRequests: string[]; startupAddress: string }>({
  outsideRequests: [
    async ({ context }, use) => {
      const outside: string[] = [];
      await context.route(
        (address) => address.origin !== ORIGIN,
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
  startupAddress: async ({}, use) => {
    await use(`${ORIGIN}/#token=${readToken()}`);
  },
});

export { expect };
