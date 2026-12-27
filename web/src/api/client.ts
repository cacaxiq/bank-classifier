import type { components, paths } from './schema.gen';
import { storedToken } from './startup-token';

type PathWith<Method extends string> = {
  [Path in keyof paths]: paths[Path] extends Record<Method, object> ? Path : never;
}[keyof paths];

type Schemas = components['schemas'];
export type Account = Schemas['Account'];
export type AccountInput = Schemas['AccountInput'];
export type ProblemCode = Schemas['ProblemCode'];

/** The application refused or failed a request, or did not answer it. */
export class ApiFailure extends Error {
  constructor(readonly code: ProblemCode) {
    super(code);
    this.name = 'ApiFailure';
  }
}

/**
 * The only place that calls the API. Adds the start-up token to every
 * request. Rejects when the application does not answer.
 */
async function send(path: string, options: RequestInit = {}): Promise<Response> {
  const token = storedToken();
  return fetch(`/api${path}`, {
    ...options,
    headers: { ...options.headers, ...(token === null ? {} : { Authorization: `Bearer ${token}` }) },
  });
}

const get = (path: PathWith<'get'>) => send(path);
const post = (path: PathWith<'post'>, body: unknown) =>
  send(path, {
    method: 'POST',
    headers: { 'Content-Type': 'application/json' },
    body: JSON.stringify(body),
  });

/** The body of a success; anything else becomes an `ApiFailure`. */
async function result<Body>(answer: Promise<Response>): Promise<Body> {
  let response: Response;
  let body: unknown;
  try {
    response = await answer;
    body = await response.json();
  } catch {
    // No answer, or one that is not of the API.
    throw new ApiFailure('unexpected_error');
  }
  if (!response.ok) {
    throw new ApiFailure((body as Partial<Schemas['Problem']> | null)?.code ?? 'unexpected_error');
  }
  return body as Body;
}

/** The person's accounts, by name. */
export const listAccounts = () => result<Account[]>(get('/accounts'));

export const createAccount = (input: AccountInput) => result<Account>(post('/accounts', input));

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
