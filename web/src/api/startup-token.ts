/**
 * The start-up token (ADR 0010). It arrives in the address fragment, which is
 * never sent to a server, and lives in this tab's session storage — the only
 * thing the interface keeps in the browser.
 */
const STORAGE_KEY = 'startup-token';
const TOKEN_FORMAT = /^[0-9a-f]{64}$/;

/** Moves the token from the address to the session storage. */
export function takeTokenFromAddress(): void {
  const token = new URLSearchParams(window.location.hash.slice(1)).get('token');
  if (token === null) {
    return;
  }
  if (TOKEN_FORMAT.test(token)) {
    window.sessionStorage.setItem(STORAGE_KEY, token);
  }
  // Out of the address bar and of any copied link, valid or not. A browser may
  // still keep the first address in its history: it answers only on this
  // computer, and only until the program stops.
  window.history.replaceState(
    window.history.state,
    '',
    window.location.pathname + window.location.search,
  );
}

export function storedToken(): string | null {
  return window.sessionStorage.getItem(STORAGE_KEY);
}
