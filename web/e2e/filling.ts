// Accounts with their movements put in without the screen, for the tests that
// are about something else.
import type { APIRequestContext } from '@playwright/test';
import { readToken, type Application } from './harness.mjs';
import { inMemory } from './statement.mjs';
import { expect } from './test';

type Filled = {
  name: string;
  type: 'checking' | 'credit_card';
  file: Uint8Array;
  /** Where the table begins and its columns: date, description and amount. */
  headerRow: number;
  columns: readonly [date: string, description: string, amount: string];
  rows: number;
};

/** What asks the program directly, with its token. */
export function askingDirectly(request: APIRequestContext, { origin, folder }: Application) {
  const headers = { Authorization: `Bearer ${readToken(folder)}`, Origin: origin };
  // Much more than it takes: a thousand rows a second on a slow machine.
  const timeout = 120_000;
  return {
    async get<Body>(path: string): Promise<Body> {
      const answer = await request.get(`${origin}/api${path}`, { headers, timeout });
      expect(answer.ok(), `GET ${path}: ${answer.status()}`).toBe(true);
      return (await answer.json()) as Body;
    },
    async post<Body>(path: string, content: { data?: object; multipart?: Record<string, never> }): Promise<Body> {
      const answer = await request.post(`${origin}/api${path}`, { headers, timeout, ...content });
      expect(answer.ok(), `POST ${path}: ${answer.status()}`).toBe(true);
      return (await answer.json()) as Body;
    },
  };
}

export async function fillAccount(
  ask: ReturnType<typeof askingDirectly>,
  { name, type, file, headerRow, columns: [date, description, amount], rows }: Filled,
): Promise<void> {
  const { id } = await ask.post<{ id: string }>('/accounts', { data: { name, type } });
  const mapping = {
    header_row: headerRow,
    date_column: date,
    description_column: description,
    amount_mode: 'signed',
    amount_column: amount,
    positive_is_spending: type === 'credit_card',
  };
  const multipart = {
    account_id: id,
    mapping: JSON.stringify(mapping),
    file: inMemory(`${type}.csv`, file),
  } as unknown as Record<string, never>;
  const { import: stored } = await ask.post<{ import: { added_count: number } }>('/imports', { multipart });
  expect(stored.added_count).toBe(rows);
}
