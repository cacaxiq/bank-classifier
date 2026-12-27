// Starts the release executable for the end-to-end tests, never on the data
// of the person: a new temporary folder and a port other than the default.
import { spawn } from 'node:child_process';
import { existsSync, mkdtempSync, readFileSync, realpathSync, rmSync } from 'node:fs';
import { homedir, tmpdir } from 'node:os';
import path from 'node:path';
import { fileURLToPath } from 'node:url';

export const PORT = 18765;
export const ORIGIN = `http://127.0.0.1:${PORT}`;

const ALL_ENGINES = ['chromium', 'firefox', 'webkit'];
const EXECUTABLE = fileURLToPath(
  new URL(
    `../../backend/target/release/bank-classifier${process.platform === 'win32' ? '.exe' : ''}`,
    import.meta.url,
  ),
);

/**
 * The engines to run: all three, or those named in
 * BANK_CLASSIFIER_E2E_ENGINES (comma separated) on a computer that cannot
 * have them all. The run says which ones were left out.
 */
export function selectedEngines(env = process.env) {
  const wanted = env.BANK_CLASSIFIER_E2E_ENGINES;
  if (wanted === undefined) {
    return ALL_ENGINES;
  }
  const names = wanted.split(',').map((name) => name.trim());
  const unknown = names.filter((name) => !ALL_ENGINES.includes(name));
  if (unknown.length > 0) {
    throw new Error(`BANK_CLASSIFIER_E2E_ENGINES names no known engine: "${wanted}"`);
  }
  return ALL_ENGINES.filter((name) => names.includes(name));
}

/** The default per-user data folder, as the executable resolves it. */
export function defaultDataDir(env = process.env, platform = process.platform) {
  const set = (name) => (env[name]?.trim() ? env[name] : undefined);
  const home = set('HOME') ?? homedir();
  switch (platform) {
    case 'win32':
      return path.join(set('LOCALAPPDATA') ?? path.join(home, 'AppData', 'Local'), 'bank-classifier');
    case 'darwin':
      return path.join(home, 'Library', 'Application Support', 'bank-classifier');
    default:
      return path.join(set('XDG_DATA_HOME') ?? path.join(home, '.local', 'share'), 'bank-classifier');
  }
}

/** Follows links in the part of the path that exists. */
function resolved(folder) {
  const absolute = path.resolve(folder);
  if (existsSync(absolute)) {
    return realpathSync(absolute);
  }
  const parent = path.dirname(absolute);
  return parent === absolute ? absolute : path.join(resolved(parent), path.basename(absolute));
}

/** Refuses the default data folder and anything inside it. */
export function assertNotDefaultDataDir(folder, env = process.env) {
  const inside = path.relative(resolved(defaultDataDir(env)), resolved(folder));
  if (inside === '' || !(inside.startsWith('..') || path.isAbsolute(inside))) {
    throw new Error('The end-to-end tests refuse to run on the default data folder.');
  }
}

/** Reads the token the way the person's own programs can: from its file. */
export function readToken() {
  return readFileSync(path.join(process.env.BANK_CLASSIFIER_E2E_RUNNING_DIR, 'session.token'), 'utf8');
}

async function answers() {
  try {
    return (await fetch(`${ORIGIN}/api/health`)).ok;
  } catch {
    return false;
  }
}

/**
 * Starts the application and returns the function that stops it. The folder
 * is a new temporary one unless BANK_CLASSIFIER_E2E_DATA_DIR names another.
 */
export async function startApplication({ env = process.env, launch = spawn } = {}) {
  const given = env.BANK_CLASSIFIER_E2E_DATA_DIR;
  const folder = given ?? mkdtempSync(path.join(tmpdir(), 'bank-classifier-e2e-'));
  const removeFolder = () => {
    if (given === undefined) {
      rmSync(folder, { recursive: true, force: true });
    }
  };
  try {
    assertNotDefaultDataDir(folder, env);
    if (launch === spawn && !existsSync(EXECUTABLE)) {
      throw new Error(
        'The release executable is missing. Build it: pnpm --dir web build && ' +
          'cargo build --manifest-path backend/Cargo.toml --release',
      );
    }
    if (await answers()) {
      throw new Error(`Something already answers on port ${PORT}; the tests would run against it.`);
    }
  } catch (error) {
    removeFolder();
    throw error;
  }

  const child = launch(EXECUTABLE, [], {
    env: {
      ...env,
      BANK_CLASSIFIER_ADDRESS: '127.0.0.1',
      BANK_CLASSIFIER_PORT: String(PORT),
      BANK_CLASSIFIER_DATA_DIR: folder,
    },
    stdio: 'ignore',
  });
  const ended = new Promise((resolve) => child.once('exit', resolve));
  const stop = async () => {
    if (child.exitCode === null && child.signalCode === null) {
      child.kill('SIGINT');
      const timer = setTimeout(() => child.kill('SIGKILL'), 5000);
      await ended;
      clearTimeout(timer);
    }
    removeFolder();
  };

  for (let attempt = 0; attempt < 100; attempt += 1) {
    if (child.exitCode !== null) {
      break;
    }
    if (await answers()) {
      process.env.BANK_CLASSIFIER_E2E_RUNNING_DIR = folder;
      return stop;
    }
    await new Promise((resolve) => setTimeout(resolve, 100));
  }
  await stop();
  throw new Error('The application did not start.');
}
