// @vitest-environment node
import { EventEmitter } from 'node:events';
import { existsSync, mkdtempSync, rmSync, writeFileSync } from 'node:fs';
import { createServer } from 'node:http';
import { tmpdir } from 'node:os';
import path from 'node:path';
import { afterEach, expect, test, vi } from 'vitest';
import {
  assertNotDefaultDataDir,
  defaultDataDir,
  programPath,
  selectedEngines,
  sharedApplication,
  startApplication,
} from './harness.mjs';

const env = { HOME: '/home/someone' };

test('SP-001/TC-8: pointed at the default data folder, the harness fails before starting', async () => {
  const launch = vi.fn();
  for (const folder of [
    defaultDataDir(env),
    `${defaultDataDir(env)}/`,
    `${defaultDataDir(env)}/inside`,
    `${path.dirname(defaultDataDir(env))}/../${path.basename(path.dirname(defaultDataDir(env)))}/bank-classifier`,
  ]) {
    await expect(
      startApplication({ env: { ...env, BANK_CLASSIFIER_E2E_DATA_DIR: folder }, launch }),
    ).rejects.toThrow(/default data folder/);
  }
  expect(launch).not.toHaveBeenCalled();
});

test('another folder is accepted', () => {
  expect(() => assertNotDefaultDataDir(path.join(tmpdir(), 'bank-classifier-e2e-1'), env)).not.toThrow();
  expect(() => assertNotDefaultDataDir(`${defaultDataDir(env)}-2`, env)).not.toThrow();
});

test('the default data folder follows the operating system, as in the executable', () => {
  expect(defaultDataDir(env, 'linux')).toBe('/home/someone/.local/share/bank-classifier');
  expect(defaultDataDir({ ...env, XDG_DATA_HOME: '/data' }, 'linux')).toBe('/data/bank-classifier');
  expect(defaultDataDir(env, 'darwin')).toBe('/home/someone/Library/Application Support/bank-classifier');
  expect(defaultDataDir({ LOCALAPPDATA: 'C:\\Users\\x\\AppData\\Local' }, 'win32')).toBe(
    'C:\\Users\\x\\AppData\\Local\\bank-classifier',
  );
});

test('the program is the one of this folder, or the file that is named', () => {
  const ofThisFolder = path.join('backend', 'target', 'release', 'bank-classifier');
  expect(programPath({}, 'linux').endsWith(ofThisFolder)).toBe(true);
  expect(programPath({}, 'win32').endsWith(`${ofThisFolder}.exe`)).toBe(true);
  const delivered = path.join(tmpdir(), 'Classificador-Bancario');
  expect(programPath({ BANK_CLASSIFIER_E2E_PROGRAM: delivered }, 'linux')).toBe(delivered);
});

test('all three engines run unless some are named', () => {
  expect(selectedEngines({})).toEqual(['chromium', 'firefox', 'webkit']);
  expect(selectedEngines({ BANK_CLASSIFIER_E2E_ENGINES: 'webkit, chromium' })).toEqual(['chromium', 'webkit']);
  expect(() => selectedEngines({ BANK_CLASSIFIER_E2E_ENGINES: 'opera' })).toThrow(/no known engine/);
  expect(() => selectedEngines({ BANK_CLASSIFIER_E2E_ENGINES: '' })).toThrow(/no known engine/);
});

const TOKEN = 'a1'.repeat(32);
const cleanUp = [];
afterEach(() => {
  while (cleanUp.length > 0) cleanUp.pop()();
});

/** Stands for the process: what it does once started, and how it ends. */
class FakeProcess extends EventEmitter {
  exitCode = null;
  signalCode = null;
  kill = vi.fn(() => this.end(0));
  end(code) {
    this.exitCode = code;
    this.emit('exit', code);
  }
}

/** Answers `GET /api/session` as the application does, for one token. */
async function answerSession() {
  const server = createServer((request, response) => {
    const known = request.url === '/api/session' && request.headers.authorization === `Bearer ${TOKEN}`;
    response.writeHead(known ? 204 : 401).end();
  });
  await new Promise((resolve) => server.listen(0, '127.0.0.1', resolve));
  cleanUp.push(() => {
    server.close();
    server.closeAllConnections();
  });
  return `http://127.0.0.1:${server.address().port}`;
}

test('passes no port and no address on, and finds the one the process wrote', async () => {
  const origin = await answerSession();
  const child = new FakeProcess();
  const launch = vi.fn((_file, _arguments, options) => {
    const folder = options.env.BANK_CLASSIFIER_DATA_DIR;
    // First what a start can show for a moment: an empty file, an old token.
    writeFileSync(path.join(folder, 'session.address'), '');
    writeFileSync(path.join(folder, 'session.token'), 'b2'.repeat(32));
    setTimeout(() => writeFileSync(path.join(folder, 'session.address'), origin), 50);
    setTimeout(() => writeFileSync(path.join(folder, 'session.token'), TOKEN), 250);
    return child;
  });
  const application = await startApplication({
    env: { ...env, BANK_CLASSIFIER_PORT: '8765', BANK_CLASSIFIER_ADDRESS: '::1' },
    launch,
  });
  const passed = launch.mock.calls[0][2].env;
  expect(passed).not.toHaveProperty('BANK_CLASSIFIER_PORT');
  expect(passed).not.toHaveProperty('BANK_CLASSIFIER_ADDRESS');
  expect(passed.BANK_CLASSIFIER_DATA_DIR).toBe(application.folder);
  expect(application.origin).toBe(origin);

  await application.stop();
  expect(child.kill).toHaveBeenCalledExactlyOnceWith('SIGINT');
  expect(existsSync(application.folder)).toBe(false);
});

test('fails at once when the process ends early, even if another instance answers there', async () => {
  const origin = await answerSession();
  const folder = mkdtempSync(path.join(tmpdir(), 'bank-classifier-e2e-'));
  cleanUp.push(() => rmSync(folder, { recursive: true, force: true }));
  writeFileSync(path.join(folder, 'session.address'), origin);
  writeFileSync(path.join(folder, 'session.token'), TOKEN);
  const child = new FakeProcess();
  const launch = vi.fn(() => {
    child.end(2);
    return child;
  });
  const started = Date.now();
  await expect(
    startApplication({ env: { ...env, BANK_CLASSIFIER_E2E_DATA_DIR: folder }, launch }),
  ).rejects.toThrow(/ended with code 2/);
  expect(Date.now() - started).toBeLessThan(2000);
  // A folder the caller gave is the caller's to remove.
  expect(existsSync(folder)).toBe(true);
});

test('the shared instance is handed over by the environment, or the tests stop', () => {
  expect(
    sharedApplication({ BANK_CLASSIFIER_E2E_ORIGIN: 'http://127.0.0.1:1', BANK_CLASSIFIER_E2E_RUNNING_DIR: '/tmp/a' }),
  ).toEqual({ origin: 'http://127.0.0.1:1', folder: '/tmp/a' });
  expect(() => sharedApplication({})).toThrow(/global set-up/);
});
