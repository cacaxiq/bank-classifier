import { afterEach, beforeEach, expect, test, vi } from 'vitest';
import { checkSession } from './client';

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
