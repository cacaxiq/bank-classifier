// Starts the release executable for the end-to-end tests, never on the data
// of the person: a new temporary folder and a port chosen by the system.
import { spawn } from 'node:child_process';
import { existsSync, mkdtempSync, readFileSync, realpathSync, rmSync } from 'node:fs';
import { homedir, tmpdir } from 'node:os';
import path from 'node:path';
import { fileURLToPath, pathToFileURL } from 'node:url';

const ALL_ENGINES = ['chromium', 'firefox', 'webkit'];

/**
 * The program under test: the release one of this folder, or the file named
 * in BANK_CLASSIFIER_E2E_PROGRAM, for example the one that is delivered.
 */
export function programPath(env = process.env, platform = process.platform) {
  if (env.BANK_CLASSIFIER_E2E_PROGRAM) {
    return path.resolve(env.BANK_CLASSIFIER_E2E_PROGRAM);
  }
  const name = `bank-classifier${platform === 'win32' ? '.exe' : ''}`;
  return fileURLToPath(new URL(`../../backend/target/release/${name}`, import.meta.url));
}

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
  const { join } = platform === 'win32' ? path.win32 : path.posix;
  switch (platform) {
    case 'win32':
      return join(set('LOCALAPPDATA') ?? join(home, 'AppData', 'Local'), 'bank-classifier');
    case 'darwin':
      return join(home, 'Library', 'Application Support', 'bank-classifier');
    default:
      return join(set('XDG_DATA_HOME') ?? join(home, '.local', 'share'), 'bank-classifier');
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

/** A new, empty folder only its owner can use. */
export function newDataDir() {
  return mkdtempSync(path.join(tmpdir(), 'bank-classifier-e2e-'));
}

/**
 * On Windows a file can still be held for a moment after its program ended,
 * by the system or by an antivirus: it is tried again for about two seconds.
 */
export function removeDataDir(folder) {
  rmSync(folder, { recursive: true, force: true, maxRetries: 6, retryDelay: 100 });
}

/** Reads the token the way the person's own programs can: from its file. */
export function readToken(folder) {
  return readFileSync(path.join(folder, 'session.token'), 'utf8');
}

/** The page the program opens in the browser (SP-017): its address as a file, and what it has. */
export function openingPage(folder) {
  const file = path.join(folder, 'session.html');
  return { address: pathToFileURL(file).href, content: readFileSync(file, 'utf8') };
}

/** The instance started by the global set-up, for the tests that share it. */
export function sharedApplication(env = process.env) {
  const origin = env.BANK_CLASSIFIER_E2E_ORIGIN;
  const folder = env.BANK_CLASSIFIER_E2E_RUNNING_DIR;
  if (!origin || !folder) {
    throw new Error('No shared application: the global set-up did not run.');
  }
  return { origin, folder };
}

/**
 * The address of the instance running on this folder, or undefined while it
 * does not answer. Both files are read again at each attempt: right after the
 * start they can still be missing, empty or of an earlier process.
 */
async function answeringOrigin(folder) {
  try {
    const origin = readFileSync(path.join(folder, 'session.address'), 'utf8');
    const { status } = await fetch(`${origin}/api/session`, {
      headers: { Authorization: `Bearer ${readToken(folder)}` },
      signal: AbortSignal.timeout(1000),
    });
    return status === 204 ? origin : undefined;
  } catch {
    return undefined;
  }
}

/** `darwin`, `linux` or `win32`. */
export const SYSTEM = process.platform;

export const START_LIMIT_MS = 60_000;

/** The environment of the process: the system chooses its port and address. */
function environmentFor(folder, env) {
  const passed = { ...env, BANK_CLASSIFIER_DATA_DIR: folder };
  delete passed.BANK_CLASSIFIER_PORT;
  delete passed.BANK_CLASSIFIER_ADDRESS;
  return passed;
}

/**
 * Starts the application and returns its origin, its data folder and the
 * function that stops it. The folder is `dataDir`, or else the one named by
 * BANK_CLASSIFIER_E2E_DATA_DIR; with neither, or with `dataDir: null`, it is a
 * new temporary one, removed at the stop.
 */
export async function startApplication({
  env = process.env,
  launch = spawn,
  dataDir = env.BANK_CLASSIFIER_E2E_DATA_DIR ?? null,
} = {}) {
  const folder = dataDir ?? newDataDir();
  const program = programPath(env);
  const removeFolder = () => {
    if (dataDir === null) {
      removeDataDir(folder);
    }
  };
  try {
    assertNotDefaultDataDir(folder, env);
    if (launch === spawn && !existsSync(program)) {
      throw new Error(
        `The release executable is missing: ${program}. ` +
          'Build it: pnpm --dir web build && ' +
          'cargo build --manifest-path backend/Cargo.toml --release',
      );
    }
  } catch (error) {
    removeFolder();
    throw error;
  }

  const child = launch(program, [], { env: environmentFor(folder, env), stdio: 'ignore' });
  const hasEnded = () => child.exitCode !== null || child.signalCode !== null;
  const ended = new Promise((resolve) => child.once('exit', resolve));
  const stop = async () => {
    if (!hasEnded()) {
      child.kill('SIGINT');
      // Longer than the deadline the product gives itself (SP-002, 1b).
      const timer = setTimeout(() => child.kill('SIGKILL'), 10_000);
      await ended;
      clearTimeout(timer);
    }
    removeFolder();
  };

  // It ends as soon as it answers or stops. The limit is for a machine that
  // starts many at once under an antivirus, not a time the product may take.
  const deadline = Date.now() + START_LIMIT_MS;
  while (!hasEnded() && Date.now() < deadline) {
    const origin = await answeringOrigin(folder);
    // An answer after the end would be of another instance on this folder.
    if (origin !== undefined && !hasEnded()) {
      return { origin, folder, stop };
    }
    await new Promise((resolve) => setTimeout(resolve, 100));
  }
  const written = existsSync(path.join(folder, 'session.address')) ? 'its address is written' : 'it wrote no address';
  const reason = hasEnded()
    ? `it ended with code ${child.exitCode}`
    : `it did not answer in ${START_LIMIT_MS / 1000} seconds, and ${written}`;
  await stop();
  throw new Error(`The application did not start: ${reason}.`);
}
