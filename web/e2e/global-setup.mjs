import { existsSync } from 'node:fs';
import { chromium, firefox, webkit } from '@playwright/test';
import { selectedEngines, startApplication } from './harness.mjs';

const BROWSERS = { chromium, firefox, webkit };

export default async function globalSetup() {
  const engines = selectedEngines();
  const missing = engines.filter((name) => !existsSync(BROWSERS[name].executablePath()));
  if (missing.length > 0) {
    throw new Error(
      `Browser not installed: ${missing.join(', ')}. Install it (pnpm --dir web exec playwright install) ` +
        'or name the ones to run in BANK_CLASSIFIER_E2E_ENGINES; the criterion then stays unverified in the others.',
    );
  }
  const left = Object.keys(BROWSERS).filter((name) => !engines.includes(name));
  if (left.length > 0) {
    console.warn(`NOT RUN in: ${left.join(', ')} (left out by BANK_CLASSIFIER_E2E_ENGINES)`);
  }
  const { origin, folder, stop } = await startApplication();
  // The tests run in other processes, which inherit these.
  process.env.BANK_CLASSIFIER_E2E_ORIGIN = origin;
  process.env.BANK_CLASSIFIER_E2E_RUNNING_DIR = folder;
  return stop;
}
