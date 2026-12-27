import { defineConfig, devices } from '@playwright/test';
import { selectedEngines } from './e2e/harness.mjs';

const DEVICES = {
  chromium: devices['Desktop Chrome'],
  firefox: devices['Desktop Firefox'],
  webkit: devices['Desktop Safari'],
};

export default defineConfig({
  testDir: 'e2e',
  testMatch: '**/*.spec.ts',
  globalSetup: './e2e/global-setup.mjs',
  forbidOnly: true,
  retries: 0,
  // How long until it is a fault, not how fast it has to be: a test goes on as
  // soon as what it waits for is there. The machines that test the program for
  // Windows and Mac take up to six times longer than this one.
  timeout: 180_000,
  expect: { timeout: 20_000 },
  // Every test has its own page and, when it changes data, its own program.
  fullyParallel: true,
  workers: '100%',
  reporter: 'list',
  use: {
    locale: 'pt-PT',
    // A trace or a video would hold what the screens show, and the token.
    trace: 'off',
    video: 'off',
    screenshot: 'off',
  },
  projects: selectedEngines().map((name) => ({ name, use: DEVICES[name] })),
});
