import { defineConfig, devices } from '@playwright/test';
import { selectedEngines } from '../e2e/harness.mjs';

const PORT = 5199;
const DEVICES = {
  chromium: devices['Desktop Chrome'],
  firefox: devices['Desktop Firefox'],
  webkit: devices['Desktop Safari'],
};

/** The base components in real browsers, on the gallery page, without the back end. */
export default defineConfig({
  testDir: '.',
  forbidOnly: true,
  retries: 0,
  // Every test has its own page and, when it changes data, its own program.
  fullyParallel: true,
  workers: '100%',
  reporter: 'list',
  outputDir: '../test-results/gallery',
  use: { baseURL: `http://127.0.0.1:${PORT}`, locale: 'pt-PT' },
  webServer: {
    command: `pnpm exec vite --host 127.0.0.1 --port ${PORT} --strictPort`,
    cwd: '..',
    url: `http://127.0.0.1:${PORT}/gallery/`,
  },
  projects: selectedEngines().map((name) => ({ name, use: DEVICES[name] })),
});
