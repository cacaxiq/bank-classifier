import { beforeEach, expect, test } from 'vitest';
import { storedToken, takeTokenFromAddress } from './startup-token';

const TOKEN = 'a1'.repeat(32);

beforeEach(() => {
  window.sessionStorage.clear();
  window.history.replaceState(null, '', '/');
});

test('the token moves from the address to the session storage', () => {
  window.history.replaceState({ kept: true }, '', `/ecra?mes=2026-01#token=${TOKEN}`);
  const entries = window.history.length;
  takeTokenFromAddress();
  expect(storedToken()).toBe(TOKEN);
  expect(window.location.href).toBe('http://localhost:3000/ecra?mes=2026-01');
  expect(window.history.state).toEqual({ kept: true });
  expect(window.history.length).toBe(entries);
});

test('a new token replaces the stored one', () => {
  window.history.replaceState(null, '', `/#token=${TOKEN}`);
  takeTokenFromAddress();
  const next = 'b2'.repeat(32);
  window.history.replaceState(null, '', `/#token=${next}`);
  takeTokenFromAddress();
  expect(storedToken()).toBe(next);
});

test('without a token in the address nothing changes', () => {
  window.sessionStorage.setItem('startup-token', TOKEN);
  window.history.replaceState(null, '', '/#seccao');
  takeTokenFromAddress();
  expect(storedToken()).toBe(TOKEN);
  expect(window.location.hash).toBe('#seccao');
});

test('a malformed token is not stored but still leaves the address', () => {
  window.history.replaceState(null, '', '/#token=nope');
  takeTokenFromAddress();
  expect(storedToken()).toBeNull();
  expect(window.location.hash).toBe('');
});

test('a token in the query string is not used', () => {
  window.history.replaceState(null, '', `/?token=${TOKEN}`);
  takeTokenFromAddress();
  expect(storedToken()).toBeNull();
});
