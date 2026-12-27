import { cleanup, render, screen, waitFor, within } from '@testing-library/react';
import userEvent from '@testing-library/user-event';
import { MemoryRouter, Route, Routes } from 'react-router';
import { afterEach, beforeAll, beforeEach, expect, test, vi } from 'vitest';
import type { Account, AccountInput } from '../api/client';
import { Shell } from '../components/Shell';
import { messages } from '../messages';
import { AccountsScreen } from './AccountsScreen';

const copy = messages.accounts;

/** Stands for the API, faithful to contracts/openapi.yaml. */
let accounts: Account[];
const answers = { list: vi.fn<() => Response>(), create: vi.fn<(body: AccountInput) => Response | Promise<Response>>() };
const json = (status: number, body: unknown) => new Response(JSON.stringify(body), { status });
const problem = (status: number, code: string) => json(status, { type: 'about:blank', title: '', status, code });
const account = (name: string, more: Partial<Account> = {}): Account => ({
  id: name,
  name,
  type: 'checking',
  has_mapping: false,
  transaction_count: 0,
  ...more,
});

beforeAll(() => {
  // jsdom has no modal dialogs.
  HTMLDialogElement.prototype.showModal ??= function (this: HTMLDialogElement) {
    this.setAttribute('open', '');
  };
  HTMLDialogElement.prototype.close ??= function (this: HTMLDialogElement) {
    this.removeAttribute('open');
  };
});
beforeEach(() => {
  accounts = [
    account('Cartão B', { type: 'credit_card', has_mapping: true, transaction_count: 1146 }),
    account('Conta <b>A</b>', { transaction_count: 3 }),
  ];
  answers.list.mockReset().mockImplementation(() => json(200, accounts));
  answers.create.mockReset().mockImplementation(({ name, type }) => json(201, account(name, { type })));
  vi.stubGlobal('fetch', async (address: string, options: RequestInit = {}) => {
    if (address === '/api/session') return new Response(null, { status: 204 });
    expect(address).toBe('/api/accounts');
    return options.method === 'POST'
      ? answers.create(JSON.parse(String(options.body)) as AccountInput)
      : answers.list();
  });
});
afterEach(() => {
  cleanup();
  vi.unstubAllGlobals();
});

function open() {
  render(
    <MemoryRouter initialEntries={['/contas']}>
      <Shell>
        <Routes>
          <Route path="/" element={<h1>Início</h1>} />
          <Route path="/contas" element={<AccountsScreen />} />
        </Routes>
      </Shell>
    </MemoryRouter>,
  );
}
const rowsOf = () =>
  screen
    .getAllByRole('row')
    .slice(1)
    .map((row) => [...row.children].map(({ textContent }) => textContent));
const button = (name: string) => screen.getByRole<HTMLButtonElement>('button', { name });
async function openForm() {
  await screen.findByRole('rowheader', { name: 'Cartão B' });
  await userEvent.click(button('Nova conta'));
  return within(screen.getByRole('dialog', { name: 'Nova conta' }));
}

test('S-005/AC-1: each account with its type, its movements and whether its mapping is remembered', async () => {
  open();
  // The frame is there at once.
  expect(screen.getByRole('heading', { level: 1, name: 'Contas' })).toBeDefined();
  expect(screen.getByRole('table', { name: /^Contas/ }).getAttribute('aria-busy')).toBe('true');
  await screen.findByRole('rowheader', { name: 'Cartão B' });
  expect(screen.getAllByRole('columnheader').map(({ textContent }) => textContent)).toEqual([
    'Nome',
    'Tipo',
    'N.º de movimentos',
    `Mapeamento guardado ${copy.mappingHint}`,
  ]);
  expect(rowsOf()).toEqual([
    ['Cartão B', 'Cartão de crédito', '1\u00a0146', 'Sim'],
    ['Conta <b>A</b>', 'Conta à ordem', '3', 'Não'],
  ]);
  expect(screen.queryByText(copy.noTransactions.title)).toBeNull();
});

test('S-005/AC-1: a new account of the type chosen appears in its place, and she is told what comes next', async () => {
  open();
  const form = await openForm();
  expect(document.activeElement).toBe(form.getByRole('textbox'));
  await userEvent.click(form.getByRole('radio', { name: 'Cartão de crédito' }));
  await userEvent.type(form.getByRole('textbox'), ' Cartão C {Enter}');
  await waitFor(() => expect(screen.queryByRole('dialog')).toBeNull());
  expect(answers.create).toHaveBeenCalledExactlyOnceWith({ name: 'Cartão C', type: 'credit_card' });
  expect(rowsOf().map(([name]) => name)).toEqual(['Cartão B', 'Cartão C', 'Conta <b>A</b>']);
  const said = screen.getByRole('status');
  expect(said.textContent).toContain('Conta «Cartão C» criada.');
  expect(said.textContent).toContain(copy.next.credit_card);
  expect(within(said).getByRole('link', { name: 'Importar ficheiro' }).getAttribute('href')).toBe(
    '/importar?account_id=Cart%C3%A3o%20C',
  );
  await userEvent.click(button('Fechar mensagem'));
  expect(screen.queryByRole('status')).toBeNull();
});

test('a name taken and a failure stay in the form, with what she typed; cancelling creates nothing', async () => {
  open();
  const form = await openForm();
  const name = form.getByRole<HTMLInputElement>('textbox');
  await userEvent.click(button('Criar conta'));
  expect(form.getByRole('alert').textContent).toBe(copy.form.nameMissing);
  answers.create.mockReturnValueOnce(problem(409, 'name_taken'));
  await userEvent.type(name, 'Cartão B{Enter}');
  await waitFor(() => expect(form.getByRole('alert').textContent).toBe(copy.form.nameTaken));
  expect(document.activeElement).toBe(name);
  answers.create.mockReturnValueOnce(problem(500, 'unexpected_error'));
  await userEvent.type(name, '{Enter}');
  await waitFor(() => expect(form.getByRole('alert').textContent).toContain(messages.errors.unexpected));
  expect(name.value).toBe('Cartão B');
  await userEvent.click(button('Cancelar'));
  expect(screen.queryByRole('dialog')).toBeNull();
  expect(rowsOf()).toHaveLength(2);
});

test('without movements in any account, importing is the main action', async () => {
  accounts = [account('Cartão B')];
  open();
  await screen.findByText(copy.noTransactions.title);
  expect(screen.getAllByRole('link', { name: 'Importar ficheiro' })).toHaveLength(1);
  expect(button('Nova conta').className).toContain('secondary');
  // The one just created is the one that is imported next.
  await userEvent.click(button('Nova conta'));
  await userEvent.type(screen.getByRole('textbox'), 'Nova{Enter}');
  await screen.findByRole('rowheader', { name: 'Nova' });
  expect(screen.getByRole('link', { name: 'Importar ficheiro' }).getAttribute('href')).toBe('/importar?account_id=Nova');
});

test('without an account it is the first run; a list that cannot be read can be asked for again', async () => {
  answers.list.mockReturnValueOnce(problem(500, 'unexpected_error'));
  accounts = [];
  open();
  await screen.findByRole('alert');
  await userEvent.click(button(messages.errors.retry));
  await screen.findByRole('heading', { level: 1, name: 'Início' });
});
