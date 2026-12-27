import { cleanup, render, screen, waitFor, within } from '@testing-library/react';
import userEvent from '@testing-library/user-event';
import { MemoryRouter, useLocation } from 'react-router';
import { afterEach, beforeEach, expect, test, vi } from 'vitest';
import type { Account } from '../api/client';
import { Shell } from '../components/Shell';
import { messages } from '../messages';
import { firstRunAfter } from './deleted';
import { HomeScreen } from './HomeScreen';

const copy = messages.accounts.form;

/** Stands for the API, faithful to contracts/openapi.yaml. */
let accounts: Account[];
const answers = { list: vi.fn<() => Response>(), create: vi.fn<(body: unknown) => Response | Promise<Response>>() };

const json = (status: number, body: unknown) => new Response(JSON.stringify(body), { status });
const problem = (status: number, code: string) =>
  json(status, { type: 'about:blank', title: '', status, code });
const account = (name: string, more: Partial<Account> = {}): Account => ({
  id: name,
  name,
  type: 'checking',
  has_mapping: false,
  transaction_count: 0,
  ...more,
});

beforeEach(() => {
  accounts = [];
  answers.list.mockReset().mockImplementation(() => json(200, accounts));
  answers.create.mockReset().mockImplementation((body) => {
    const created = account((body as Account).name);
    accounts.push(created);
    return json(201, created);
  });
  vi.stubGlobal('fetch', async (address: string, options: RequestInit = {}) => {
    if (address === '/api/session') return new Response(null, { status: 204 });
    if (address !== '/api/accounts') return problem(500, 'unexpected_error');
    return options.method === 'POST' ? answers.create(JSON.parse(String(options.body))) : answers.list();
  });
  render(
    <MemoryRouter>
      <Shell>
        <HomeScreen />
      </Shell>
    </MemoryRouter>,
  );
});
afterEach(() => {
  cleanup();
  vi.unstubAllGlobals();
});

const field = () => screen.findByRole<HTMLInputElement>('textbox', { name: copy.name });
/** A long text key by key takes longer than a test has, when the machine is busy. */
async function writeAtOnce(input: HTMLInputElement, text: string) {
  await userEvent.click(input);
  if (text) await userEvent.paste(text);
}
const describedBy = (element: HTMLElement) =>
  (element.getAttribute('aria-describedby') ?? '')
    .split(' ')
    .map((id) => document.getElementById(id)?.textContent);

test('S-001/AC-1: without an account, invites her to create one of type "Conta à ordem"', async () => {
  await screen.findByRole('heading', { level: 1, name: 'Bem-vindo ao Classificador Bancário' });
  expect(describedBy(await field())).toEqual(['por exemplo, "Conta à ordem CGD"']);
  expect(screen.getAllByRole<HTMLInputElement>('radio').map(({ checked }) => checked)).toEqual([true, false]);
  expect(describedBy(screen.getByRole('group', { name: 'Tipo de conta' }))).toEqual([copy.typeHint]);

  await userEvent.type(await field(), '  Conta à ordem CGD {Enter}');
  await screen.findByRole('heading', { level: 1, name: 'Contas' });
  expect(answers.create).toHaveBeenCalledExactlyOnceWith({ name: 'Conta à ordem CGD', type: 'checking' });
  const row = within(screen.getByRole('table', { name: 'Contas' })).getAllByRole('row')[1]!;
  expect([...row.children].map(({ textContent }) => textContent)).toEqual([
    'Conta à ordem CGD',
    'Conta à ordem',
    '0',
    'Não',
    'Eliminar conta',
  ]);
  expect(document.activeElement).toBe(screen.getByRole('main'));
});

test.each([
  ['nothing', '', copy.nameMissing],
  ['only spaces', '   ', copy.nameMissing],
  ['81 characters', 'a'.repeat(81), copy.nameTooLong],
])('a name with %s is refused beside the field, without a request', async (_what, name, error) => {
  const input = await field();
  await writeAtOnce(input, name);
  await userEvent.click(screen.getByRole('button', { name: copy.submit }));
  expect(screen.getByRole('alert').textContent).toBe(error);
  expect(describedBy(input)).toContain(error);
  expect(input.getAttribute('aria-invalid')).toBe('true');
  expect(document.activeElement).toBe(input);
  expect(input.value).toBe(name);
  expect(answers.create).not.toHaveBeenCalled();
});

test('80 characters are accepted, counted as the person sees them', async () => {
  // 120 units of text, and 80 characters: an emoji is two units and one of them.
  const name = `${'😀'.repeat(40)}${'ã'.repeat(40)}`;
  const input = await field();
  await writeAtOnce(input, name);
  expect(input.value).toBe(name);
  await userEvent.keyboard('{Enter}');
  await screen.findByRole('heading', { level: 1, name: messages.accounts.title });
  expect(answers.create).toHaveBeenCalledExactlyOnceWith({ name, type: 'checking' });
});

test.each([
  [409, 'name_taken', copy.nameTaken],
  [422, 'validation_failed', copy.nameMissing],
])('a name refused with %i %s: the error is of the field', async (status, code, error) => {
  answers.create.mockReturnValueOnce(problem(status, code));
  const input = await field();
  await userEvent.type(input, 'Conta{Enter}');
  expect((await screen.findByRole('alert')).textContent).toBe(error);
  expect(describedBy(input)).toContain(error);
  expect(document.activeElement).toBe(input);
  expect(input.value).toBe('Conta');
  expect(input.readOnly).toBe(false);
});

test.each([
  ['unexpected_error', () => problem(500, 'unexpected_error')],
  ['a code of a later version', () => problem(418, 'something_new')],
  ['an answer that is not of the API', () => new Response('<html>', { status: 502 })],
  ['no answer', () => Promise.reject(new TypeError('Failed to fetch'))],
])('%s shows the generic message, keeps the name, and she can try again', async (_what, answer) => {
  answers.create.mockImplementationOnce(answer);
  const input = await field();
  await userEvent.type(input, 'Conta{Enter}');
  expect((await screen.findByRole('alert')).textContent).toContain(messages.errors.unexpected);
  expect(input.getAttribute('aria-invalid')).toBeNull();
  expect(input.value).toBe('Conta');
  await userEvent.click(screen.getByRole('button', { name: copy.submit }));
  await screen.findByRole('heading', { level: 1, name: messages.accounts.title });
});

test('while the account is being created, a second press sends nothing', async () => {
  let finish: (answer: Response) => void;
  answers.create.mockReturnValueOnce(new Promise((resolve) => (finish = resolve)));
  const input = await field();
  await userEvent.type(input, 'Conta{Enter}');
  const button = await screen.findByRole('button', { name: copy.submitting });
  expect(input.readOnly).toBe(true);
  await userEvent.click(button);
  await userEvent.type(input, '{Enter}');
  expect(answers.create).toHaveBeenCalledTimes(1);
  accounts.push(account('Conta'));
  finish!(json(201, accounts[0]));
  await screen.findByRole('heading', { level: 1, name: messages.accounts.title });
});

test('a list that cannot be read says so, and can be asked for again', async () => {
  cleanup();
  answers.list.mockReturnValueOnce(problem(500, 'unexpected_error'));
  accounts = [account('Cartão', { type: 'credit_card' })];
  render(
    <MemoryRouter>
      <Shell>
        <HomeScreen />
      </Shell>
    </MemoryRouter>,
  );
  expect(screen.getByRole('status').textContent).toBe(messages.loading);
  expect((await screen.findByRole('alert')).textContent).toContain(messages.errors.unexpected);
  await userEvent.click(screen.getByRole('button', { name: messages.errors.retry }));
  await waitFor(() => expect(screen.getByRole('table')).toBeDefined());
  expect(screen.getByText('Cartão de crédito')).toBeDefined();
  expect(screen.getAllByRole('cell').map(({ textContent }) => textContent)).toEqual(['Cartão de crédito', '0', 'Não', 'Eliminar conta']);
});

test('S-005/AC-1: the first account can be a credit card', async () => {
  await field();
  await userEvent.click(screen.getByRole('radio', { name: 'Cartão de crédito' }));
  expect(describedBy(await field())).toEqual(['por exemplo, "Cartão CGD"']);
  await userEvent.type(await field(), 'Cartão CGD{Enter}');
  await screen.findByRole('heading', { level: 1, name: 'Contas' });
  expect(answers.create).toHaveBeenCalledExactlyOnceWith({ name: 'Cartão CGD', type: 'credit_card' });
});

test('SP-015/TC-9: without movements it says so and offers the import once; with movements the block is gone', async () => {
  cleanup();
  accounts = [account('Conta à ordem CGD'), account('Poupança')];
  const show = () =>
    render(
      <MemoryRouter>
        <Shell>
          <HomeScreen />
        </Shell>
      </MemoryRouter>,
    );
  show();
  await screen.findByText('Ainda não há movimentos.');
  expect(
    screen.getByText('Importe o extrato que descarregou do seu banco para ver para onde vai o dinheiro.'),
  ).toBeDefined();
  expect(screen.getAllByRole('rowheader')).toHaveLength(2);
  const actions = within(screen.getByRole('main')).getAllByRole('link');
  expect(actions.map((link) => [link.textContent, link.getAttribute('href')])).toEqual([
    ['Importar ficheiro', '/importar'],
  ]);
  // The tiles say nothing to a screen reader.
  expect(document.querySelector('.empty .azulejo')?.getAttribute('aria-hidden')).toBe('true');

  cleanup();
  accounts = [account('Conta à ordem CGD', { transaction_count: 1 })];
  show();
  // What the movements answer does not matter here: the block is not there.
  await screen.findByRole('heading', { level: 1, name: messages.transactions.title });
  expect(screen.queryByText('Ainda não há movimentos.')).toBeNull();
});

test('what was deleted is said, and is not left in the visit to be said again', async () => {
  cleanup();
  const Visit = () => <p data-testid="visit">{JSON.stringify(useLocation().state)}</p>;
  render(
    <MemoryRouter initialEntries={[{ pathname: '/', state: firstRunAfter('everything') }]}>
      <HomeScreen />
      <Visit />
    </MemoryRouter>,
  );
  await screen.findByText(messages.settings.deletion.done);
  await waitFor(() => expect(screen.getByTestId('visit').textContent).toBe('null'));
  expect(screen.getByText(messages.settings.deletion.done)).toBeDefined();
});
