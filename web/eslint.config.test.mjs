// @vitest-environment node
import { fileURLToPath } from 'node:url';
import { ESLint } from 'eslint';
import { expect, test } from 'vitest';

const eslint = new ESLint({ cwd: fileURLToPath(new URL('.', import.meta.url)) });

async function reports(code, filePath = 'src/screens/Example.tsx') {
  const [result] = await eslint.lintText(code, { filePath });
  const { messages } = result;
  expect(messages.filter(({ fatal }) => fatal), code).toEqual([]);
  return messages.map(({ ruleId }) => ruleId).filter((rule) => rule?.startsWith('no-restricted-'));
}

const component = (jsx) => `export const Example = (open: boolean, name: string) => ${jsx};`;

test.each([
  // The three snippets of the review of cycle 01.
  component("<p>{'Texto fixo'}</p>"),
  "export const load = () => window.fetch('/api/session');",
  "export const show = (e: Element, t: string) => e.insertAdjacentHTML('beforeend', t);",
  // Text written in a component.
  component('<p>Texto fixo</p>'),
  component('<p>{`Texto fixo`}</p>'),
  component('<p>{`Conta ${name}`}</p>'),
  component("<>{'Texto fixo'}</>"),
  component("<p>{open ? 'Fechar' : name}</p>"),
  component("<p>{open && 'Fechar'}</p>"),
  component("<p>{'Conta ' + name}</p>"),
  component('<img alt="Texto fixo" />'),
  component("<img alt={'Texto fixo'} />"),
  component('<button aria-label={`Fechar ${name}`} />'),
  // Requests outside the API client.
  "export const load = () => fetch('/api/session');",
  "export const load = () => globalThis.fetch('/api/session');",
  "export const load = () => window['fetch']('/api/session');",
  'export const load = () => { const { fetch } = window; return fetch; };',
  'export const load = () => new XMLHttpRequest();',
  'export const load = () => new window.XMLHttpRequest();',
  // Text turned into HTML.
  component('<p dangerouslySetInnerHTML={{ __html: name }} />'),
  component('<iframe srcDoc={name} />'),
  'export const props = (html: string) => ({ dangerouslySetInnerHTML: { __html: html } });',
  'export const show = (e: Element, t: string) => { e.innerHTML = t; };',
  "export const show = (e: Element, t: string) => { e['outerHTML'] += t; };",
  'export const show = (e: HTMLIFrameElement, t: string) => { e.srcdoc = t; };',
  'export const show = (t: string) => document.write(t);',
  'export const show = (t: string) => window.document.writeln(t);',
  "export const show = (t: string) => new DOMParser().parseFromString(t, 'text/html');",
  'export const show = (r: Range, t: string) => r.createContextualFragment(t);',
  // Anything the browser would keep.
  "export const keep = () => localStorage.setItem('a', 'b');",
  "export const keep = () => window.localStorage.setItem('a', 'b');",
  "export const keep = () => globalThis['localStorage'].setItem('a', 'b');",
  "export const keep = () => sessionStorage.setItem('a', 'b');",
  "export const keep = () => window.sessionStorage.setItem('a', 'b');",
  "export const keep = () => indexedDB.open('a');",
  "export const keep = () => window.indexedDB.open('a');",
  "export const keep = () => caches.open('a');",
  "export const keep = () => globalThis.caches.open('a');",
  "export const keep = () => { document.cookie = 'a=b'; };",
  'export const read = () => window.document.cookie;',
  "export const keep = () => navigator.serviceWorker.register('/a.js');",
  "export const keep = () => window.navigator.serviceWorker.register('/a.js');",
])('the linter refuses: %s', async (code) => {
  expect(await reports(code)).not.toEqual([]);
});

test.each([
  component('<p className={`a a--${name}`}>{name}</p>'),
  component('<p>{`${name} · ${name}`}</p>'),
  component('<img alt="" />'),
  component('<p>{open ? name : null}</p>'),
])('the linter accepts: %s', async (code) => {
  expect(await reports(code)).toEqual([]);
});

test('each exception holds only in its own file, and only for its own name', async () => {
  const request = "export const load = () => fetch('/api/session');";
  const store = "export const keep = () => window.sessionStorage.setItem('a', 'b');";
  const keep = "export const keep = () => window.localStorage.setItem('a', 'b');";
  expect(await reports(request, 'src/api/client.ts')).toEqual([]);
  expect(await reports(store, 'src/api/client.ts')).not.toEqual([]);
  expect(await reports(store, 'src/api/startup-token.ts')).toEqual([]);
  expect(await reports(request, 'src/api/startup-token.ts')).not.toEqual([]);
  for (const file of ['src/api/client.ts', 'src/api/startup-token.ts']) {
    expect(await reports(keep, file), file).not.toEqual([]);
  }
});
