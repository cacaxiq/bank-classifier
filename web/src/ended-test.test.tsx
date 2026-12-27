import { cleanup, render, screen } from '@testing-library/react';
import userEvent from '@testing-library/user-event';
import { afterEach, expect, test } from 'vitest';

afterEach(cleanup);

/** Settled when the test that ran out of time has come to its end. */
let stopped: Promise<unknown>;

test.fails('a test that is still typing when its time is over', { timeout: 100 }, async () => {
  render(<input aria-label="Nome" />);
  const typing = userEvent.type(screen.getByRole('textbox'), 'a'.repeat(100_000));
  stopped = typing.catch((reason: unknown) => reason);
  await typing;
});

test('writes nothing in the page of the next one, which goes on as usual', async () => {
  render(<input aria-label="Nome" />);
  const field = screen.getByRole<HTMLInputElement>('textbox');
  await userEvent.click(field);
  expect(String(await stopped)).toContain('This test has already ended');
  expect(field.value).toBe('');
  await userEvent.type(field, 'Conta');
  expect(field.value).toBe('Conta');
});
