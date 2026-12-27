// @vitest-environment node
import { expect, test, vi } from 'vitest';
import { assertNotDefaultDataDir, defaultDataDir, selectedEngines, startApplication } from './harness.mjs';

const env = { HOME: '/home/someone' };

test('SP-001/TC-8: pointed at the default data folder, the harness fails before starting', async () => {
  const launch = vi.fn();
  for (const folder of [
    defaultDataDir(env),
    `${defaultDataDir(env)}/`,
    `${defaultDataDir(env)}/inside`,
    '/home/someone/.local/../.local/share/bank-classifier',
  ]) {
    await expect(
      startApplication({ env: { ...env, BANK_CLASSIFIER_E2E_DATA_DIR: folder }, launch }),
    ).rejects.toThrow(/default data folder/);
  }
  expect(launch).not.toHaveBeenCalled();
});

test('another folder is accepted', () => {
  expect(() => assertNotDefaultDataDir('/tmp/bank-classifier-e2e-1', env)).not.toThrow();
  expect(() => assertNotDefaultDataDir('/home/someone/.local/share/bank-classifier-2', env)).not.toThrow();
});

test('the default data folder follows the operating system, as in the executable', () => {
  expect(defaultDataDir(env, 'linux')).toBe('/home/someone/.local/share/bank-classifier');
  expect(defaultDataDir({ ...env, XDG_DATA_HOME: '/data' }, 'linux')).toBe('/data/bank-classifier');
  expect(defaultDataDir(env, 'darwin')).toBe('/home/someone/Library/Application Support/bank-classifier');
  expect(defaultDataDir({ LOCALAPPDATA: '/local' }, 'win32')).toBe('/local/bank-classifier');
});

test('all three engines run unless some are named', () => {
  expect(selectedEngines({})).toEqual(['chromium', 'firefox', 'webkit']);
  expect(selectedEngines({ BANK_CLASSIFIER_E2E_ENGINES: 'webkit, chromium' })).toEqual(['chromium', 'webkit']);
  expect(() => selectedEngines({ BANK_CLASSIFIER_E2E_ENGINES: 'opera' })).toThrow(/no known engine/);
  expect(() => selectedEngines({ BANK_CLASSIFIER_E2E_ENGINES: '' })).toThrow(/no known engine/);
});
