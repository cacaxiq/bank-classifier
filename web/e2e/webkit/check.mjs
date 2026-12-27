// What was found, or feared, only in Safari, in a real WebKit:
//
//   node e2e/webkit/check.mjs          everything
//   node e2e/webkit/check.mjs place    going back, on the program (BANK_CLASSIFIER_E2E_PROGRAM)
//   node e2e/webkit/check.mjs screens  a window made narrower, on every screen of the program
//   node e2e/webkit/check.mjs narrow   a window made narrower, on every view of the gallery
import { spawn } from 'node:child_process';
import { readFileSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import { readToken, startApplication } from '../harness.mjs';
import { bankExport, cardExport } from '../statement.mjs';
import { CARD, CHECKING, history, rowsOfFile } from '../year.ts';
import { openWebKit, sleep, until } from './driver.mjs';

/** The screens of the product, from its own navigation. */
const navigation = [
  ...readFileSync(new URL('../../src/components/navigation.ts', import.meta.url), 'utf8').matchAll(
    /path: '([^']+)', label: entries\.(\w+),.*ready: true/g,
  ),
].map(([, path, label]) => ({ path, label }));

let failed = 0;
const tell = (isRight, what, details = '') => {
  if (!isRight) failed += 1;
  console.log(`${isRight ? 'PASS' : 'FAIL'}  ${what} ${details}`);
};

/** The program with a year of two accounts. */
async function filled() {
  const { origin, folder, stop } = await startApplication({ dataDir: null });
  const headers = { Authorization: `Bearer ${readToken(folder)}`, Origin: origin };
  const post = async (path, body, type) => {
    const answer = await fetch(`${origin}/api${path}`, { method: 'POST', headers: { ...headers, ...type }, body });
    if (!answer.ok) throw new Error(`${path}: ${answer.status}`);
    return answer.json();
  };
  for (const [name, type, write, header_row, date_column] of [
    [CHECKING, 'checking', bankExport, 13, 'Data lançamento'],
    [CARD, 'credit_card', cardExport, 11, 'Data de lançamento'],
  ]) {
    const { id } = await post('/accounts', JSON.stringify({ name, type }), { 'Content-Type': 'application/json' });
    const form = new FormData();
    form.append('account_id', id);
    form.append(
      'mapping',
      JSON.stringify({
        header_row,
        date_column,
        description_column: 'Descrição',
        amount_mode: 'signed',
        amount_column: 'Montante',
        positive_is_spending: type === 'credit_card',
      }),
    );
    form.append('file', new Blob([write(rowsOfFile(history(), name))]), 'extrato.csv');
    await post('/imports', form);
  }
  return { address: `${origin}/#token=${readToken(folder)}`, stop };
}

async function place(webkit) {
  const { address, stop } = await filled();
  const isWhole = () =>
    webkit.run(
      "return document.querySelector('main h1') !== null && !document.querySelector('main [aria-busy=\"true\"], main .skeleton, main .loading')",
    );
  const press = (path) => webkit.run('document.querySelector(`nav a[href="${arguments[0]}"]`).click()', path);
  const isAt = (path) => webkit.run('return location.pathname === arguments[0]', path);
  const top = () => webkit.run('return Math.round(scrollY)');
  try {
    await webkit.open(address);
    await until('the start', isWhole);
    // From here on every answer is late.
    await webkit.run('const now = fetch; window.fetch = async (...all) => { const answer = await now(...all); await new Promise((r) => setTimeout(r, 400)); return answer; }');
    for (const width of [1280, 320]) {
      await webkit.resize(width, 640);
      for (const { path, label } of navigation) {
        const other = navigation.find((one) => one.path !== path).path;
        await press(path);
        await until(label, async () => (await isAt(path)) && (await isWhole()));
        await sleep(600);
        await until(label, isWhole);
        await webkit.run('scrollTo(0, (document.documentElement.scrollHeight - innerHeight) * 0.8)');
        await webkit.drawn();
        const before = await top();
        await press(other);
        await until(other, async () => (await isAt(other)) && (await isWhole()));
        const start = await top();
        await webkit.back();
        await until(label, () => isAt(path));
        await sleep(1200);
        await until(label, isWhole);
        await webkit.drawn();
        const after = await top();
        tell(start === 0 && Math.abs(after - before) <= 2, `going back to ${label}, ${width} px:`, `${before} -> ${start} -> ${after}`);
      }
    }
  } finally {
    await stop();
  }
}

/** What reaches beyond the window and is not inside something that scrolls. */
const STICKS_OUT = `
  const room = document.documentElement.clientWidth;
  const cuts = (element) => {
    for (let up = element.parentElement; up && up !== document.body; up = up.parentElement) {
      if (getComputedStyle(up).overflowX !== 'visible') return true;
    }
    return false;
  };
  const out = [...document.querySelectorAll('body *')].filter((element) => {
    const { right, width } = element.getBoundingClientRect();
    return width > 0 && right > room + 0.5 && !element.closest('svg svg, .visually-hidden') && !cuts(element);
  });
  return { wide: document.documentElement.scrollWidth - room, out: out.map((one) => one.tagName + '.' + one.getAttribute('class')) };`;

/** Drawn wide and then made narrower, which is not the same as drawn narrow. */
async function tellNarrower(webkit, what) {
  await webkit.drawn();
  await webkit.resize(320);
  // What is drawn to measure follows the window a moment later.
  await sleep(150);
  const { wide, out } = await webkit.run(STICKS_OUT);
  tell(wide <= 0 && out.length === 0, `narrower: ${what}`, wide > 0 || out.length > 0 ? `${wide} px, ${out.slice(0, 5)}` : '');
}

/** The screens of the program, some of which are not in the gallery. */
async function screens(webkit) {
  const { address, stop } = await filled();
  const isWhole = () =>
    webkit.run(
      "return document.querySelector('main h1') !== null && !document.querySelector('main [aria-busy=\"true\"], main .skeleton, main .loading')",
    );
  const click = (selector) => webkit.run('document.querySelector(arguments[0]).click()', selector);
  try {
    await webkit.open(address);
    await until('the start', isWhole);
    for (const { path, label } of navigation) {
      await webkit.resize(1280);
      await click(`nav a[href="${path}"]`);
      await until(label, async () => (await webkit.run('return location.pathname')) === path && (await isWhole()));
      await tellNarrower(webkit, `the screen ${label}`);
    }
    await webkit.resize(1280);
    await click('nav a[href="/grupos"]');
    await until('the groups', () => webkit.run("return document.querySelector('main a[data-group]') !== null"));
    await click('main a[data-group]');
    await until('a group', async () => (await webkit.run('return location.pathname')) === '/grupos/grupo' && (await isWhole()));
    await tellNarrower(webkit, 'a group');
  } finally {
    await stop();
  }
}

async function narrow(webkit) {
  const web = fileURLToPath(new URL('../..', import.meta.url));
  const port = 5297;
  const vite = spawn('node_modules/.bin/vite', ['--host', '127.0.0.1', '--port', String(port), '--strictPort'], {
    cwd: web,
    stdio: 'ignore',
  });
  const gallery = `http://127.0.0.1:${port}/gallery/`;
  const listed = readFileSync(`${web}/gallery/gallery.spec.ts`, 'utf8').match(/const VIEWS = \[([\s\S]*?)\];/)[1];
  const views = [...listed.matchAll(/'([\w-]+)'/g)].map(([, view]) => view);
  try {
    await until('the gallery', () => fetch(gallery).then(({ ok }) => ok, () => false));
    for (const view of views) {
      await webkit.resize(1280);
      await webkit.open(`${gallery}?view=${view}&theme=light`);
      await until(view, () => webkit.run("return document.querySelector('h1') !== null"));
      await tellNarrower(webkit, view);
    }
  } finally {
    vite.kill();
  }
}

const CHECKS = { place, screens, narrow };
const asked = process.argv.slice(2);
const webkit = await openWebKit();
console.log(`WebKit ${webkit.version}`);
try {
  for (const [name, check] of Object.entries(CHECKS)) {
    if (asked.length === 0 || asked.includes(name)) await check(webkit);
  }
} finally {
  await webkit.close();
}
console.log(failed === 0 ? 'webkit: passed' : `webkit: ${failed} failed`);
process.exit(failed === 0 ? 0 : 1);
