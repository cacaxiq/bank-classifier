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

const copy = messages.transactions;
const euros = (text: string) => text.replaceAll(' ', '\u00a0');

/** Stands for the API, faithful to contracts/openapi.yaml. */
let accounts: Account[];
let movements: Transaction[];
let summary: Summary;
type Answer = Response | Promise<Response>;
const answers = {
  accounts: vi.fn<() => Answer>(),
  page: vi.fn<(limit: number, offset: number, categoryId: string | null, order?: string) => Answer>(),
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
  answers.summary.mockReset().mockImplementation(() => json(200, { ...summary, ...dated() }));
  answers.page.mockReset().mockImplementation((limit, offset, categoryId, order) => {
    const found = movements.filter(({ category_id }) => categoryId === null || category_id === categoryId);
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
        return answers.summary();
      case '/api/transactions':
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
  expect(
    screen.getByText(
      '1 movimento não conta nos totais: é um pagamento do cartão ou dinheiro entre as suas contas. ' +
        'As compras com o cartão ainda não aparecem aqui.',
    ),
  ).toBeDefined();
  expect(screen.getByText('1 movimento ainda não tem categoria. Já conta nos totais.')).toBeDefined();
  // What has no category yet looks different by its shape, whatever its name.
  const uncategorized = screen
    .getAllByText('Ainda por ver', { selector: '.category > span' })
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
  // Only what is shown is asked for: the dates come with the totals.
  expect(answers.page.mock.calls.map(([limit, offset]) => [limit, offset])).toEqual([[50, 0], [50, 50], [50, 100], [50, 50]]);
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
  expect(document.querySelector('.filter > p')!.textContent).toBe('Só a categoria «Ainda por ver»');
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
  expect(answers.page).toHaveBeenCalledExactlyOnceWith(50, 0, 'Ainda por ver', 'most_repeated');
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
  expect(screen.queryByRole('combobox')).toBeNull();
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
  await screen.findByText(copy.startedAgain.changedElsewhere);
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
  expect(screen.queryByText(copy.startedAgain.changedElsewhere)).toBeNull();

  // Backwards too.
  movements = movements.slice(1);
  await userEvent.click(button('Anterior'));
  await screen.findByText('Página 1 de 3');
});

test('SP-016 Behavior 5: a page read again after a correction stays where it is', async () => {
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
  expect(screen.queryByText(copy.startedAgain.changedElsewhere)).toBeNull();
});

/** What is on the screen now, and what the pager says. */
const shownIds = () =>
  [...document.querySelectorAll<HTMLElement>('[data-movement]')].map(({ dataset }) => dataset.movement!);
const { startedAgain } = copy;
/** Three places with the same number of movements, by place. */
const threePlaces = (each: number) =>
  ['AAA', 'BBB', 'CCC'].flatMap((place) =>
    Array.from({ length: each }, (_, index) => ({
      ...movement(0, -100, 'Ainda por ver', `LOJA ${place} ${index + 1}`),
      id: `${place}-${index + 1}`,
    })),
  );
const correctFirst = async () => {
  const description = document.querySelector('[data-movement]')!.closest('tr')!.querySelector('th')!.textContent!;
  await userEvent.selectOptions(select(description), 'Supermercado');
  await screen.findByRole('dialog');
  await decline();
  await waitFor(() => expect(screen.queryByRole('combobox', { name: `Categoria de ${description}` })).toBeNull());
  await waitFor(() => expect(screen.getByRole('table', { name: 'Movimentos' }).getAttribute('aria-busy')).toBeNull());
};
/** "Seguinte" until there is no more: every movement met since the last first page. */
async function walkToTheEnd() {
  let met = shownIds();
  for (;;) {
    const next = screen.queryByRole<HTMLButtonElement>('button', { name: 'Seguinte' });
    if (!next || next.disabled) {
      return met;
    }
    await userEvent.click(next);
    await rowsOf(copy.list.heading);
    met = notices().some((text) => Object.values(startedAgain).includes(text as never)) ? shownIds() : [...met, ...shownIds()];
  }
}

test('SP-006 Behavior 7: "Mais repetidos primeiro": a correction moves its set, and "Seguinte" skips nothing', async () => {
  movements = threePlaces(60);
  open(FILTERED);
  await rowsOf(copy.list.heading);
  await userEvent.click(button('Seguinte'));
  await screen.findByText('Página 2 de 4');
  const before = shownIds();
  await correctFirst();
  // The others stay in their places while she works on them.
  expect(shownIds()).toEqual(before.slice(1));
  expect(screen.getByText('179 movimentos')).toBeDefined();
  await userEvent.click(button('Seguinte'));
  await said(startedAgain.reordered);
  expect(screen.getByText('Página 1 de 4')).toBeDefined();
  // Announced, near the list, with the focus on its heading.
  expect(document.querySelector('.notice [role="status"]')!.textContent).toContain(startedAgain.reordered);
  expect(document.activeElement).toBe(listHeading());
  expect(shownIds()[0]).toBe('BBB-1');
  await userEvent.click(button('Seguinte'));
  await screen.findByText('Página 2 de 4');
  expect(notices()).toEqual([]);
  await userEvent.click(button('Anterior'));
  await screen.findByText('Página 1 de 4');
  const left = movements.filter(({ category_id }) => category_id === 'Ainda por ver').map(({ id }) => id);
  expect((await walkToTheEnd()).sort()).toEqual(left.sort());
});

test('a correction on the last page: "Seguinte" still goes on, to the first page', async () => {
  movements = threePlaces(40);
  open(FILTERED);
  await rowsOf(copy.list.heading);
  await userEvent.click(button('Seguinte'));
  await screen.findByText('Página 2 de 3');
  await userEvent.click(button('Seguinte'));
  await screen.findByText('Página 3 de 3');
  expect(button('Seguinte').disabled).toBe(true);
  await userEvent.selectOptions(select('LOJA CCC 21'), 'Supermercado');
  await screen.findByRole('dialog');
  await decline();
  await screen.findByText('119 movimentos');
  // CCC went after nobody: it was the last already.
  expect(button('Seguinte').disabled).toBe(true);
  await userEvent.click(button('Anterior'));
  await screen.findByText('Página 2 de 3');
  await userEvent.selectOptions(select('LOJA BBB 20'), 'Supermercado');
  await screen.findByRole('dialog');
  await decline();
  await screen.findByText('118 movimentos');
  await userEvent.click(button('Seguinte'));
  await screen.findByText('Página 3 de 3');
});

test('SP-006 Behavior 7: "Seguinte" pressed before the list was read again, or after that failed, skips nothing', async () => {
  for (const reading of ['late', 'failed'] as const) {
    cleanup();
    movements = uncategorized(120);
    open(FILTERED);
    await rowsOf(copy.list.heading);
    await userEvent.selectOptions(screen.getByRole('combobox', { name: 'Ordenar por' }), 'newest');
    await waitFor(() => expect(answers.page).toHaveBeenLastCalledWith(50, 0, 'Ainda por ver', 'newest'));
    await rowsOf(copy.list.heading);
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
    await userEvent.click(button('Seguinte'));
    await said(startedAgain.changedHere);
    const left = movements.filter(({ category_id }) => category_id === 'Ainda por ver').map(({ id }) => id);
    expect(left).toHaveLength(109);
    expect((await walkToTheEnd()).sort()).toEqual(left.sort());
  }
});

test('by date, a rule that takes movements of the pages before brings the list back to its start', async () => {
  movements = uncategorized(180);
  open(FILTERED);
  await rowsOf(copy.list.heading);
  await userEvent.selectOptions(screen.getByRole('combobox', { name: 'Ordenar por' }), 'newest');
  await waitFor(() => expect(answers.page).toHaveBeenLastCalledWith(50, 0, 'Ainda por ver', 'newest'));
  await rowsOf(copy.list.heading);
  await userEvent.click(button('Seguinte'));
  await screen.findByText('Página 2 de 4');
  await userEvent.selectOptions(select('MOVIMENTO 60'), 'Supermercado');
  await screen.findByRole('dialog');
  answers.create.mockImplementationOnce(() => {
    for (let id = 1; id < 31; id += 1) store(String(id), 'Supermercado');
    return json(201, outcome(30));
  });
  await userEvent.click(button('Criar regra'));
  await screen.findByText('149 movimentos');
  await userEvent.click(button('Seguinte'));
  await said(startedAgain.changedHere);
  const left = movements.filter(({ category_id }) => category_id === 'Ainda por ver').map(({ id }) => id);
  expect((await walkToTheEnd()).sort()).toEqual(left.sort());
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
