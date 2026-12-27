import { afterEach, beforeEach, expect, test, vi } from 'vitest';
import { checkSession, deleteAccount, deleteAllData, getEvolution, importStatement, listAccounts, listMonths, listTransactions, onImportStored, onSessionLost } from './client';

const TOKEN = 'a1'.repeat(32);
const fetchMock = vi.fn<typeof fetch>();

beforeEach(() => {
  window.sessionStorage.clear();
  fetchMock.mockReset();
  vi.stubGlobal('fetch', fetchMock);
});

afterEach(() => {
  vi.unstubAllGlobals();
});

test('sends the token in the Authorization header, never in the address', async () => {
  window.sessionStorage.setItem('startup-token', TOKEN);
  fetchMock.mockResolvedValue(new Response(null, { status: 204 }));
  expect(await checkSession()).toBe('valid');
  expect(fetchMock).toHaveBeenCalledExactlyOnceWith('/api/session', {
    headers: { Authorization: `Bearer ${TOKEN}` },
  });
});

test('without a token the request carries no Authorization header', async () => {
  fetchMock.mockResolvedValue(new Response(null, { status: 401 }));
  expect(await checkSession()).toBe('refused');
  expect(fetchMock).toHaveBeenCalledExactlyOnceWith('/api/session', { headers: {} });
});

test('no answer, or one the application never gives, is "unreachable"', async () => {
  fetchMock.mockRejectedValueOnce(new TypeError('Failed to fetch'));
  expect(await checkSession()).toBe('unreachable');
  fetchMock.mockResolvedValueOnce(new Response(null, { status: 502 }));
  expect(await checkSession()).toBe('unreachable');
});

const problem = (status: number, code: string) =>
  new Response(JSON.stringify({ type: 'about:blank', title: '', status, code }), { status });
const askedAddresses = () => fetchMock.mock.calls.map(([address]) => address);

/** What the API answers to the accounts, and then to the question. */
function answering(accounts: () => Response, session: () => Response) {
  fetchMock.mockImplementation(async (address) => (address === '/api/session' ? session() : accounts()));
}
const noAnswer = (): Response => {
  throw new TypeError('Failed to fetch');
};

test.each([
  ['no answer', noAnswer],
  ['session_required', () => problem(401, 'session_required')],
  ['an answer that is not of the API', () => new Response('<html>', { status: 502 })],
])('SP-003/TC-5: %s, with the program there, is an unexpected error and the page stays', async (_what, answer) => {
  const lost = vi.fn();
  const stop = onSessionLost(lost);
  answering(answer, () => new Response(null, { status: 204 }));
  await expect(listAccounts()).rejects.toMatchObject({ code: 'unexpected_error' });
  expect(askedAddresses()).toEqual(['/api/accounts', '/api/session']);
  expect(lost).not.toHaveBeenCalled();
  stop();
});

test.each([
  ['refused', () => new Response(null, { status: 401 })],
  ['unreachable', noAnswer],
  ['unreachable', () => new Response('<html>', { status: 200 })],
])('SP-003/TC-5: requests that fail together ask once, and the loss is told once: %s', async (state, session) => {
  const lost = vi.fn();
  const stop = onSessionLost(lost);
  answering(noAnswer, session);
  const all = await Promise.allSettled([listAccounts(), listAccounts(), listAccounts()]);
  expect(all.map(({ status }) => status)).toEqual(['rejected', 'rejected', 'rejected']);
  expect(askedAddresses().filter((address) => address === '/api/session')).toHaveLength(1);
  expect(lost).toHaveBeenCalledExactlyOnceWith(state);

  // Another failure later is another question; nobody listens any more.
  stop();
  await expect(listAccounts()).rejects.toMatchObject({ code: 'unexpected_error' });
  expect(lost).toHaveBeenCalledTimes(1);
});

test('leaving the page gives up its requests: nobody is told that the application stopped, also who comes back', async () => {
  const lost = vi.fn();
  const stop = onSessionLost(lost);
  answering(noAnswer, noAnswer);
  // One is on its way when she leaves, and one fails after it.
  const onItsWay = listAccounts();
  window.dispatchEvent(new Event('beforeunload'));
  await expect(onItsWay).rejects.toMatchObject({ code: 'unexpected_error' });
  await expect(listAccounts()).rejects.toMatchObject({ code: 'unexpected_error' });
  expect(askedAddresses()).not.toContain('/api/session');
  expect(lost).not.toHaveBeenCalled();
  // Back on the page, a request that fails is a question again.
  window.dispatchEvent(new Event('pageshow'));
  await expect(listAccounts()).rejects.toMatchObject({ code: 'unexpected_error' });
  expect(lost).toHaveBeenCalledExactlyOnceWith('unreachable');
  stop();
});

test('a refusal with a code of its own asks nothing', async () => {
  answering(() => problem(422, 'validation_failed'), noAnswer);
  await expect(listAccounts()).rejects.toMatchObject({ code: 'validation_failed' });
  expect(askedAddresses()).toEqual(['/api/accounts']);
});

test('a page of the movements is asked for with its numbers in the address, and nothing else', async () => {
  fetchMock.mockResolvedValue(new Response('{}'));
  await listTransactions({ limit: 50, offset: 100 });
  expect(askedAddresses()).toEqual(['/api/transactions?limit=50&offset=100']);
});

test('SP-012 Behavior 7: the limits of a list travel by name; one that is not given does not', async () => {
  fetchMock.mockImplementation(async () => new Response('{}'));
  await listTransactions({ limit: 50, offset: 0, from: '2026-03', to: '2026-03', counted_as: 'spending', fixed_commitment: false, group_id: undefined });
  await getEvolution({ category_id: 'c' });
  await listMonths();
  expect(askedAddresses()).toEqual([
    '/api/transactions?limit=50&offset=0&from=2026-03&to=2026-03&counted_as=spending&fixed_commitment=false',
    '/api/reports/evolution?category_id=c',
    '/api/reports/months',
  ]);
});

test('SP-014: what deletes says so in the request, and an answer without a body is a success', async () => {
  fetchMock.mockImplementationOnce(async () => new Response(null, { status: 204 }));
  await expect(deleteAllData()).resolves.toBeUndefined();
  fetchMock.mockImplementationOnce(async () => new Response('{"removed_transactions":3}'));
  await expect(deleteAccount('a/b')).resolves.toEqual({ removed_transactions: 3 });
  expect(fetchMock.mock.calls.map(([address, options]) => [options!.method, address, options!.body])).toEqual([
    ['POST', '/api/data/deletion', '{"confirmed":true}'],
    ['DELETE', '/api/accounts/a%2Fb', undefined],
  ]);
  fetchMock.mockImplementationOnce(async () => problem(422, 'validation_failed'));
  await expect(deleteAllData()).rejects.toMatchObject({ code: 'validation_failed' });
});

test('SP-004 Behavior 10: an import that ends tells whoever listens; one refused does not', async () => {
  const ended = vi.fn();
  const stopListening = onImportStored(ended);
  const send = () =>
    importStatement(
      { accountId: '1', file: new File(['x'], 'extrato.csv') },
      { header_row: 1, date_column: 'a', description_column: 'b', amount_mode: 'signed', positive_is_spending: false },
      {},
    );
  fetchMock.mockImplementationOnce(async () => problem(422, 'no_readable_rows'));
  await expect(send()).rejects.toThrow('no_readable_rows');
  expect(ended).not.toHaveBeenCalled();
  fetchMock.mockImplementation(async () => new Response('{}', { status: 201 }));
  await send();
  expect(ended).toHaveBeenCalledTimes(1);
  stopListening();
  await send();
  expect(ended).toHaveBeenCalledTimes(1);
});
