import type { paths } from './schema.gen';
import { storedToken } from './startup-token';

type GetPath = {
  [Path in keyof paths]: paths[Path] extends { get: unknown } ? Path : never;
}[keyof paths];

/**
 * The only place that calls the API. Adds the start-up token to every
 * request. Rejects when the application does not answer.
 */
async function get(path: GetPath): Promise<Response> {
  const token = storedToken();
  return fetch(`/api${path}`, {
    headers: token === null ? {} : { Authorization: `Bearer ${token}` },
  });
}

export type SessionState = 'valid' | 'refused' | 'unreachable';

/** Asks whether the token of this tab is the one of the running application. */
export async function checkSession(): Promise<SessionState> {
  try {
    const { status } = await get('/session');
    if (status === 204) {
      return 'valid';
    }
    return status === 401 ? 'refused' : 'unreachable';
  } catch {
    return 'unreachable';
  }
}
