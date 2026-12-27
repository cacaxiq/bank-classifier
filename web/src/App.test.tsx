import { cleanup, render, screen, waitFor } from '@testing-library/react';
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
