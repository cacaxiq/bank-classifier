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
