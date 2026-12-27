import { act, cleanup, render, screen, waitFor, within } from '@testing-library/react';
import userEvent from '@testing-library/user-event';
import { MemoryRouter, Route, Routes } from 'react-router';
import { afterEach, beforeEach, expect, test, vi } from 'vitest';
import {
  importStatement,
  type Account,
  type Category,
  type CategoryTotal,
  type ImportResult,
  type Summary,
  type Transaction,
} from '../api/client';
import { Shell } from '../components/Shell';
import { messages } from '../messages';
import { HomeScreen } from './HomeScreen';
import { TransactionsScreen } from './TransactionsScreen';

const copy = messages.transactions;
const euros = (text: string) => text.replaceAll(' ', '\u00a0');

/** Stands for the API, faithful to contracts/openapi.yaml. */
let accounts: Account[];
let movements: Transaction[];
let summary: Summary;
type Answer = Response | Promise<Response>;
const answers = {
  accounts: vi.fn<() => Answer>(),
  page: vi.fn<(limit: number, offset: number) => Answer>(),
  summary: vi.fn<() => Answer>(),
};

const json = (status: number, body: unknown) => new Response(JSON.stringify(body), { status });
const problem = () => json(500, { type: 'about:blank', title: '', status: 500, code: 'unexpected_error' });
const account = (count: number): Account => ({
  id: 'Conta',
  name: 'Conta',
  type: 'checking',
  has_mapping: false,
  transaction_count: count,
});
const CATEGORIES: Category[] = (
  [
    ['Supermercado', 'spending'],
    ['Salário', 'income'],
    ['Cartão', 'internal_transfer'],
    // She can give it another name: only the kind tells which one it is.
    ['Ainda por ver', 'uncategorized'],
  ] as const
).map(([name, kind]) => ({
  id: name,
  name,
  kind,
  fixed_commitment: false,
  is_system: kind === 'uncategorized',
  transaction_count: 0,
  rule_count: 0,
}));
/** Newest first, as the list; the others are of 5 March. */
const DATES: Record<number, string> = { 1: '2026-03-30', 4: '2026-03-02' };
const movement = (id: number, cents: number, category: string, description = `MOVIMENTO ${id}`): Transaction => ({
  id: String(id),
  account_id: 'Conta',
  account_name: 'Conta',
  import_id: '1',
  movement_date: DATES[id] ?? '2026-03-05',
  description,
  amount_cents: cents,
  direction: cents < 0 ? 'out' : 'in',
  category_id: category,
  category_name: category,
  category_kind: CATEGORIES.find(({ name }) => name === category)!.kind,
  source: 'rule',
});
const line = (name: string, cents: number, share: number): CategoryTotal => ({
  category_id: name,
  category_name: name,
  total_cents: cents,
  share_basis_points: share,
  transaction_count: 1,
  fixed_commitment: false,
});
const none = { transaction_count: 0, in_cents: 0, out_cents: 0 };

beforeEach(() => {
  accounts = [account(4)];
  movements = [
    movement(1, 150000, 'Salário', 'TRF ORDENADO EMPRESA X'),
    movement(2, -166000, 'Supermercado', 'COMPRA <b>CONTINENTE</b> MATOSINHOS'),
    movement(3, -30000, 'Cartão'),
    movement(4, -4000, 'Ainda por ver'),
  ];
  summary = {
    income_cents: 150000,
    spending_cents: 170000,
    balance_cents: -20000,
    income_by_category: [line('Salário', 150000, 10000)],
    spending_by_category: [line('Supermercado', 166000, 9765), line('Ainda por ver', 4000, 235)],
    fixed_commitments_cents: 0,
    other_spending_cents: 170000,
    internal_transfers: { transaction_count: 1, in_cents: 0, out_cents: 30000 },
    uncategorized: { transaction_count: 1, in_cents: 0, out_cents: 4000 },
    top_spending_groups: [],
  };
  answers.accounts.mockReset().mockImplementation(() => json(200, accounts));
  answers.summary.mockReset().mockImplementation(() => json(200, summary));
  answers.page.mockReset().mockImplementation((limit, offset) =>
    json(200, {
      items: movements.slice(offset, offset + limit),
      total_count: movements.length,
      sum_cents: movements.reduce((sum, { amount_cents }) => sum + amount_cents, 0),
    }),
  );
  vi.stubGlobal('fetch', async (address: string, options: RequestInit = {}) => {
    const { pathname, searchParams } = new URL(address, 'http://127.0.0.1');
    switch (pathname) {
      case '/api/session':
        return new Response(null, { status: 204 });
      case '/api/accounts':
        return answers.accounts();
      case '/api/categories':
        return json(200, CATEGORIES);
      case '/api/reports/summary':
        return answers.summary();
      case '/api/transactions':
        return answers.page(Number(searchParams.get('limit')), Number(searchParams.get('offset')));
      case '/api/imports':
        expect(options.method).toBe('POST');
        return json(201, {} as ImportResult);
      default:
        throw new Error(`Not expected: ${address}`);
    }
  });
});
afterEach(() => {
  cleanup();
  vi.unstubAllGlobals();
});

function open(path = '/movimentos') {
  render(
    <MemoryRouter initialEntries={[path]}>
      <Shell>
        <Routes>
          <Route path="/" element={<HomeScreen />} />
          <Route path="/movimentos" element={<TransactionsScreen />} />
        </Routes>
      </Shell>
    </MemoryRouter>,
  );
}
/** Once its rows are there. */
const table = async (name: string) => {
  await waitFor(() => expect(screen.getByRole('table', { name }).getAttribute('aria-busy')).toBeNull());
  return within(screen.getByRole('table', { name }));
};
const rowsOf = async (name: string) =>
  (await table(name))
    .getAllByRole('row')
    .slice(1)
    .map((row) => [...row.children].map(({ textContent }) => textContent));
const button = (name: string) => screen.getByRole<HTMLButtonElement>('button', { name });
const many = (count: number) =>
  Array.from({ length: count }, (_, index) => movement(index + 1, -100, 'Supermercado'));
/** An import that ends while this screen is shown. */
const importEnds = () =>
  act(async () => {
    await importStatement(
      { accountId: 'Conta', file: new File(['x'], 'extrato.csv') },
      { header_row: 1, date_column: 'a', description_column: 'b', amount_mode: 'signed', positive_is_spending: false },
      false,
    );
  });

test('S-001/AC-4, AC-5, AC-6: the list, with date, description as text, amount and category', async () => {
  open();
  expect(await rowsOf(copy.list.heading)).toEqual([
    ['30/03/2026', 'TRF ORDENADO EMPRESA X', euros('Entrada:1 500,00 €'), 'Salário'],
    ['05/03/2026', 'COMPRA <b>CONTINENTE</b> MATOSINHOS', euros('Saída:-1 660,00 €'), 'Supermercado'],
    ['05/03/2026', 'MOVIMENTO 3', euros('Saída:-300,00 €'), 'Cartão'],
    ['02/03/2026', 'MOVIMENTO 4', euros('Saída:-40,00 €'), 'Ainda por ver'],
  ]);
  const headers = (await table(copy.list.heading)).getAllByRole('columnheader');
  expect(headers.map(({ textContent }) => textContent)).toEqual(['Data', 'Descrição', 'Montante', 'Categoria']);
  expect(screen.getByText('4 movimentos')).toBeDefined();
  expect(screen.queryByRole('navigation', { name: messages.pages.label })).toBeNull();
  // Everything is in one page: its first and its last row have the dates.
  await screen.findByText('De 02/03/2026 a 30/03/2026');
  expect(answers.page).toHaveBeenCalledExactlyOnceWith(50, 0);
  expect(screen.getByRole('link', { name: 'Importar ficheiro' }).getAttribute('href')).toBe('/importar');
});

test('S-001/AC-6: the summary has the three totals and one line for each category', async () => {
  open();
  expect(await rowsOf('Despesas por categoria')).toEqual([
    ['Supermercado98%', euros('1 660,00 €')],
    ['Ainda por ver2%', euros('40,00 €')],
  ]);
  expect(await rowsOf('Receitas por categoria')).toEqual([['Salário100%', euros('1 500,00 €')]]);
  const figure = (label: string) =>
    [...screen.getByText(label, { selector: 'dt' }).parentElement!.querySelectorAll('dd:not([aria-hidden])')].map(
      ({ textContent }) => textContent,
    );
  // The minus sign, and not only a colour, says that more went out.
  expect(figure('Receitas menos despesas')).toEqual([euros('-200,00 €'), 'De 02/03/2026 a 30/03/2026']);
  // It is not the balance of the bank.
  expect(screen.queryByText(/saldo/i)).toBeNull();
  expect(figure('Total de receitas')).toEqual([euros('1 500,00 €')]);
  expect(figure('Total de despesas')).toEqual([euros('1 700,00 €')]);
  expect(
    screen.getByText(
      '1 movimento não conta nos totais: é um pagamento do cartão ou dinheiro entre as suas contas. ' +
        'As compras com o cartão ainda não aparecem aqui.',
    ),
  ).toBeDefined();
  expect(screen.getByText('1 movimento ainda não tem categoria. Já conta nos totais.')).toBeDefined();
  // What has no category yet looks different by its shape, whatever its name.
  const uncategorized = screen.getAllByText('Ainda por ver').map((name) => name.parentElement!.className);
  expect(uncategorized).toEqual(['category category--uncategorized', 'category category--uncategorized']);
});

test('a side with nothing says so, and one whose total is zero shows no shares', async () => {
  summary = {
    ...summary,
    income_by_category: [],
    spending_by_category: [line('Supermercado', 500, 0), line('Ainda por ver', -500, 0)],
    internal_transfers: none,
    uncategorized: none,
  };
  open();
  expect(await rowsOf('Despesas por categoria')).toEqual([
    ['Supermercado', euros('5,00 €')],
    ['Ainda por ver', euros('-5,00 €')],
  ]);
  expect(await rowsOf('Receitas por categoria')).toEqual([['Ainda não há receitas.']]);
  expect(screen.queryByText(/nos totais/)).toBeNull();
});

test('more than one movement apart, and all of the same day', async () => {
  movements = [movement(2, -100, 'Supermercado'), movement(3, -30000, 'Cartão')];
  summary = { ...summary, internal_transfers: { transaction_count: 1036, in_cents: 0, out_cents: 30000 } };
  open();
  await screen.findByText(
    '1 036 movimentos não contam nos totais: são pagamentos do cartão ou dinheiro entre as suas contas. ' +
      'As compras com o cartão ainda não aparecem aqui.',
  );
  expect(screen.getByText('Em 05/03/2026')).toBeDefined();
});

test('pages of 50: the old rows stay until the new ones arrive, then the focus goes to the heading', async () => {
  movements = many(112);
  open();
  expect(await rowsOf(copy.list.heading)).toHaveLength(50);
  expect(screen.getByText('112 movimentos')).toBeDefined();
  expect(screen.getByText('Página 1 de 3')).toBeDefined();
  expect(button('Anterior').disabled).toBe(true);

  let arrive!: (answer: Response) => void;
  answers.page.mockReturnValueOnce(new Promise((resolve) => (arrive = resolve)));
  await userEvent.click(button('Seguinte'));
  const list = screen.getByRole('table', { name: new RegExp(`^${copy.list.heading}`) });
  expect(list.getAttribute('aria-busy')).toBe('true');
  expect(within(list).getByText('MOVIMENTO 1')).toBeDefined();
  arrive(json(200, { items: movements.slice(50, 100), total_count: 112, sum_cents: -11200 }));
  await screen.findByText('MOVIMENTO 51');
  const title = screen.getByRole('heading', { level: 2, name: copy.list.heading });
  // The focus moves right after the rows are shown.
  await waitFor(() => expect(document.activeElement).toBe(title));

  await userEvent.click(button('Seguinte'));
  await screen.findByText('Página 3 de 3');
  expect(await rowsOf(copy.list.heading)).toHaveLength(12);
  expect(button('Seguinte').disabled).toBe(true);
  await userEvent.click(button('Anterior'));
  await screen.findByText('MOVIMENTO 51');
  // The oldest movement, for the dates, is asked for once and not at each page.
  expect(answers.page.mock.calls).toEqual([[50, 0], [1, 111], [50, 50], [50, 100], [50, 50]]);
  // The totals are of everything: another page does not change them.
  expect(answers.summary).toHaveBeenCalledTimes(1);
});

test('a page that does not arrive keeps the one shown, and can be asked for again', async () => {
  movements = many(60);
  open();
  await rowsOf(copy.list.heading);
  for (const again of [messages.errors.retry, 'Seguinte']) {
    answers.page.mockImplementationOnce(problem);
    await userEvent.click(button('Seguinte'));
    expect((await screen.findByRole('alert')).textContent).toContain(messages.errors.unexpected);
    expect(screen.getByText('Página 1 de 2')).toBeDefined();
    expect(screen.getByText('MOVIMENTO 1')).toBeDefined();
    await userEvent.click(button(again));
    await screen.findByText('MOVIMENTO 51');
    expect(screen.queryByRole('alert')).toBeNull();
    await userEvent.click(button('Anterior'));
    await screen.findByText('MOVIMENTO 1');
  }
});

test('nothing could be read: one message, and one button that asks for all of it', async () => {
  answers.page.mockImplementationOnce(problem);
  answers.summary.mockImplementationOnce(problem);
  open();
  await screen.findByRole('alert');
  await waitFor(() => expect(screen.queryByRole('table')).toBeNull());
  await userEvent.click(button(messages.errors.retry));
  expect(await rowsOf(copy.list.heading)).toHaveLength(4);
  expect(await rowsOf('Receitas por categoria')).toHaveLength(1);
  expect(screen.queryByRole('alert')).toBeNull();
  expect(document.activeElement).toBe(screen.getByRole('main'));
});

test('without movements there is only the invitation to import', async () => {
  movements = [];
  open();
  await screen.findByText('Ainda não há movimentos. Importe um ficheiro de extrato.');
  expect(screen.getAllByRole('link', { name: 'Importar ficheiro' })).toHaveLength(1);
  expect(screen.queryByRole('table')).toBeNull();
  expect(screen.queryByText(copy.summary.heading)).toBeNull();
});

test('SP-004 Behavior 5: the start shows the movements once there is one, and the accounts until then', async () => {
  open('/');
  await screen.findByRole('heading', { level: 1, name: 'Movimentos' });
  cleanup();
  accounts = [account(0)];
  open('/');
  await screen.findByRole('heading', { level: 1, name: 'Contas' });
});

test('SP-004/TC-8: an import that ends after she left it appears in the screen shown', async () => {
  const all = movements;
  movements = [];
  open();
  await screen.findByText(copy.empty);
  expect(screen.queryByText(/^(De|Em) /)).toBeNull();
  movements = all;
  await importEnds();
  expect(await rowsOf(copy.list.heading)).toHaveLength(4);
  await rowsOf('Despesas por categoria');
  expect(screen.getByText('De 02/03/2026 a 30/03/2026')).toBeDefined();
  expect(answers.summary).toHaveBeenCalledTimes(2);
});

test('SP-004/TC-8: an import that ends while another page is shown changes the dates too', async () => {
  movements = many(60);
  open();
  await screen.findByText('De 05/03/2026 a 30/03/2026');
  await userEvent.click(button('Seguinte'));
  await screen.findByText('MOVIMENTO 51');
  movements = [{ ...movement(0, -100, 'Supermercado'), movement_date: '2026-04-02' }, ...movements];
  await importEnds();
  await screen.findByText('De 05/03/2026 a 02/04/2026');
  expect(screen.getByText('Página 2 de 2')).toBeDefined();
});

test('SP-004/TC-8: also in the accounts, where a reading that fails changes nothing', async () => {
  accounts = [account(0)];
  open('/');
  await screen.findByRole('heading', { level: 1, name: 'Contas' });
  answers.accounts.mockImplementationOnce(problem);
  await importEnds();
  expect(screen.getByRole('heading', { level: 1, name: 'Contas' })).toBeDefined();
  accounts = [account(4)];
  await importEnds();
  await screen.findByRole('heading', { level: 1, name: 'Movimentos' });
});
