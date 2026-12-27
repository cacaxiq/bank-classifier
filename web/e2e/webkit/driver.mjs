// A real WebKit on Linux, for what only Safari does: the engine of Safari, but
// not Safari. Playwright cannot drive this one, so what runs here is written
// with these few functions. How to install and run it: .develop/ux/design-system.md,
// "Trying it in WebKit".
import { spawn } from 'node:child_process';
import { fileURLToPath } from 'node:url';

export const sleep = (ms) => new Promise((resolve) => setTimeout(resolve, ms));

/** Asks until it is true, or says what it was waiting for. */
export async function until(what, ask, limit = 20_000) {
  for (const end = Date.now() + limit; Date.now() < end; await sleep(50)) {
    if (await ask()) return;
  }
  throw new Error(`Never happened: ${what}`);
}

/** Opens the window. `port`: of the driver, when two run at the same time. */
export async function openWebKit(port = 4457) {
  const driver = spawn('xvfb-run', ['-a', '-s', '-screen 0 1600x1200x24', 'WebKitWebDriver', `--port=${port}`], {
    stdio: 'ignore',
    detached: true,
  });
  const failed = new Promise((_, reject) =>
    driver.once('error', () => reject(new Error('xvfb-run is missing: see "Trying it in WebKit"'))),
  );
  const ask = async (method, path, body) => {
    const answer = await fetch(`http://127.0.0.1:${port}${path}`, { method, body: body && JSON.stringify(body) });
    const { value } = await answer.json();
    if (value?.error) throw new Error(`${value.error} ${value.message}`);
    return value;
  };
  const end = () => driver.pid && process.kill(-driver.pid, 'SIGTERM');
  let session;
  const options = { binary: fileURLToPath(new URL('./window.sh', import.meta.url)), args: [] };
  const start = until('the driver answers', async () => {
    session = await ask('POST', '/session', {
      capabilities: { alwaysMatch: { 'webkitgtk:browserOptions': options } },
    }).catch(() => undefined);
    return session;
  });
  await Promise.race([start, failed]).catch((error) => {
    end();
    throw error;
  });
  const path = `/session/${session.sessionId}`;
  return {
    version: session.capabilities.browserVersion,
    /** Runs `script` in the page, as the body of a function with `arguments`. */
    run: (script, ...args) => ask('POST', `${path}/execute/sync`, { script, args }),
    open: (url) => ask('POST', `${path}/url`, { url }),
    back: () => ask('POST', `${path}/back`, {}),
    async resize(width, height = 720) {
      await ask('POST', `${path}/window/rect`, { width, height });
      await until(`${width} px`, async () => (await this.run('return innerWidth')) === width);
      await this.drawn();
    },
    /** Until two more frames were drawn. */
    drawn: () =>
      ask('POST', `${path}/execute/async`, {
        script: 'const done = arguments[0]; requestAnimationFrame(() => requestAnimationFrame(() => done()))',
        args: [],
      }),
    async close() {
      // It does not always answer to this one.
      await Promise.race([ask('DELETE', path).catch(() => {}), sleep(2000)]);
      end();
    },
  };
}
