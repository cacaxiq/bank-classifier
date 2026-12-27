import { defineConfig, devices } from '@playwright/test';

/**
 * The journeys and the limits of the product, on the file that is delivered
 * (SP-022). It measures, so one test runs at a time, in one browser. A target
 * is never raised for a slower machine; the times here are only how long until
 * it is a fault.
 */
export default defineConfig({
  testDir: '.',
  testMatch: '*.spec.ts',
  forbidOnly: true,
  retries: 0,
  fullyParallel: false,
  workers: 1,
  timeout: 300_000,
  // The run on GitHub has this much for all of it.
  globalTimeout: 12 * 60_000,
  expect: { timeout: 30_000 },
  reporter: 'list',
  outputDir: '../test-results/measured',
  // A trace or a video would hold what the screens show, and the token.
  use: { ...devices['Desktop Chrome'], locale: 'pt-PT', trace: 'off', video: 'off', screenshot: 'off' },
});
