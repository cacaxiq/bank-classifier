import { defineConfig, devices } from '@playwright/test';
import { ORIGIN, selectedEngines } from './e2e/harness.mjs';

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
  reporter: 'list',
  use: {
    baseURL: ORIGIN,
    locale: 'pt-PT',
    // A trace or a video would hold what the screens show, and the token.
    trace: 'off',
    video: 'off',
    screenshot: 'off',
  },
  projects: selectedEngines().map((name) => ({ name, use: DEVICES[name] })),
});
