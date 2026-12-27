import { act, cleanup, fireEvent, render, screen, waitFor, within } from '@testing-library/react';
import userEvent from '@testing-library/user-event';
import { MemoryRouter, Route, Routes } from 'react-router';
import { afterEach, beforeAll, beforeEach, expect, test, vi } from 'vitest';
import {
  importStatement,
  type Account,
  type Category,
  type CategoryTotal,
  type Correction,
  type ImportResult,
  type RuleOutcome,
  type Summary,
  type Transaction,
} from '../api/client';
import { Shell } from '../components/Shell';
import { messages } from '../messages';
import { HomeScreen } from './HomeScreen';
import { TransactionsScreen } from './TransactionsScreen';

/*
 * Drawing fifty rows whole, some twenty times, is almost all the time of the
 * longest tests, and says nothing about which movements are shown. They draw
 * each row as its description and its choice of category; the whole row is in
 * every other test, with one page and with several.
 */
const drawing = vi.hoisted(() => ({ plain: false }));
vi.mock('./transactions/CategorySelect', async (original) => {
  const { CategorySelect } = await original<typeof import('./transactions/CategorySelect')>();
  const Plain = ({ movement, categories, onChoose }: Parameters<typeof CategorySelect>[0]) => (
    <select
      data-movement={movement.id}
      aria-label={`Categoria de ${movement.description}`}
      value={movement.category_id}
      onChange={({ target }) => onChoose(target.value)}
    >
      {categories.map(({ id, name }) => (
        <option key={id} value={id}>
          {name}
        </option>
      ))}
    </select>
  );
  return {
    CategorySelect: (props: Parameters<typeof CategorySelect>[0]) =>
      drawing.plain ? <Plain {...props} /> : <CategorySelect {...props} />,
  };
});
vi.mock('../components/Table', async (original) => {
  const real = await original<typeof import('../components/Table')>();
  const Table: typeof real.Table = ({ columns, ...table }) => (
    <real.Table
      {...table}
      columns={drawing.plain ? columns.filter(({ key }) => key === 'description' || key === 'category') : columns}
    />
  );
  return { ...real, Table };
});

const copy = messages.transactions;
const euros = (text: string) => text.replaceAll(' ', '\u00a0');

/** Stands for the API, faithful to contracts/openapi.yaml. */
let accounts: Account[];
let movements: Transaction[];
let summary: Summary;
let accountAsked: string | null;
/** Everything the last list was asked with. */
let asked: URLSearchParams;
type Answer = Response | Promise<Response>;
const answers = {
  accounts: vi.fn<() => Answer>(),
  page: vi.fn<(limit: number, offset: number, categoryId: string | null, order?: string) => Answer>(),
  /** The account asked for in each list and in each summary. */
  account: vi.fn<(of: 'list' | 'summary', accountId: string | null) => void>(),
  undo: vi.fn<(id: string) => Answer>(),
  preview: vi.fn<(body: unknown) => Answer>(),
  correct: vi.fn<(id: string, categoryId: string) => Answer>(),
  create: vi.fn<(body: unknown) => Answer>(),
  categories: vi.fn<() => Answer>(),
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
const GROUP = '0f8fad5b-d9cb-469f-a165-70867728950e';
/** The movement of each group: an identifier has a form of its own. */
const GROUPS: Record<string, string> = { [GROUP]: '3' };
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
  category_kind: CATEGORIES.find((category) => category.name === name)!.kind,
  total_cents: cents,
  share_basis_points: share,
  transaction_count: 1,
  fixed_commitment: false,
});
/** The dates come from the application, not from the rows. */
const dated = () => {
  const dates = movements.map(({ movement_date }) => movement_date).sort();
  return dates.length > 0 ? { first_movement_date: dates[0], last_movement_date: dates.at(-1) } : {};
};
/** The category stored, by hand, as the application does. */
const store = (id: string, categoryId: string): Correction => {
  const category = CATEGORIES.find((one) => one.id === categoryId)!;
  movements = movements.map((item) =>
    item.id === id
      ? { ...item, category_id: category.id, category_name: category.name, category_kind: category.kind, source: 'manual' }
      : item,
  );
  const transaction = movements.find((item) => item.id === id)!;
  return {
    transaction,
    rule_proposal: {
      text: transaction.description,
      direction: transaction.direction,
      preview: { match_count: 2, applies_count: 2, held_back: [], examples: [] },
    },
  };
};
const outcome = (changed_count: number): RuleOutcome => ({
  rule: {
    id: `regra-${changed_count}`,
    text: 'MOVIMENTO',
    direction: 'out',
    category_id: 'Supermercado',
    category_name: 'Supermercado',
    origin: 'own',
    sequence: 40,
    decided_count: changed_count,
  },
  changed_count,
  held_back: [],
});
/** The other limits of the list, as the application understands them. */
function behindFigure(): (movement: Transaction) => boolean {
  const limit = (name: string) => asked.get(name);
  const [from, to, side, countedAs, groupId] = ['from', 'to', 'direction', 'counted_as', 'group_id'].map(limit);
  const place = (text: string) => text.replace(/\d+/g, '').trim();
  // Looked for once, and not for each movement: some lists have more than a thousand.
  const group = groupId ? movements.find(({ id }) => id === GROUPS[groupId]) : undefined;
  return ({ movement_date, direction, category_kind, description }) => {
    const income = category_kind === 'income' || (category_kind === 'uncategorized' && direction === 'in');
    const spending = category_kind === 'spending' || (category_kind === 'uncategorized' && direction === 'out');
    const month = movement_date.slice(0, 7);
    return (
      month >= (from ?? '') &&
      month <= (to ?? '9') &&
      (!side || side === direction) &&
      { income, spending, counted: income || spending, all: true }[countedAs ?? 'all']! &&
      // No category of these is one.
      limit('fixed_commitment') !== 'true' &&
      (!group || place(description) === place(group.description))
    );
  };
}
const none = { transaction_count: 0, in_cents: 0, out_cents: 0 };

beforeAll(() => {
  // jsdom has no modal dialogs, and does not give the focus back.
  HTMLDialogElement.prototype.showModal ??= function (this: HTMLDialogElement) {
    this.setAttribute('open', '');
  };
  HTMLDialogElement.prototype.close ??= function (this: HTMLDialogElement) {
    this.removeAttribute('open');
  };
});
beforeEach(() => {
  drawing.plain = false;
  accounts = [account(4)];
  movements = [
    movement(1, 150000, 'Salário', 'TRF ORDENADO EMPRESA X'),
    movement(2, -166000, 'Supermercado', 'COMPRA <b>CONTINENTE</b> MATOSINHOS'),
    movement(3, -30000, 'Cartão'),
    movement(4, -4000, 'Ainda por ver'),
  ];
  summary = {
    accounts_behind: [],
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
  answers.account.mockReset();
  answers.accounts.mockReset().mockImplementation(() => json(200, accounts));
  answers.summary.mockReset().mockImplementation(() => json(200, { ...summary, ...dated() }));
  answers.page.mockReset().mockImplementation((limit, offset, categoryId, order) => {
    const found = movements.filter(
      ({ category_id, account_id }) =>
        (categoryId === null || category_id === categoryId) && (accountAsked === null || account_id === accountAsked),
    ).filter(behindFigure());
    if (order === 'most_repeated') {
      // The largest set first, then by its text: the place, without the numbers.
      const place = ({ description }: Transaction) => description.replace(/\d+/g, '').trim();
      const sizeOf = (movement: Transaction) => sizes.get(place(movement))!;
      const sizes = new Map<string, number>();
      found.forEach((one) => sizes.set(place(one), (sizes.get(place(one)) ?? 0) + 1));
      found.sort(
        (one, other) =>
          sizeOf(other) - sizeOf(one) || place(one).localeCompare(place(other)),
      );
    }
    return json(200, {
      items: found.slice(offset, offset + limit),
      total_count: found.length,
      sum_cents: found.reduce((sum, { amount_cents }) => sum + amount_cents, 0),
    });
  });
  answers.categories.mockReset().mockImplementation(() => json(200, CATEGORIES));
  answers.correct.mockReset().mockImplementation((id, categoryId) => json(200, store(id, categoryId)));
  answers.preview.mockReset().mockImplementation(() =>
    json(200, { match_count: 1, applies_count: 0, held_back: [], examples: [] }),
  );
  answers.undo.mockReset().mockImplementation(() => json(200, { changed_count: 2 }));
  answers.create.mockReset().mockImplementation(() => json(201, outcome(2)));
  vi.stubGlobal('fetch', async (address: string, options: RequestInit = {}) => {
    const { pathname, searchParams } = new URL(address, 'http://127.0.0.1');
    const corrected = /^\/api\/transactions\/(.+)\/category$/.exec(pathname);
    if (corrected) {
      expect(options.method).toBe('PUT');
      const body = JSON.parse(String(options.body)) as { category_id: string };
      return answers.correct(decodeURIComponent(corrected[1]!), body.category_id);
    }
    const undone = /^\/api\/rules\/(regra-\d+)$/.exec(pathname);
    if (undone) {
      expect(options.method).toBe('DELETE');
      return answers.undo(undone[1]!);
    }
    switch (pathname) {
      case '/api/session':
        return new Response(null, { status: 204 });
      case '/api/accounts':
        return answers.accounts();
      case '/api/categories':
        return answers.categories();
      case '/api/reports/summary':
        answers.account('summary', searchParams.get('account_id'));
        return answers.summary();
      case '/api/transactions':
        asked = searchParams;
        accountAsked = searchParams.get('account_id');
        answers.account('list', accountAsked);
        return answers.page(
          Number(searchParams.get('limit')),
          Number(searchParams.get('offset')),
          searchParams.get('category_id'),
          // Only when it is sent.
          ...(searchParams.has('order') ? [searchParams.get('order')!] : []),
        );
      case '/api/rules/preview':
        return answers.preview(JSON.parse(String(options.body)));
      case '/api/rules':
        return answers.create(JSON.parse(String(options.body)));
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
    .map((row) =>
      [...row.children].map((cell) => cell.querySelector('select')?.selectedOptions[0]?.textContent ?? cell.textContent),
    );
const internal = copy.summary.internalTransfers;
/** The block of what counts in no total. */
const apart = () =>
  [...screen.getByRole('region', { name: internal.heading }).querySelectorAll('dl > div, p')].map(
    ({ textContent }) => textContent,
  );
const button = (name: string) => screen.getByRole<HTMLButtonElement>('button', { name });
const select = (description: string) =>
  screen.getByRole<HTMLSelectElement>('combobox', { name: `Categoria de ${description}` });
const listHeading = () => screen.getByRole('heading', { level: 2, name: copy.list.heading });
const many = (count: number) =>
  Array.from({ length: count }, (_, index) => movement(index + 1, -100, 'Supermercado'));
const notices = () => [...document.querySelectorAll('.notice p')].map(({ textContent }) => textContent);
/** One of the messages above the list. */
const said = (text: string) => waitFor(() => expect(notices()).toContain(text));
/** An import that ends while this screen is shown. */
const importEnds = () =>
  act(async () => {
    await importStatement(
      { accountId: 'Conta', file: new File(['x'], 'extrato.csv') },
      { header_row: 1, date_column: 'a', description_column: 'b', amount_mode: 'signed', positive_is_spending: false },
      {},
    );
  });

test('S-001/AC-4, AC-5, AC-6: the list, with date, description as text, amount and category', async () => {
  open();
  expect(await rowsOf(copy.list.heading)).toEqual([
    ['30/03/2026', 'TRF ORDENADO EMPRESA X', 'Conta', euros('Entrada:1 500,00 €'), 'Salário'],
    ['05/03/2026', 'COMPRA <b>CONTINENTE</b> MATOSINHOS', 'Conta', euros('Saída:-1 660,00 €'), 'Supermercado'],
    ['05/03/2026', 'MOVIMENTO 3', 'Conta', `${euros('Saída:-300,00 €')} Não contabilizado`, 'Cartão'],
    ['02/03/2026', 'MOVIMENTO 4', 'Conta', euros('Saída:-40,00 €'), 'Ainda por ver'],
  ]);
  const headers = (await table(copy.list.heading)).getAllByRole('columnheader');
  expect(headers.map(({ textContent }) => textContent)).toEqual(['Data', 'Descrição', 'Conta', 'Montante', 'Categoria']);
  expect(screen.getByText('4 movimentos')).toBeDefined();
  expect(screen.queryByRole('navigation', { name: messages.pages.label })).toBeNull();
  // One reading of the list, of the totals and of the categories (SP-006/TC-2).
  await screen.findByText('De 02/03/2026 a 30/03/2026');
  expect(answers.page).toHaveBeenCalledExactlyOnceWith(50, 0, null);
  expect(answers.summary).toHaveBeenCalledTimes(1);
  expect(answers.categories).toHaveBeenCalledTimes(1);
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
  expect(apart()).toEqual(['Movimentos1', euros('Entradas0,00 €'), euros('Saídas300,00 €'), internal.why, internal.cardMissing]);
  expect(screen.getByText('1 movimento ainda não tem categoria. Já conta nos totais.')).toBeDefined();
  // What has no category yet looks different by its shape, whatever its name.
  const uncategorized = screen
    .getAllByText('Ainda por ver', { selector: '.category > a' })
    .map((name) => name.parentElement!.className);
  expect(uncategorized).toEqual(['category category--uncategorized']);
  expect(select('MOVIMENTO 4').parentElement!.className).toContain('category--uncategorized');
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
  expect(screen.queryByRole('region', { name: internal.heading })).toBeNull();
});

test('more than one movement apart, and all of the same day', async () => {
  movements = [movement(2, -100, 'Supermercado'), movement(3, -30000, 'Cartão')];
  summary = { ...summary, internal_transfers: { transaction_count: 1036, in_cents: 0, out_cents: 30000 } };
  open();
  await screen.findByText(internal.heading);
  expect(apart()[0]).toBe(euros('Movimentos1 036'));
  expect(screen.getByText('Em 05/03/2026')).toBeDefined();
});

test('pages of 50: the old rows stay until the new ones arrive, then the focus goes to the heading', async () => {
  drawing.plain = true;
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
  // Only what is shown is asked for: the dates come with the totals.
  expect(answers.page.mock.calls.map(([limit, offset]) => [limit, offset])).toEqual([[50, 0], [50, 50], [50, 100], [50, 50]]);
  // The totals are of everything: another page does not change them.
  expect(answers.summary).toHaveBeenCalledTimes(1);
});

test('a page that does not arrive keeps the one shown, and can be asked for again', async () => {
  drawing.plain = true;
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
  await screen.findByText('De 02/03/2026 a 30/03/2026');
  await userEvent.click(button('Seguinte'));
  await screen.findByText('MOVIMENTO 51');
  movements = [{ ...movement(0, -100, 'Supermercado'), movement_date: '2026-04-02' }, ...movements];
  await importEnds();
  await screen.findByText('De 02/03/2026 a 02/04/2026');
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

/** Movements without a category: what the owner goes through one by one. */
const uncategorized = (count: number) =>
  Array.from({ length: count }, (_, index) => movement(index + 1, -100, 'Ainda por ver'));
const FILTERED = '/movimentos?category_id=Ainda%20por%20ver';
const chosen = (description: string) => select(description).selectedOptions[0]!.textContent;
const decline = () => userEvent.click(button(messages.rules.proposal.decline));

test('S-003/AC-1: every movement has a select, named by it, with the categories in four groups', async () => {
  open();
  await rowsOf(copy.list.heading);
  const groups = [...select('MOVIMENTO 4').querySelectorAll('optgroup')].map(({ label, children }) => [
    label,
    [...children].map(({ textContent }) => textContent),
  ]);
  expect(groups).toEqual([
    ['Despesas', ['Supermercado']],
    ['Receitas', ['Salário']],
    ['Transferências internas', ['Cartão']],
    ['Por categorizar', ['Ainda por ver']],
  ]);
  expect(select('COMPRA <b>CONTINENTE</b> MATOSINHOS').value).toBe('Supermercado');
  expect(screen.queryByText('Definida manualmente')).toBeNull();
});

test('S-003/AC-1, AC-2, AC-5: a choice is saved at once, the totals follow, and a rule is offered', async () => {
  let finish!: () => void;
  answers.correct.mockImplementationOnce(
    (id, categoryId) => new Promise((resolve) => (finish = () => resolve(json(200, store(id, categoryId))))),
  );
  open();
  await rowsOf(copy.list.heading);
  await userEvent.selectOptions(select('MOVIMENTO 4'), 'Supermercado');
  // On its way: the new category is there, and another choice waits.
  expect(select('MOVIMENTO 4').getAttribute('aria-busy')).toBe('true');
  expect(chosen('MOVIMENTO 4')).toBe('Supermercado');
  fireEvent.change(select('MOVIMENTO 4'), { target: { value: 'Cartão' } });
  expect(answers.correct).toHaveBeenCalledExactlyOnceWith('4', 'Supermercado');
  expect(screen.queryByRole('dialog')).toBeNull();

  summary = { ...summary, spending_by_category: [line('Supermercado', 170000, 10000)], uncategorized: none };
  await act(async () => finish());
  expect(await screen.findByRole('dialog', { name: 'Criar uma regra?' })).toBeDefined();
  expect(screen.getByRole<HTMLInputElement>('textbox').value).toBe('MOVIMENTO 4');
  expect(await rowsOf('Despesas por categoria')).toEqual([['Supermercado100%', euros('1 700,00 €')]]);
  expect(select('MOVIMENTO 4').getAttribute('aria-busy')).toBeNull();
  expect(screen.getAllByText('Definida manualmente')).toHaveLength(1);
  expect(answers.page).toHaveBeenCalledTimes(2);
  expect(answers.categories).toHaveBeenCalledTimes(1);

  await decline();
  expect(screen.queryByRole('dialog')).toBeNull();
  await waitFor(() => expect(document.activeElement).toBe(select('MOVIMENTO 4')));
  await waitFor(() => expect(answers.page).toHaveBeenCalledTimes(3));
  expect(answers.create).not.toHaveBeenCalled();
});

test('S-003/AC-3: a rule created says how many changed, until she closes it', async () => {
  open();
  await rowsOf(copy.list.heading);
  await userEvent.selectOptions(select('MOVIMENTO 4'), 'Supermercado');
  await userEvent.click(await screen.findByRole('button', { name: 'Criar regra' }));
  await said('Regra «MOVIMENTO» → Supermercado criada. 2 movimentos foram alterados.');
  expect(answers.create).toHaveBeenCalledExactlyOnceWith({
    text: 'MOVIMENTO 4',
    direction: 'out',
    category_id: 'Supermercado',
  });
  expect(screen.queryByRole('dialog')).toBeNull();
  await waitFor(() => expect(answers.page).toHaveBeenCalledTimes(3));
  expect(answers.summary).toHaveBeenCalledTimes(3);
  await waitFor(() => expect(document.activeElement).toBe(select('MOVIMENTO 4')));

  // It stays through another correction.
  await userEvent.selectOptions(select('MOVIMENTO 3'), 'Supermercado');
  await screen.findByRole('dialog');
  await decline();
  // It is not about this one: it only says which rule it was.
  await said('Regra criada antes: «MOVIMENTO» → Supermercado.');
  await userEvent.click(button(messages.message.close));
  expect(notices()).toEqual([]);
  // The button pressed went away: she is back where she was.
  await waitFor(() => expect(document.activeElement).toBe(select('MOVIMENTO 3')));
});

test('SP-006/TC-3: a change that is not saved goes back, says so, and offers no rule', async () => {
  answers.correct.mockImplementationOnce(problem);
  open();
  await rowsOf(copy.list.heading);
  await userEvent.selectOptions(select('MOVIMENTO 4'), 'Supermercado');
  expect((await screen.findByRole('alert')).textContent).toContain(
    'Não foi possível guardar a categoria. Tente de novo.',
  );
  expect(chosen('MOVIMENTO 4')).toBe('Ainda por ver');
  expect(screen.queryByRole('dialog')).toBeNull();
  expect(screen.queryByText('Definida manualmente')).toBeNull();
  // Trying again clears the message.
  await userEvent.selectOptions(select('MOVIMENTO 4'), 'Supermercado');
  await screen.findByRole('dialog');
  expect(screen.queryByRole('alert')).toBeNull();
});

test('two changes one right after the other: a rule is offered for each, in turn', async () => {
  open();
  await rowsOf(copy.list.heading);
  fireEvent.change(select('MOVIMENTO 4'), { target: { value: 'Supermercado' } });
  fireEvent.change(select('MOVIMENTO 3'), { target: { value: 'Supermercado' } });
  await screen.findByRole('dialog');
  const text = () => screen.getByRole<HTMLInputElement>('textbox').value;
  await waitFor(() => expect(answers.correct).toHaveBeenCalledTimes(2));
  const first = text();
  expect(screen.getByRole('dialog').textContent).toContain('2 passam para a categoria');
  await userEvent.click(button('Criar regra'));
  await waitFor(() => expect(text()).not.toBe(first));
  // The numbers it came with are from before the first rule existed.
  expect(screen.getByRole('dialog').textContent).not.toContain('2 passam');
  await waitFor(() => expect(screen.getByRole('dialog').textContent).toContain('0 passam para a categoria'));
  expect(answers.preview).toHaveBeenCalledExactlyOnceWith({ text: text(), direction: 'out' });
  expect(screen.getAllByRole('dialog')).toHaveLength(1);
  await decline();
  expect(screen.queryByRole('dialog')).toBeNull();
});

test('back to what has no category: saved, and no rule is offered', async () => {
  answers.correct.mockImplementationOnce((id, categoryId) =>
    json(200, { transaction: store(id, categoryId).transaction }),
  );
  open();
  await rowsOf(copy.list.heading);
  await userEvent.selectOptions(select('MOVIMENTO 3'), 'Ainda por ver');
  await waitFor(() => expect(answers.page).toHaveBeenCalledTimes(2));
  expect(answers.summary).toHaveBeenCalledTimes(2);
  expect(await rowsOf(copy.list.heading)).toHaveLength(4);
  expect(chosen('MOVIMENTO 3')).toBe('Ainda por ver');
  expect(screen.queryByRole('dialog')).toBeNull();
  expect(screen.queryByRole('alert')).toBeNull();
  expect(document.activeElement).toBe(select('MOVIMENTO 3'));
});

test('with the list closed, letters and arrows save nothing until Enter; Escape goes back', async () => {
  open();
  await rowsOf(copy.list.heading);
  // What the browser does at a letter or an arrow: the key, then the change.
  const type = (value: string) => {
    fireEvent.keyDown(select('MOVIMENTO 4'), { key: value[0] });
    fireEvent.change(select('MOVIMENTO 4'), { target: { value } });
  };
  act(() => select('MOVIMENTO 4').focus());
  type('Cartão');
  type('Supermercado');
  expect(chosen('MOVIMENTO 4')).toBe('Supermercado');
  expect(screen.getByText('Prima Enter para guardar')).toBeDefined();
  fireEvent.keyDown(select('MOVIMENTO 4'), { key: 'Escape' });
  expect(chosen('MOVIMENTO 4')).toBe('Ainda por ver');
  expect(answers.correct).not.toHaveBeenCalled();

  type('Supermercado');
  fireEvent.keyDown(select('MOVIMENTO 4'), { key: 'Enter' });
  expect(answers.correct).toHaveBeenCalledExactlyOnceWith('4', 'Supermercado');
  await screen.findByRole('dialog');
  await decline();

  // Leaving the field keeps the choice too.
  act(() => select('MOVIMENTO 3').focus());
  fireEvent.keyDown(select('MOVIMENTO 3'), { key: 'S' });
  fireEvent.change(select('MOVIMENTO 3'), { target: { value: 'Supermercado' } });
  act(() => select('MOVIMENTO 3').blur());
  expect(answers.correct).toHaveBeenLastCalledWith('3', 'Supermercado');
});

test('SP-006/TC-1: from the summary to what has no category, and back to everything', async () => {
  open();
  await rowsOf(copy.list.heading);
  const link = await screen.findByRole('link', { name: 'Categorizar este movimento' });
  expect(link.getAttribute('href')).toBe('/movimentos?category_id=Ainda%20por%20ver');
  await userEvent.click(link);
  await screen.findByText('1 movimento');
  expect(document.querySelector('.filter p')!.textContent).toBe('Só a categoria «Ainda por ver»');
  expect(await rowsOf(copy.list.heading)).toHaveLength(1);
  expect(answers.page).toHaveBeenLastCalledWith(50, 0, 'Ainda por ver', 'most_repeated');
  expect(document.activeElement).toBe(listHeading());
  // The totals are still of everything, and were not asked for again.
  expect(await rowsOf('Receitas por categoria')).toHaveLength(1);
  expect(answers.summary).toHaveBeenCalledTimes(1);

  await userEvent.click(screen.getByRole('link', { name: 'Mostrar todos os movimentos' }));
  await screen.findByText('4 movimentos');
  expect(await rowsOf(copy.list.heading)).toHaveLength(4);
  expect(document.activeElement).toBe(listHeading());
  expect(document.querySelector('.filter')).toBeNull();
});

test('SP-006/TC-1: what gets a category leaves the list; Tab goes on to the next one', async () => {
  movements = uncategorized(5);
  open(FILTERED);
  expect(await rowsOf(copy.list.heading)).toHaveLength(5);
  await userEvent.selectOptions(select('MOVIMENTO 3'), 'Supermercado');
  await screen.findByRole('dialog');
  await waitFor(() => expect(screen.queryByRole('combobox', { name: 'Categoria de MOVIMENTO 3' })).toBeNull());
  // The rule takes the next one too.
  answers.create.mockImplementationOnce(() => {
    store('4', 'Supermercado');
    return json(201, outcome(1));
  });
  await userEvent.click(button('Criar regra'));
  await said('Regra «MOVIMENTO» → Supermercado criada. 1 movimento foi alterado.');
  await screen.findByText('3 movimentos');
  await waitFor(() => expect(document.activeElement).toBe(listHeading()));
  await userEvent.tab();
  expect(document.activeElement).toBe(select('MOVIMENTO 5'));

  // After the last one of the list, the one before it.
  await userEvent.selectOptions(select('MOVIMENTO 5'), 'Supermercado');
  await screen.findByRole('dialog');
  await decline();
  await waitFor(() => expect(document.activeElement).toBe(listHeading()));
  await waitFor(() => expect(screen.queryByRole('combobox', { name: 'Categoria de MOVIMENTO 5' })).toBeNull());
  await userEvent.tab();
  expect(document.activeElement).toBe(select('MOVIMENTO 2'));
});

test('SP-006 Behavior 7: a last page that disappears gives its place to the one before', async () => {
  drawing.plain = true;
  movements = uncategorized(51);
  open(FILTERED);
  await rowsOf(copy.list.heading);
  await userEvent.click(button('Seguinte'));
  await screen.findByText('MOVIMENTO 51');
  await userEvent.selectOptions(select('MOVIMENTO 51'), 'Supermercado');
  await screen.findByRole('dialog');
  await decline();
  await screen.findByText('MOVIMENTO 50');
  expect(screen.getByText('50 movimentos')).toBeDefined();
  expect(screen.queryByRole('navigation', { name: messages.pages.label })).toBeNull();
  // From now on it is the first page that is read again.
  answers.page.mockClear();
  await importEnds();
  // In a list she has changed, all of it is read, to know what she has not seen.
  expect(answers.page).toHaveBeenCalledExactlyOnceWith(200, 0, 'Ainda por ver', 'most_repeated');
});

test.each([
  ['the last one done', 'Ainda por ver', 'Todos os movimentos têm categoria.'],
  ['another category', 'Cartão', 'Não há movimentos nesta categoria.'],
  ['an unknown one', 'desconhecida', 'Não há movimentos nesta categoria.'],
])('SP-006 Behavior 7: nothing to show, %s', async (_what, category, text) => {
  movements = [movement(1, -100, 'Supermercado')];
  open(`/movimentos?category_id=${encodeURIComponent(category)}`);
  await screen.findByText(text);
  expect(screen.getByText('0 movimentos')).toBeDefined();
  expect(document.activeElement).toBe(listHeading());
  await userEvent.click(screen.getByRole('link', { name: 'Mostrar todos os movimentos' }));
  expect(await rowsOf(copy.list.heading)).toHaveLength(1);
});

test('the filter starts at its first page, whatever the page shown before', async () => {
  movements = [...many(60), ...uncategorized(2).map((item) => ({ ...item, id: `novo-${item.id}` }))];
  open();
  await rowsOf(copy.list.heading);
  await userEvent.click(button('Seguinte'));
  await screen.findByText('Página 2 de 2');
  await userEvent.click(await screen.findByRole('link', { name: /^Categorizar/ }));
  await screen.findByText('2 movimentos');
  expect(answers.page).toHaveBeenLastCalledWith(50, 0, 'Ainda por ver', 'most_repeated');
});

test('without the categories the list is still read, and they can be asked for again', async () => {
  answers.categories.mockImplementationOnce(problem);
  open();
  expect((await screen.findByRole('alert')).textContent).toContain(messages.errors.unexpected);
  expect(await rowsOf(copy.list.heading)).toHaveLength(4);
  expect(screen.queryByRole('combobox', { name: /^Categoria de/ })).toBeNull();
  await userEvent.click(button(messages.errors.retry));
  await waitFor(() => expect(chosen('MOVIMENTO 4')).toBe('Ainda por ver'));
  expect(screen.queryByRole('alert')).toBeNull();
  expect(answers.page).toHaveBeenCalledTimes(1);
});

const askRule = (description: string) => button(`Criar regra a partir de «${description}»`);

test('SP-010/TC-3: undoing the rule reads the list and the totals again, with the focus on the heading', async () => {
  open();
  await rowsOf(copy.list.heading);
  await userEvent.selectOptions(select('MOVIMENTO 4'), 'Supermercado');
  await userEvent.click(await screen.findByRole('button', { name: 'Criar regra' }));
  await said('Regra «MOVIMENTO» → Supermercado criada. 2 movimentos foram alterados.');
  await waitFor(() => expect(answers.page).toHaveBeenCalledTimes(3));
  await userEvent.click(button('Anular regra'));
  await said('Regra «MOVIMENTO» → Supermercado anulada. 2 movimentos foram alterados.');
  expect(answers.undo).toHaveBeenCalledExactlyOnceWith('regra-2');
  await waitFor(() => expect(answers.page).toHaveBeenCalledTimes(4));
  expect(answers.summary).toHaveBeenCalledTimes(4);
  expect(document.activeElement).toBe(listHeading());
  expect(chosen('MOVIMENTO 4')).toBe('Supermercado');
  // And from there to where she was.
  await userEvent.tab();
  expect(document.activeElement).toBe(select('MOVIMENTO 4'));
});

test('SP-010/TC-4: "Criar regra" is only on what was set by hand, and opens the proposal again', async () => {
  open();
  await rowsOf(copy.list.heading);
  expect(screen.queryByRole('button', { name: /^Criar regra/ })).toBeNull();
  await userEvent.selectOptions(select('MOVIMENTO 4'), 'Supermercado');
  await screen.findByRole('dialog');
  await decline();
  expect(screen.getAllByRole('button', { name: /^Criar regra/ })).toHaveLength(1);
  await userEvent.click(askRule('MOVIMENTO 4'));
  expect(await screen.findByRole('dialog', { name: 'Criar uma regra?' })).toBeDefined();
  // The category it already has: nothing else is stored.
  expect(answers.correct.mock.calls).toEqual([['4', 'Supermercado'], ['4', 'Supermercado']]);
  expect(screen.getByRole<HTMLInputElement>('textbox').value).toBe('MOVIMENTO 4');
  await decline();
  await waitFor(() => expect(document.activeElement).toBe(select('MOVIMENTO 4')));
});

test('SP-010/TC-4: a proposal that does not arrive says so, and the movement stays as it is', async () => {
  store('4', 'Supermercado');
  open();
  await rowsOf(copy.list.heading);
  answers.correct.mockImplementationOnce(problem);
  await userEvent.click(askRule('MOVIMENTO 4'));
  expect((await screen.findByRole('alert')).textContent).toContain('Não foi possível preparar a regra. Tente de novo.');
  expect(screen.queryByRole('dialog')).toBeNull();
  expect(chosen('MOVIMENTO 4')).toBe('Supermercado');
  expect(screen.getByText('Definida manualmente')).toBeDefined();
});

test('S-003/AC-12: without a category there is no mark and no rule to ask for, whatever the source', async () => {
  store('4', 'Ainda por ver');
  expect(movements.find(({ id }) => id === '4')!.source).toBe('manual');
  open();
  await rowsOf(copy.list.heading);
  expect(screen.queryByText('Definida manualmente')).toBeNull();
  expect(screen.queryByRole('button', { name: /^Criar regra/ })).toBeNull();
});

test('SP-010/TC-5: what has no category starts with the most repeated; another order starts at the first page', async () => {
  drawing.plain = true;
  movements = uncategorized(120);
  open(FILTERED);
  await rowsOf(copy.list.heading);
  const order = () => screen.getByRole<HTMLSelectElement>('combobox', { name: 'Ordenar por' });
  expect([...order().options].map(({ text }) => text)).toEqual(['Mais repetidos primeiro', 'Mais recentes primeiro']);
  expect(order().value).toBe('most_repeated');
  await userEvent.click(button('Seguinte'));
  await screen.findByText('Página 2 de 3');
  await userEvent.selectOptions(order(), 'newest');
  await screen.findByText('Página 1 de 3');
  expect(answers.page.mock.calls.map(([, offset, , sent]) => [offset, sent])).toEqual([
    [0, 'most_repeated'],
    [50, 'most_repeated'],
    [0, 'newest'],
  ]);
  // She is still at the choice.
  expect(document.activeElement).toBe(order());
  await userEvent.click(button('Seguinte'));
  await screen.findByText('Página 2 de 3');
  expect(answers.page).toHaveBeenLastCalledWith(50, 50, 'Ainda por ver', 'newest');
});

test('other lists have no order to choose, and send none', async () => {
  open('/movimentos?category_id=Supermercado');
  await rowsOf(copy.list.heading);
  expect(screen.queryByRole('combobox', { name: 'Ordenar por' })).toBeNull();
  expect(answers.page).toHaveBeenCalledExactlyOnceWith(50, 0, 'Supermercado');
});

test('categories that arrive late, after a failure, bring the order with them', async () => {
  answers.categories.mockImplementationOnce(problem);
  movements = uncategorized(3);
  open(FILTERED);
  await screen.findByRole('alert');
  await rowsOf(copy.list.heading);
  expect(answers.page).toHaveBeenLastCalledWith(50, 0, 'Ainda por ver');
  await userEvent.click(button(messages.errors.retry));
  await screen.findByRole('combobox', { name: 'Ordenar por' });
  expect(answers.page).toHaveBeenLastCalledWith(50, 0, 'Ainda por ver', 'most_repeated');
});

test('SP-016/TC-2: a list that changed elsewhere between two pages starts again, and she is told', async () => {
  movements = many(140);
  open();
  await rowsOf(copy.list.heading);
  movements = movements.slice(20);
  await userEvent.click(button('Seguinte'));
  await screen.findByText(copy.takenBack.changedElsewhere);
  expect(screen.getByText('Página 1 de 3')).toBeDefined();
  expect((await rowsOf(copy.list.heading))[0]![1]).toBe('MOVIMENTO 21');
  expect(document.activeElement).toBe(listHeading());
  await waitFor(() => expect(answers.summary).toHaveBeenCalledTimes(2));
  // From here on every movement is seen once.
  const seen = (await rowsOf(copy.list.heading)).map((row) => row[1]);
  for (const page of ['Página 2 de 3', 'Página 3 de 3']) {
    await userEvent.click(button('Seguinte'));
    await screen.findByText(page);
    seen.push(...(await rowsOf(copy.list.heading)).map((row) => row[1]));
  }
  expect(seen).toEqual(movements.map(({ description }) => description));
  expect(screen.queryByText(copy.takenBack.changedElsewhere)).toBeNull();

  // Backwards too.
  movements = movements.slice(1);
  await userEvent.click(button('Anterior'));
  await screen.findByText('Página 1 de 3');
});

test('SP-016 Behavior 5: a page read again after a correction stays where it is', async () => {
  drawing.plain = true;
  movements = uncategorized(120);
  open(FILTERED);
  await rowsOf(copy.list.heading);
  await userEvent.click(button('Seguinte'));
  await screen.findByText('Página 2 de 3');
  await userEvent.selectOptions(select('MOVIMENTO 60'), 'Supermercado');
  await screen.findByRole('dialog');
  await decline();
  await screen.findByText('119 movimentos');
  expect(screen.getByText('Página 2 de 3')).toBeDefined();
  // Her own change is not one made elsewhere.
  await userEvent.click(button('Seguinte'));
  await screen.findByText('Página 3 de 3');
  expect(screen.queryByText(copy.takenBack.changedElsewhere)).toBeNull();
});

/** What is on the screen now, and what the pager says. */
const shownIds = () =>
  [...document.querySelectorAll<HTMLElement>('[data-movement]')].map(({ dataset }) => dataset.movement!);
const { takenBack } = copy;
/** Three places with the same number of movements, by place. */
const threePlaces = (each: number) =>
  ['AAA', 'BBB', 'CCC'].flatMap((place) =>
    Array.from({ length: each }, (_, index) => ({
      ...movement(0, -100, 'Ainda por ver', `LOJA ${place} ${index + 1}`),
      id: `${place}-${index + 1}`,
    })),
  );
/** Found by its identifier: to work out the names of fifty lists at each look takes longer than the walk. */
const correctFirst = async () => {
  const first = document.querySelector<HTMLSelectElement>('[data-movement]')!;
  const id = first.dataset.movement!;
  await userEvent.selectOptions(first, 'Supermercado');
  await screen.findByRole('dialog');
  await decline();
  await waitFor(() => expect(shownIds()).not.toContain(id));
  await waitFor(() => expect(screen.getByRole('table', { name: 'Movimentos' }).getAttribute('aria-busy')).toBeNull());
};
const leftIn = (period: string) =>
  movements
    .filter(({ category_id, movement_date }) => category_id === 'Ainda por ver' && movement_date.startsWith(period))
    .map(({ id }) => id);
const goOn = async () => {
  await userEvent.click(button('Seguinte'));
  await rowsOf(copy.list.heading);
};
const byDate = async () => {
  await userEvent.selectOptions(screen.getByRole('combobox', { name: 'Ordenar por' }), 'newest');
  await waitFor(() => expect(answers.page).toHaveBeenLastCalledWith(50, 0, 'Ainda por ver', 'newest'));
  await rowsOf(copy.list.heading);
};
/** "Seguinte" until every movement left was on the screen, or there is no more. */
async function walkToTheEnd(met: readonly string[], leftToDo = () => leftIn('2026')) {
  const seen = new Set([...met, ...shownIds()]);
  while (!button('Seguinte').disabled && leftToDo().some((id) => !seen.has(id))) {
    await goOn();
    shownIds().forEach((id) => seen.add(id));
  }
  expect(leftToDo().filter((id) => !seen.has(id))).toEqual([]);
}

test('SP-018/TC-1: "Mais repetidos primeiro", one correction on each page: always forward, and nothing is skipped', async () => {
  drawing.plain = true;
  movements = threePlaces(60);
  open(FILTERED);
  await rowsOf(copy.list.heading);
  const met: string[] = [];
  for (const [index, first] of ['AAA-1', 'BBB-1', 'CCC-1'].entries()) {
    const before = shownIds();
    expect(before[0]).toBe(first);
    met.push(...before);
    await correctFirst();
    // The others stay in their places while she works on them.
    expect(shownIds()).toEqual(before.slice(1));
    expect(screen.getByText(`${179 - index} movimentos`)).toBeDefined();
    await goOn();
    expect(notices()).toEqual([]);
    expect(document.activeElement).toBe(listHeading());
  }
  await walkToTheEnd(met);
  expect(notices()).toEqual([]);
});

test('SP-018 Behavior 1: the place of the page can be any, "Anterior" goes back 50 from it, without a message', async () => {
  drawing.plain = true;
  movements = threePlaces(60);
  open(FILTERED);
  await rowsOf(copy.list.heading);
  await byDate();
  await goOn();
  await screen.findByText('Página 2 de 4');
  await userEvent.selectOptions(select('LOJA AAA 60'), 'Supermercado');
  await screen.findByRole('dialog');
  answers.create.mockImplementationOnce(() => {
    for (let id = 1; id < 31; id += 1) store(`AAA-${id}`, 'Supermercado');
    return json(201, outcome(30));
  });
  const before = shownIds();
  await userEvent.click(button('Criar regra'));
  await screen.findByText('149 movimentos');
  await rowsOf(copy.list.heading);
  // Thirty went from before the page: the rows are where they were, now from place 20.
  expect(shownIds()).toEqual(before);
  expect(screen.getByText('Página 2 de 4')).toBeDefined();
  await goOn();
  expect(notices()).toEqual(['Regra «MOVIMENTO» → Supermercado criada. 30 movimentos foram alterados.']);
  expect(shownIds()[0]).toBe('BBB-42');
  await userEvent.click(button('Anterior'));
  await screen.findByText('Página 2 de 4');
  await rowsOf(copy.list.heading);
  await userEvent.click(button('Anterior'));
  await screen.findByText('Página 1 de 3');
  expect(button('Anterior').disabled).toBe(true);
  expect(notices()).toHaveLength(1);
});

test('SP-018 Behavior 1: what a rule undone brings back behind her: "Seguinte" goes there and says why', async () => {
  drawing.plain = true;
  movements = uncategorized(180);
  open(FILTERED);
  await rowsOf(copy.list.heading);
  await byDate();
  const met = shownIds();
  await userEvent.selectOptions(select('MOVIMENTO 1'), 'Supermercado');
  await screen.findByRole('dialog');
  const taken = Array.from({ length: 20 }, (_, index) => String(index + 52));
  answers.create.mockImplementationOnce(() => {
    taken.forEach((id) => store(id, 'Supermercado'));
    return json(201, outcome(20));
  });
  met.push(...shownIds());
  await userEvent.click(button('Criar regra'));
  await screen.findByText('159 movimentos');
  await rowsOf(copy.list.heading);
  await goOn();
  met.push(...shownIds());
  answers.undo.mockImplementationOnce(() => {
    taken.forEach((id) => store(id, 'Ainda por ver'));
    return json(200, { changed_count: 20 });
  });
  await userEvent.click(button('Anular regra'));
  await screen.findByText('179 movimentos');
  await rowsOf(copy.list.heading);
  await goOn();
  await said(takenBack.changedHere);
  expect(document.querySelector('.notice [role="status"]')!.textContent).toContain(takenBack.changedHere);
  expect(document.activeElement).toBe(listHeading());
  expect(shownIds()[0]).toBe('52');
  await walkToTheEnd(met);
});

test.each(['late', 'failed'] as const)('SP-018/TC-5: "Seguinte" pressed when the list read again is %s: nothing skipped, nobody else blamed', async (reading) => {
  drawing.plain = true;
  movements = uncategorized(120);
  open(FILTERED);
  await rowsOf(copy.list.heading);
  await byDate();
  const met = shownIds();
  await userEvent.selectOptions(select('MOVIMENTO 1'), 'Supermercado');
  await screen.findByRole('dialog');
  await waitFor(() => expect(screen.queryByRole('combobox', { name: 'Categoria de MOVIMENTO 1' })).toBeNull());
  answers.create.mockImplementationOnce(() => {
    for (let id = 2; id < 12; id += 1) store(String(id), 'Supermercado');
    return json(201, outcome(10));
  });
  answers.page.mockImplementationOnce(() => (reading === 'late' ? new Promise(() => {}) : problem()));
  await userEvent.click(button('Criar regra'));
  await said('Regra «MOVIMENTO» → Supermercado criada. 10 movimentos foram alterados.');
  if (reading === 'failed') await screen.findByRole('alert');
  met.push(...shownIds());
  await goOn();
  await waitFor(() => expect(shownIds()[0]).toBe('52'));
  expect(notices()).toHaveLength(1);
  expect(leftIn('2026')).toHaveLength(109);
  await walkToTheEnd(met);
});

test('SP-018/TC-5: a rule accepted while the page is still being read: nobody else is blamed', async () => {
  drawing.plain = true;
  movements = uncategorized(120);
  open(FILTERED);
  await rowsOf(copy.list.heading);
  await byDate();
  // The reading after the correction sees the rule before the screen knows of it.
  let arrive!: () => void;
  answers.page.mockReturnValueOnce(
    new Promise((resolve) => {
      arrive = () => {
        const left = movements.filter(({ category_id }) => category_id === 'Ainda por ver');
        resolve(json(200, { items: left, total_count: left.length, sum_cents: 0 }));
      };
    }),
  );
  await userEvent.selectOptions(select('MOVIMENTO 1'), 'Supermercado');
  await screen.findByRole('dialog');
  let created!: (answer: Response) => void;
  answers.create.mockImplementationOnce(() => {
    for (let id = 2; id < 12; id += 1) store(String(id), 'Supermercado');
    return new Promise((resolve) => (created = resolve));
  });
  await userEvent.click(button('Criar regra'));
  arrive();
  await screen.findByText('109 movimentos');
  created(json(201, outcome(10)));
  await said('Regra «MOVIMENTO» → Supermercado criada. 10 movimentos foram alterados.');
  await rowsOf(copy.list.heading);
  await goOn();
  expect(notices()).toHaveLength(1);
});

test.each([
  ['late', 'Seguinte'],
  ['late', 'Anterior'],
  ['failed', 'Seguinte'],
  ['failed', 'Anterior'],
] as const)('SP-018/TC-4: another order chosen, its reading %s: "%s" reads its first page', async (reading, turn) => {
  drawing.plain = true;
  movements = uncategorized(180);
  open(FILTERED);
  await rowsOf(copy.list.heading);
  await goOn();
  await screen.findByText('Página 2 de 4');
  answers.page.mockImplementationOnce(() => (reading === 'late' ? new Promise(() => {}) : problem()));
  await userEvent.selectOptions(screen.getByRole('combobox', { name: 'Ordenar por' }), 'newest');
  if (reading === 'failed') await screen.findByRole('alert');
  await userEvent.click(button(turn));
  await screen.findByText('Página 1 de 4');
  expect(answers.page).toHaveBeenLastCalledWith(50, 0, 'Ainda por ver', 'newest');
  expect(shownIds()[0]).toBe('1');
  expect(notices()).toEqual([]);
});

test('a movement eliminated in another window: said, without asking to try again, and the list is read again', async () => {
  open();
  await rowsOf(copy.list.heading);
  movements = movements.slice(0, 3);
  answers.correct.mockImplementationOnce(() =>
    json(404, { type: 'about:blank', title: '', status: 404, code: 'not_found' }),
  );
  await userEvent.selectOptions(select('MOVIMENTO 4'), 'Supermercado');
  await said('Este movimento já foi eliminado. A lista foi lida de novo.');
  await screen.findByText('3 movimentos');
  expect(screen.queryByText('MOVIMENTO 4')).toBeNull();
  expect(answers.summary).toHaveBeenCalledTimes(2);
  expect(screen.queryByRole('dialog')).toBeNull();
});

test('a category eliminated in another window: it is the category that is gone, and it is not offered again', async () => {
  open();
  await rowsOf(copy.list.heading);
  answers.categories.mockImplementation(() => json(200, CATEGORIES.filter(({ id }) => id !== 'Supermercado')));
  answers.correct.mockImplementationOnce(() =>
    json(404, { type: 'about:blank', title: '', status: 404, code: 'not_found' }),
  );
  await userEvent.selectOptions(select('MOVIMENTO 4'), 'Supermercado');
  await said('Essa categoria já não existe: foi eliminada noutra janela. O movimento ficou como estava. Escolha outra categoria.');
  expect(select('MOVIMENTO 4').selectedOptions[0]!.textContent).toBe('Ainda por ver');
  expect([...select('MOVIMENTO 4').options].map(({ value }) => value)).not.toContain('Supermercado');
  expect(screen.queryByText(copy.category.gone)).toBeNull();
});

test('after "Anular regra" the movement corrected goes back to what has no category', async () => {
  movements = uncategorized(5);
  open(FILTERED);
  await rowsOf(copy.list.heading);
  await userEvent.selectOptions(select('MOVIMENTO 3'), 'Supermercado');
  await userEvent.click(await screen.findByRole('button', { name: 'Criar regra' }));
  await userEvent.click(await screen.findByRole('button', { name: 'Anular regra' }));
  await said(
    'O movimento que corrigiu, «MOVIMENTO 3», mantém a categoria que escolheu, «Supermercado». Se também estava errada, devolva-o a «Ainda por ver».',
  );
  expect(screen.queryByRole('combobox', { name: 'Categoria de MOVIMENTO 3' })).toBeNull();
  await userEvent.click(button('Devolver o movimento'));
  await said('O movimento «MOVIMENTO 3» voltou a «Ainda por ver».');
  expect(answers.correct).toHaveBeenLastCalledWith('3', 'Ainda por ver');
  await waitFor(() => expect(select('MOVIMENTO 3')).toBeDefined());
  expect(await rowsOf(copy.list.heading)).toHaveLength(5);
  expect(document.activeElement).toBe(listHeading());
});

const accountSelect = () => screen.getByRole<HTMLSelectElement>('combobox', { name: 'Conta' });
/** A checking account with the bill of the card, and the card. */
function twoAccounts() {
  accounts = [
    { ...account(3), id: 'cartão', name: 'Cartão <i>B</i>', type: 'credit_card' },
    { ...account(4), id: 'Conta' },
  ];
  const ofCard = (id: number, cents: number, category: string): Transaction => ({
    ...movement(id, cents, category),
    account_id: 'cartão',
    account_name: 'Cartão <i>B</i>',
  });
  movements = [...movements, ofCard(5, -2000, 'Supermercado'), ofCard(6, 30000, 'Cartão'), ofCard(7, -500, 'Ainda por ver')];
}

test('S-005/AC-9: the account in each row; one account limits the list and the summary, and stays in the address', async () => {
  twoAccounts();
  open();
  expect((await rowsOf(copy.list.heading)).map((row) => row[2])).toEqual([...Array(4).fill('Conta'), ...Array(3).fill('Cartão <i>B</i>')]);
  expect([...accountSelect().options].map(({ text }) => text)).toEqual(['Todas as contas', 'Cartão <i>B</i>', 'Conta']);
  expect(accountSelect().value).toBe('');
  expect(answers.account.mock.calls.sort()).toEqual([['list', null], ['summary', null]]);

  answers.account.mockClear();
  await userEvent.selectOptions(accountSelect(), 'cartão');
  await screen.findByText('3 movimentos');
  expect(answers.account.mock.calls.sort()).toEqual([['list', 'cartão'], ['summary', 'cartão']]);
  expect((await rowsOf(copy.list.heading)).map((row) => row[1])).toEqual(['MOVIMENTO 5', 'MOVIMENTO 6', 'MOVIMENTO 7']);
  // She is still at the choice.
  expect(document.activeElement).toBe(accountSelect());
});

test('SP-011/TC-5: a category of the summary leads to its movements in the account chosen; "Mostrar todos" keeps the account', async () => {
  twoAccounts();
  open('/movimentos?account_id=cart%C3%A3o');
  expect(await rowsOf(copy.list.heading)).toHaveLength(3);
  expect(accountSelect().value).toBe('cartão');
  const link = () => screen.getByRole('link', { name: 'Supermercado' });
  expect(link().getAttribute('href')).toBe('/movimentos?category_id=Supermercado&account_id=cart%C3%A3o');
  await userEvent.click(link());
  await screen.findByText('1 movimento');
  expect((await rowsOf(copy.list.heading)).map((row) => row[1])).toEqual(['MOVIMENTO 5']);
  expect(document.querySelector('.filter p')!.textContent).toBe('Só a categoria «Supermercado»');
  expect(document.activeElement).toBe(listHeading());
  // The same link again brings her back to the list.
  link().focus();
  await userEvent.click(link());
  await waitFor(() => expect(document.activeElement).toBe(listHeading()));

  const all = screen.getByRole('link', { name: 'Mostrar todos os movimentos' });
  expect(all.getAttribute('href')).toBe('/movimentos?account_id=cart%C3%A3o');
  await userEvent.click(all);
  await screen.findByText('3 movimentos');
  // All the accounts, with the category that was chosen.
  await userEvent.click(link());
  await screen.findByText('1 movimento');
  await userEvent.selectOptions(accountSelect(), '');
  await screen.findByText('2 movimentos');
  expect((await rowsOf(copy.list.heading)).map((row) => row[1])).toEqual([
    'COMPRA <b>CONTINENTE</b> MATOSINHOS',
    'MOVIMENTO 5',
  ]);
});

test('SP-011/TC-4: why the bill of the card is not counted, before and after there is a card with movements', async () => {
  accounts = [account(4), { ...account(0), id: 'cartão', name: 'Cartão', type: 'credit_card' }];
  open();
  await waitFor(() => expect(apart()).toContain(internal.cardMissing));
  expect(apart()).toContain(internal.why);
  // The card is imported.
  twoAccounts();
  await importEnds();
  await waitFor(() => expect(apart()).toContain(internal.cardThere));
  expect(apart()).not.toContain(internal.cardMissing);
  // No older bill: nothing is said about one.
  expect(apart()).toHaveLength(5);
});

test.each([
  [1, '1 pagamento do cartão (300,00 €) é de antes de 04/03/2026: faltam as compras que pagou.'],
  [8, '8 pagamentos do cartão (300,00 €) são de antes de 04/03/2026: faltam as compras desses meses.'],
])('QA 3: %i older bills, only when the summary gives them: how many, how much, and what is missing', async (transaction_count, text) => {
  twoAccounts();
  summary = {
    ...summary,
    older_card_payments: {
      card_account_id: 'cartão',
      card_account_name: 'Cartão <i>B</i>',
      card_first_movement_date: '2026-03-04',
      transaction_count,
      total_cents: 30000,
    },
  };
  open();
  await screen.findByText(internal.heading);
  expect(apart().at(-2)).toBe(text.replace(' €', '\u00a0€'));
  expect(screen.queryByRole('alert')).toBeNull();
});

test('SP-018 Behavior 1: over 1 000 movements, "Seguinte" after a correction whose reading fails: said, she stays, and tries again', async () => {
  drawing.plain = true;
  movements = uncategorized(1200);
  open(FILTERED);
  await rowsOf(copy.list.heading);
  await byDate();
  await userEvent.selectOptions(select('MOVIMENTO 1'), 'Supermercado');
  await screen.findByRole('dialog');
  await decline();
  await rowsOf(copy.list.heading);
  answers.page.mockImplementation(problem);
  await userEvent.selectOptions(select('MOVIMENTO 2'), 'Supermercado');
  await screen.findByRole('dialog');
  await decline();
  await screen.findByRole('alert');
  const stays = shownIds();
  await userEvent.click(button('Seguinte'));
  await waitFor(() => expect(screen.getByRole('alert').textContent).toContain(messages.errors.unexpected));
  expect(shownIds()).toEqual(stays);
  answers.page.mockImplementation((limit, offset) => {
    const left = movements.filter(({ category_id }) => category_id === 'Ainda por ver');
    return json(200, { items: left.slice(offset, offset + limit), total_count: left.length, sum_cents: 0 });
  });
  await userEvent.click(button(messages.errors.retry));
  // 52 came up to the page and was never on the screen: it is where she goes on.
  await waitFor(() => expect(shownIds()[0]).toBe('52'));
  expect(screen.queryByRole('alert')).toBeNull();
});

test('S-005/AC-7: "Não contabilizado" follows the category of the row', async () => {
  open();
  await rowsOf(copy.list.heading);
  expect(screen.getAllByText('Não contabilizado')).toHaveLength(1);
  await userEvent.selectOptions(select('MOVIMENTO 4'), 'Cartão');
  await waitFor(() => expect(screen.getAllByText('Não contabilizado')).toHaveLength(2));
});

test('SP-018 Behavior 1 and 3: another account starts the list at its first page, also when its reading failed', async () => {
  twoAccounts();
  movements = [...many(120), ...movements.filter(({ account_id }) => account_id === 'cartão')];
  open();
  await rowsOf(copy.list.heading);
  await goOn();
  await screen.findByText('Página 2 de 3');
  answers.page.mockImplementationOnce(problem);
  answers.summary.mockImplementationOnce(problem);
  await userEvent.selectOptions(accountSelect(), 'Conta');
  await screen.findAllByRole('alert');
  // The totals of all the accounts do not stay under the name of one.
  await waitFor(() => expect(screen.queryByText(copy.summary.balance)).toBeNull());
  await userEvent.click(button('Seguinte'));
  await screen.findByText('Página 1 de 3');
  expect(answers.account).toHaveBeenLastCalledWith('list', 'Conta');
  expect(answers.page).toHaveBeenLastCalledWith(50, 0, null);
});

test.each([
  ['an account without movements', 'account_id=nova', copy.list.noneInAccount, 'Importar ficheiro'],
  ['a category that the account does not have', 'account_id=nova&category_id=Cart%C3%A3o', copy.list.noneInCategoryAndAccount, copy.list.showAll],
  ['nothing left to categorize there', 'account_id=nova&category_id=Ainda%20por%20ver', copy.list.allCategorizedInAccount, copy.list.showAll],
])('nothing to show: %s', async (_what, query, text, action) => {
  accounts = [account(4), { ...account(0), id: 'nova', name: 'Nova' }];
  open(`/movimentos?${query}`);
  await screen.findByText(text);
  expect(within(document.querySelector<HTMLElement>('.empty')!).getByRole('link', { name: action })).toBeDefined();
  expect(accountSelect().value).toBe('nova');
});

test('an account of the address that is not there: the choice says so, and all of them are one step away', async () => {
  open('/movimentos?account_id=antiga');
  await screen.findByText(copy.list.noneInAccount);
  expect(accountSelect().selectedOptions[0]!.text).toBe(copy.account.unknown);
  await userEvent.selectOptions(accountSelect(), '');
  await screen.findByText('4 movimentos');
});

const MARCH = 'from=2026-03&to=2026-03';
/** Two months, two accounts and a place that repeats. */
function twoMonths() {
  twoAccounts();
  movements = [
    { ...movement(1, 150000, 'Salário'), movement_date: '2026-04-01' },
    movement(2, -1000, 'Ainda por ver', 'CAFE 11 CENTRAL'),
    movement(3, -250, 'Supermercado', 'CAFE 22 CENTRAL'),
    { ...movement(4, -300, 'Supermercado', 'LOJA'), account_id: 'cartão', account_name: 'Cartão' },
    movement(5, 5000, 'Ainda por ver'),
    movement(6, -9900, 'Cartão'),
  ];
}
const limitedTo = () => document.querySelector('.filter__limits')?.textContent;
const total = () => document.querySelector('.filter__sum')!.textContent;
const sumIs = (text: string) => `Total destes movimentos: ${euros(text)}`;

test.each([
  ['receitas', 'counted_as=income', 'março de 2026 · Receitas', '50,00 €', 1],
  // As in "Despesas": what was spent is positive.
  ['despesas', 'counted_as=spending', 'março de 2026 · Despesas', '15,50 €', 3],
  ['a diferença', 'counted_as=counted', 'março de 2026 · Receitas e despesas', '34,50 €', 4],
  ['uma categoria', 'category_id=Supermercado', 'março de 2026 · Supermercado', '5,50 €', 2],
  ['uma categoria de uma conta', 'category_id=Supermercado&account_id=cart%C3%A3o', 'março de 2026 · Supermercado · Cartão <i>B</i>', '3,00 €', 1],
  ['por categorizar, saídas', 'category_id=Ainda%20por%20ver&direction=out', 'março de 2026 · Ainda por ver · Saídas', '10,00 €', 1],
  ['por categorizar, entradas', 'category_id=Ainda%20por%20ver&direction=in', 'março de 2026 · Ainda por ver · Entradas', '50,00 €', 1],
  ['por categorizar', 'category_id=Ainda%20por%20ver', 'março de 2026 · Ainda por ver', '40,00 €', 2],
  ['compromissos fixos', 'counted_as=spending&fixed_commitment=true', 'março de 2026 · Compromissos fixos', '0,00 €', 0],
  ['outras despesas', 'counted_as=spending&fixed_commitment=false', 'março de 2026 · Outras despesas', '15,50 €', 3],
  ['um grupo', `group_id=${GROUP}&direction=out&counted_as=counted`, 'março de 2026 · Movimentos como «CAFE 11 CENTRAL»', '12,50 €', 2],
])('SP-012 Behavior 7, SP-012/TC-4: %s: what the list is limited to, and its total', async (_figure, query, words, sum, count) => {
  twoMonths();
  open(`/movimentos?${MARCH}&${query}`);
  await waitFor(() => expect(limitedTo()).toBe(words));
  expect(total()).toBe(sumIs(sum));
  expect(screen.getByText(count === 1 ? '1 movimento' : `${count} movimentos`)).toBeDefined();
  // "Resumo" speaks of everything: neither shown nor asked for.
  expect(screen.queryByText(copy.summary.heading)).toBeNull();
  expect(answers.summary).not.toHaveBeenCalled();
  const accountId = new URLSearchParams(query).get('account_id');
  const account = accountId === null ? '' : `account_id=${encodeURIComponent(accountId)}`;
  expect(screen.getByRole('link', { name: 'Voltar ao relatório' }).getAttribute('href')).toBe(
    `/relatorio?month=2026-03${account && `&${account}`}`,
  );
  expect(screen.getAllByRole('link', { name: 'Mostrar todos os movimentos' }).map((link) => link.getAttribute('href'))).toEqual([
    `/movimentos${account && `?${account}`}`,
  ]);
});

test('SP-012 Behavior 7: a range has no month to go back to, and says both', async () => {
  twoMonths();
  open('/movimentos?from=2025-04&to=2026-03');
  await waitFor(() => expect(limitedTo()).toBe('de abril de 2025 a março de 2026'));
  expect(screen.queryByRole('link', { name: 'Voltar ao relatório' })).toBeNull();
});

test('SP-012 Behavior 7: a correction that takes a movement out changes the total; the name of the group stays', async () => {
  twoMonths();
  open(`/movimentos?${MARCH}&group_id=${GROUP}&direction=out&counted_as=counted`);
  await waitFor(() => expect(total()).toBe(sumIs('12,50 €')));
  await userEvent.selectOptions(select('CAFE 11 CENTRAL'), 'Cartão');
  await screen.findByRole('dialog');
  await decline();
  await waitFor(() => expect(total()).toBe(sumIs('2,50 €')));
  expect(limitedTo()).toBe('março de 2026 · Movimentos como «CAFE 11 CENTRAL»');
  expect((await rowsOf(copy.list.heading)).map((row) => row[1])).toEqual(['CAFE 22 CENTRAL']);
});

test('SP-012 Behavior 7: a category alone keeps the summary, and has its total', async () => {
  open('/movimentos?category_id=Supermercado');
  await rowsOf(copy.list.heading);
  await screen.findByText(copy.summary.heading);
  expect(total()).toBe(sumIs('1 660,00 €'));
  expect(screen.queryByRole('link', { name: 'Voltar ao relatório' })).toBeNull();
});

test('SP-012 Behavior 7: another account keeps the other limits; "Mostrar todos" brings the summary back', async () => {
  twoMonths();
  open(`/movimentos?${MARCH}&counted_as=spending`);
  await waitFor(() => expect(total()).toBe(sumIs('15,50 €')));
  await userEvent.selectOptions(accountSelect(), 'cartão');
  await waitFor(() => expect(total()).toBe(sumIs('3,00 €')));
  expect(limitedTo()).toBe('março de 2026 · Despesas · Cartão <i>B</i>');
  expect(asked.get('from')).toBe('2026-03');
  await userEvent.click(screen.getByRole('link', { name: 'Mostrar todos os movimentos' }));
  await screen.findByText(copy.summary.heading);
  await waitFor(() => expect(document.querySelector('.filter')).toBeNull());
  expect(answers.account).toHaveBeenLastCalledWith('list', 'cartão');
});

test('SP-012 Behavior 7: the group is gone: said, with the way to everything', async () => {
  answers.page.mockImplementation(() => json(404, { type: 'about:blank', title: '', status: 404, code: 'not_found' }));
  open(`/movimentos?${MARCH}&group_id=${GROUP}&direction=out&counted_as=counted`);
  await screen.findByText('Este grupo já não existe: os movimentos dele foram eliminados.');
  expect(screen.queryByRole('alert')).toBeNull();
  expect(document.querySelector('.filter')).toBeNull();
  expect(screen.getByRole('link', { name: 'Mostrar todos os movimentos' }).getAttribute('href')).toBe('/movimentos');
});

test('SP-012 Behavior 7: a list limited to a month with nothing in it says so, and not that there is nothing at all', async () => {
  open('/movimentos?from=2025-01&to=2025-01');
  await screen.findByText('Não há movimentos nesta lista.');
  expect(limitedTo()).toBe('janeiro de 2025');
  cleanup();
  open('/movimentos?from=2025-01&to=2025-01&category_id=Ainda%20por%20ver');
  await screen.findByText('Todos os movimentos desta lista têm categoria.');
});

test('SP-012 Behavior 7: a value that is not accepted is ignored: everything is shown, with the summary', async () => {
  open('/movimentos?from=ontem&direction=both&counted_as=tudo&group_id=CAFE');
  expect(await rowsOf(copy.list.heading)).toHaveLength(4);
  await screen.findByText(copy.summary.heading);
  expect([...asked.keys()].sort()).toEqual(['limit', 'offset']);
});

test('SP-018 with a month: another limit starts at the first page; what has no category is walked to the end', async () => {
  movements = [...threePlaces(40), { ...movement(900, -100, 'Ainda por ver', 'DE FEVEREIRO'), movement_date: '2026-02-01' }];
  open(`${FILTERED}&${MARCH}`);
  const list = await rowsOf(copy.list.heading);
  expect(list).toHaveLength(50);
  expect(answers.page).toHaveBeenLastCalledWith(50, 0, 'Ainda por ver', 'most_repeated');
  expect(screen.getByLabelText(copy.order.label)).toBeDefined();
  await correctFirst();
  await walkToTheEnd([], () => leftIn('2026-03'));
  expect(leftIn('2026-02')).toEqual(['900']);
});
