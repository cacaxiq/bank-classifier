import { cleanup, render, screen, waitFor } from '@testing-library/react';
import userEvent from '@testing-library/user-event';
import { afterEach, beforeEach, expect, test, vi } from 'vitest';
import { App } from './App';
import { messages } from './messages';

const TOKEN = 'a1'.repeat(32);
const fetchMock = vi.fn<typeof fetch>();

beforeEach(() => {
  window.sessionStorage.clear();
  window.history.replaceState(null, '', '/');
  fetchMock.mockReset();
  // The application accepts exactly one token.
  fetchMock.mockImplementation(async (address, options) => {
    const { Authorization } = (options?.headers ?? {}) as Record<string, string>;
    if (Authorization !== `Bearer ${TOKEN}`) {
      return new Response(null, { status: 401 });
    }
    return address === '/api/session' ? new Response(null, { status: 204 }) : new Response('[]');
  });
  vi.stubGlobal('fetch', fetchMock);
});

afterEach(() => {
  cleanup();
  vi.unstubAllGlobals();
});

const heading = (name: string) => screen.findByRole('heading', { level: 1, name });

test('SP-001/TC-7: opened from the start-up address, shows the home screen', async () => {
  window.history.replaceState(null, '', `/#token=${TOKEN}`);
  render(<App />);
  await heading(messages.firstRun.title);
  expect(window.location.hash).toBe('');
  await waitFor(() => expect(document.title).toBe(messages.product.name));
});

test('SP-001/TC-7: opened without a token, shows only how to open the application', async () => {
  render(<App />);
  await heading(messages.openFromStart.title);
  expect(screen.getByText(messages.openFromStart.hint)).toBeDefined();
  expect(screen.queryByRole('textbox')).toBeNull();
});

test('a token of an earlier start is refused', async () => {
  window.sessionStorage.setItem('startup-token', 'b2'.repeat(32));
  render(<App />);
  await heading(messages.openFromStart.title);
});

test('no answer shows that the application stopped', async () => {
  fetchMock.mockRejectedValue(new TypeError('Failed to fetch'));
  render(<App />);
  await heading(messages.notResponding.title);
});

test('the start-up address opened in the same tab is enough to continue', async () => {
  render(<App />);
  await heading(messages.openFromStart.title);
  window.location.hash = `token=${TOKEN}`;
  await heading(messages.firstRun.title);
  expect(window.location.hash).toBe('');
});

test('nothing is shown while the session is being checked', () => {
  fetchMock.mockReturnValue(new Promise(() => {}));
  render(<App />);
  expect(screen.getByRole('main').getAttribute('aria-busy')).toBe('true');
  expect(screen.queryByRole('heading')).toBeNull();
});

test.each([
  ['gives no answer', 'unreachable', messages.notResponding],
  ['has another token', 'refused', messages.openFromStart],
])('SP-003/TC-5: the program that %s replaces the page in use, and the focus goes to the heading', async (_what, state, copy) => {
  window.history.replaceState(null, '', `/#token=${TOKEN}`);
  render(<App />);
  await heading(messages.firstRun.title);
  await userEvent.type(screen.getByRole('textbox'), 'Conta');
  if (state === 'unreachable') {
    fetchMock.mockRejectedValue(new TypeError('Failed to fetch'));
  } else {
    fetchMock.mockImplementation(
      async () => new Response(JSON.stringify({ code: 'session_required' }), { status: 401 }),
    );
  }
  await userEvent.keyboard('{Enter}');
  const title = await heading(copy.title);
  expect(document.activeElement).toBe(title);
  // Nothing to retry, and never the generic message.
  expect(screen.queryByRole('button')).toBeNull();
  expect(screen.queryByRole('navigation')).toBeNull();
  expect(screen.queryByText(messages.errors.unexpected)).toBeNull();
});

test('a page opened after the program stopped has the focus on the heading and says what to do', async () => {
  fetchMock.mockRejectedValue(new TypeError('Failed to fetch'));
  render(<App />);
  const title = await heading(messages.notResponding.title);
  // The focus comes right after the screen, which on some machines is seen before it.
  await waitFor(() => expect(document.activeElement).toBe(title));
  expect(screen.getByText(messages.notResponding.openAgain)).toBeDefined();
  expect(screen.getByText(messages.notResponding.importing)).toBeDefined();
});

test('a choice kept in the address is there at once: the next letter typed in the list does not choose it again', async () => {
  const account = { id: 'cartao', name: 'Cartão', type: 'credit_card', has_mapping: false, transaction_count: 0 };
  fetchMock.mockImplementation(async (address) => {
    const path = String(address).split('?')[0];
    if (path === '/api/session') return new Response(null, { status: 204 });
    const answers: Record<string, unknown> = {
      '/api/accounts': [account],
      '/api/reports/months': { months: [] },
    };
    return new Response(JSON.stringify(answers[path!]));
  });
  window.history.replaceState(null, '', '/relatorio?account_id=outra');
  render(<App />);
  const select = await screen.findByRole<HTMLSelectElement>('combobox', { name: messages.transactions.account.label });
  // As the browser does it, and looked at right after: nothing waits for the screen to be drawn.
  const environment = globalThis as { IS_REACT_ACT_ENVIRONMENT?: boolean };
  environment.IS_REACT_ACT_ENVIRONMENT = false;
  try {
    select.value = 'cartao';
    select.dispatchEvent(new Event('change', { bubbles: true }));
    expect(select.value).toBe('cartao');
  } finally {
    environment.IS_REACT_ACT_ENVIRONMENT = true;
  }
  expect(window.location.search).toBe('?account_id=cartao');
});

/** A program with one account, until everything is deleted in another window. */
function aProgram() {
  let accounts = [{ id: 'c', name: 'Conta', type: 'checking', has_mapping: false, transaction_count: 60 }];
  const row = { id: 'm', account_id: 'c', account_name: 'Conta', import_id: 'i', movement_date: '2026-03-05', amount_cents: -100, direction: 'out', category_id: 'k', category_name: 'Compras', category_kind: 'spending', source: 'rule' };
  const notFound = () => new Response(JSON.stringify({ code: 'not_found' }), { status: 404 });
  fetchMock.mockImplementation(async (address, options) => {
    const { pathname } = new URL(String(address), 'http://127.0.0.1');
    if (pathname === '/api/session') return new Response(null, { status: 204 });
    if (options?.method === 'DELETE') return notFound();
    const some = accounts.length > 0;
    const answers: Record<string, unknown> = {
      '/api/accounts': accounts,
      '/api/categories': [{ id: 'k', name: 'Compras', kind: 'spending', fixed_commitment: false, is_system: false, transaction_count: 0, rule_count: 0 }],
      '/api/transactions': some
        ? { items: Array.from({ length: 50 }, (_, index) => ({ ...row, id: `m${index}`, description: `LOJA ${index}` })), total_count: 60, sum_cents: 0 }
        : { items: [], total_count: 0, sum_cents: 0 },
      '/api/imports': { items: some ? [{ id: 'i', account_id: 'c', account_name: 'Conta', file_name: 'a.csv', imported_at: '2026-03-05T10:00:00Z', added_count: 1, skipped_count: 0, rejected_count: 0, transaction_count: 1 }] : [], total_count: some ? 1 : 0 },
      '/api/reports/months': { months: [] },
    };
    return pathname in answers ? new Response(JSON.stringify(answers[pathname])) : notFound();
  });
  return () => (accounts = []);
}

test.each([
  ['turns a page', '/movimentos', messages.pages.next, undefined],
  ['deletes an import', '/historico', /^Eliminar a importação/, messages.history.deletion.submit],
])('everything was deleted in another window: she %s, and is at the first run', async (_what, path, first, second) => {
  HTMLDialogElement.prototype.showModal ??= function (this: HTMLDialogElement) {
    this.setAttribute('open', '');
  };
  HTMLDialogElement.prototype.close ??= function (this: HTMLDialogElement) {
    this.removeAttribute('open');
  };
  const emptied = aProgram();
  // The accounts are known here before they go.
  window.history.replaceState(null, '', '/contas');
  render(<App />);
  await screen.findByRole('rowheader', { name: 'Conta' });
  await userEvent.click(screen.getByRole('link', { name: path === '/historico' ? 'Histórico' : 'Movimentos' }));
  const button = await screen.findByRole('button', { name: first });
  emptied();
  await userEvent.click(button);
  if (second) await userEvent.click(await screen.findByRole('button', { name: second }));
  await heading(messages.firstRun.title);
  expect(window.location.pathname).toBe('/');
  expect(screen.queryByText(/LOJA|a\.csv/)).toBeNull();
});

test('the start itself, with movements of before in sight, becomes the first run', async () => {
  const emptied = aProgram();
  window.history.replaceState(null, '', '/');
  render(<App />);
  const next = await screen.findByRole('button', { name: messages.pages.next });
  emptied();
  await userEvent.click(next);
  await heading(messages.firstRun.title);
  await waitFor(() => expect(document.activeElement).toBe(screen.getByRole('main')));
});
