import { cleanup, render, screen, waitFor, within } from '@testing-library/react';
import userEvent from '@testing-library/user-event';
import { MemoryRouter, Route, Routes, useLocation } from 'react-router';
import { afterEach, beforeAll, beforeEach, expect, test } from 'vitest';
import { answerWith } from '../../gallery/fake-api';
import { applyRule, CARD, CHECKING, idOf, movementsOver, previewOver, REPORT_CATEGORIES, reportsOver, type Row } from '../../gallery/report-data';
import { Shell } from '../components/Shell';
import { messages } from '../messages';
import { GroupScreen } from './GroupScreen';
import { GROUP_PATH, GROUPS_PATH } from './groups/address';
import { GroupsScreen } from './GroupsScreen';
import { TransactionsScreen } from './TransactionsScreen';

const copy = messages.groups;
const CARD_ID = '00000000-0000-4000-8000-00000000000a';
const ACCOUNTS = [
  { id: CARD_ID, name: 'Cartão', type: 'credit_card' as const },
  { id: CHECKING, name: 'Conta à ordem', type: 'checking' as const },
].map((one) => ({ ...one, has_mapping: true, transaction_count: 1 }));

type Entry = [date: string, place: string, cents: number, category: string, kind: Row['kind'], account?: string];
const rowOf = ([date, place, cents, category, kind, account = CARD_ID]: Entry): Row => ({
  month: date.slice(0, 7),
  day: Number(date.slice(8)),
  place,
  cents,
  category,
  kind,
  account,
});
const NONE = 'Por categorizar';
const START: Entry[] = [
  ['2026-03-03', 'COMPRA 1234 PINGO DOCE GAIA', -2000, NONE, 'uncategorized'],
  ['2026-03-10', 'COMPRA 9876 PINGO DOCE GAIA', -3550, NONE, 'uncategorized'],
  ['2026-02-17', 'COMPRA 5521 PINGO DOCE GAIA', -1200, NONE, 'uncategorized'],
  ['2026-03-12', 'CAFE CENTRAL', -120, 'Restauração', 'spending'],
  ['2026-03-13', 'CAFE CENTRAL', -130, 'Supermercado', 'spending'],
  ['2026-01-20', 'SEGURO INVENTADO', -9000, 'Seguros', 'spending', CHECKING],
  ['2026-03-01', 'TRF ORDENADO EMPRESA X', 150_000, 'Salário', 'income', CHECKING],
  ['2026-03-05', 'PAGAMENTO CARTAO DE CREDITO', -30_000, 'Pagamento do cartão de crédito', 'internal_transfer', CHECKING],
];

beforeAll(() => {
  // jsdom has no dialogs of its own.
  HTMLDialogElement.prototype.showModal ??= function (this: HTMLDialogElement) {
    this.open = true;
  };
  HTMLDialogElement.prototype.close ??= function (this: HTMLDialogElement) {
    this.open = false;
  };
});
let rows: Row[];
let asked: string[];
/** What was sent with each rule, before it is created and to create it. */
let sent: { group?: unknown }[];
let refuse: ((address: string) => boolean) | undefined;
const original = window.fetch;
beforeEach(() => {
  asked = [];
  sent = [];
  refuse = undefined;
});
afterEach(() => {
  cleanup();
  window.fetch = original;
});

function Address() {
  const { pathname, search } = useLocation();
  return <p data-testid="address">{pathname + search}</p>;
}
function open(address = '/grupos', start: Entry[] = START) {
  rows = start.map(rowOf);
  let before: Row[] = [];
  answerWith({
    accounts: ACCOUNTS,
    categories: REPORT_CATEGORIES,
    reports: (report, query) => reportsOver(rows)(report, query),
    transactions: (query) => movementsOver(rows)(query),
    onPreview: (input) => previewOver(rows, input),
    onRule: (rule) => {
      before = rows.map((row) => ({ ...row }));
      return applyRule(rows, rule);
    },
  });
  const answer = window.fetch;
  window.fetch = async (to, options) => {
    asked.push(String(to));
    if (String(to).startsWith('/api/rules') && options?.body) {
      sent.push(JSON.parse(String(options.body)));
    }
    if (refuse?.(String(to))) {
      return new Response('{}', { status: 500 });
    }
    if (options?.method === 'DELETE') {
      // The rule undone gives back what it took.
      rows = before;
    }
    return answer(to, options);
  };
  render(
    <MemoryRouter initialEntries={[address]}>
      <Shell>
        <Routes>
          <Route path={GROUPS_PATH} element={<GroupsScreen />} />
          <Route path={GROUP_PATH} element={<GroupScreen />} />
          <Route path="/movimentos" element={<TransactionsScreen />} />
        </Routes>
      </Shell>
      <Address />
    </MemoryRouter>,
  );
}
const address = () => screen.getByTestId('address').textContent;
const plain = (text: string | null) => text!.replaceAll('\u00a0', ' ');
const table = (name: string = copy.list.heading.out) => screen.findByRole('table', { name });
const lines = async (name?: string) =>
  within(await table(name))
    .getAllByRole('row')
    .slice(1)
    .map((row) => [...row.children].map((cell) => (cell.querySelector('select') ? copy.choose : plain(cell.textContent))));
const names = async () => (await lines()).map(([name]) => name);
const choice = (name: string) => screen.findByRole<HTMLSelectElement>('combobox', { name: `Escolher categoria para ${name}` });
const option = (name: string) => screen.getByRole('radio', { name });
const PLACE = 'COMPRA PINGO DOCE GAIA';
const link = (name: string) => screen.findByRole('link', { name });
const said = () => screen.getAllByRole('status').map(({ textContent }) => plain(textContent)).join(' ');

test('S-006/AC-1, AC-2, AC-5, AC-6: the groups of everything, the largest first, without internal transfers', async () => {
  open();
  expect(await lines()).toEqual([
    ['SEGURO INVENTADO', '1 movimento', '90,00 €', 'média 90,00 €', 'Seguros'],
    [PLACE, '3 movimentos', '67,50 €', 'média 22,50 €', copy.choose],
    ['CAFE CENTRAL', '2 movimentos', '2,50 €', 'média 1,25 €', 'várias'],
  ]);
  expect(option('Tudo')).toHaveProperty('checked', true);
  expect(option('Saídas')).toHaveProperty('checked', true);
  expect(screen.getByText('3 grupos')).toBeDefined();
  expect(document.title).toBe('Grupos · Classificador Bancário');
});

test('S-006/AC-3: a month, a range, an account and what came in, kept in the address', async () => {
  open();
  await table();
  await userEvent.click(option('Um mês'));
  await waitFor(() => expect(address()).toBe('/grupos?from=2026-03&to=2026-03'));
  await waitFor(async () => expect(await names()).toEqual([PLACE, 'CAFE CENTRAL']));
  expect((await lines())[0]!.slice(1, 3)).toEqual(['2 movimentos', '55,50 €']);
  expect(said()).toContain('Saídas, março de 2026: 2 grupos');
  await userEvent.selectOptions(screen.getByRole('combobox', { name: 'Mês' }), 'janeiro de 2026');
  await waitFor(async () => expect(await names()).toEqual(['SEGURO INVENTADO']));

  // A range begins at what is there: nothing changes until an end moves.
  await userEvent.click(option('Intervalo de meses'));
  const end = async (name: string) => (await screen.findByRole<HTMLSelectElement>('combobox', { name })).value;
  expect([await end('De'), await end('Até')]).toEqual(['2026-01', '2026-01']);
  await userEvent.selectOptions(screen.getByRole('combobox', { name: 'Até' }), 'fevereiro de 2026');
  await waitFor(async () => expect(await names()).toEqual(['SEGURO INVENTADO', PLACE]));
  expect(address()).toBe('/grupos?from=2026-01&to=2026-02');

  await userEvent.selectOptions(screen.getByRole('combobox', { name: 'Conta' }), 'Cartão');
  await waitFor(async () => expect(await names()).toEqual([PLACE]));
  expect(address()).toBe(`/grupos?from=2026-01&to=2026-02&account_id=${CARD_ID}`);
  await userEvent.click(option('Entradas'));
  expect(await screen.findByText('Não há movimentos neste período.')).toBeDefined();
  await userEvent.selectOptions(screen.getByRole('combobox', { name: 'Conta' }), 'Todas as contas');
  await userEvent.click(option('Tudo'));
  await waitFor(async () =>
    expect(await lines(copy.list.heading.in)).toEqual([
      ['TRF ORDENADO EMPRESA X', '1 movimento', '1 500,00 €', 'média 1 500,00 €', 'Salário'],
    ]),
  );
  expect(address()).toBe('/grupos?direction=in');
  expect(document.activeElement).toBe(option('Tudo'));
});

test('S-006/AC-7: from the row to the rule: filled in, what it changes first, then the whole group, and undone', async () => {
  open('/grupos?from=2026-03&to=2026-03');
  const select = await choice(PLACE);
  expect([...select.options].map(({ textContent }) => textContent)).not.toContain(NONE);
  await userEvent.selectOptions(select, 'Supermercado');
  const dialog = within(await screen.findByRole('dialog', { name: 'Criar uma regra?' }));
  expect(dialog.getByRole<HTMLInputElement>('textbox').value).toBe('PINGO DOCE GAIA');
  expect(dialog.getByRole('radio', { name: 'Saídas' })).toHaveProperty('checked', true);
  expect(dialog.getByText(PLACE)).toBeDefined();
  expect(dialog.getByText(copy.rule.beyond)).toBeDefined();
  expect(await dialog.findByText(/passam para a categoria/)).toBeDefined();
  expect(asked.filter((to) => to === '/api/rules')).toEqual([]);

  // No: nothing was changed, and she is where she was.
  await userEvent.click(dialog.getByRole('button', { name: 'Não criar regra' }));
  expect(asked.filter((to) => to === '/api/rules')).toEqual([]);
  expect((await choice(PLACE)).value).toBe('');
  expect(document.activeElement).toBe(await choice(PLACE));

  await userEvent.selectOptions(await choice(PLACE), 'Supermercado');
  await userEvent.click(await screen.findByRole('button', { name: 'Criar regra' }));
  expect(await screen.findByText(/criada\. 3 movimentos foram alterados\./)).toBeDefined();
  await waitFor(async () => expect((await lines())[0]).toEqual([PLACE, '2 movimentos', '55,50 €', 'média 27,75 €', 'Supermercado']));
  expect(document.activeElement).toBe(await link(PLACE));

  await userEvent.click(screen.getByRole('button', { name: 'Anular regra' }));
  expect((await screen.findByText(/anulada\./)).closest('.message')!.className).toContain('success');
  // No movement was corrected here.
  expect(screen.queryByText(/que corrigiu/)).toBeNull();
  expect(await choice(PLACE)).toBeDefined();
  expect(document.activeElement).toBe(screen.getByRole('heading', { name: copy.list.heading.out }));
  // SP-009/TC-1: nothing of a description in any address.
  expect([...asked, address()].filter((to) => /PINGO|DOCE|CAFE/i.test(decodeURIComponent(to!)))).toEqual([]);
});

test('a group that becomes an internal transfer leaves the list: the focus rests on the heading', async () => {
  open();
  await userEvent.selectOptions(await choice(PLACE), 'Pagamento do cartão de crédito');
  await userEvent.click(await screen.findByRole('button', { name: 'Criar regra' }));
  await waitFor(async () => expect(await names()).toEqual(['SEGURO INVENTADO', 'CAFE CENTRAL']));
  await waitFor(() => expect(document.activeElement).toBe(screen.getByRole('heading', { name: copy.list.heading.out })));
});

/** 120 places, the first the most expensive. */
const MANY = Array.from({ length: 120 }, (_, index): Entry => [
  '2026-03-01',
  `LOJA ${String.fromCharCode(65 + (index % 26))}${String.fromCharCode(65 + Math.floor(index / 26))}`,
  -100_000 + index * 100,
  'Supermercado',
  'spending',
]);
test('hundreds of groups: page by page, the page in the address; back from a group, on its row', async () => {
  open('/grupos', MANY);
  expect(await names()).toHaveLength(50);
  await userEvent.click(screen.getByRole('button', { name: 'Seguinte' }));
  await waitFor(async () => expect((await names())[0]).toBe('LOJA YB'));
  expect(address()).toBe('/grupos?page=2');
  expect(document.activeElement).toBe(screen.getByRole('heading', { name: copy.list.heading.out }));
  await userEvent.click(await link('LOJA ZB'));
  await screen.findByRole('heading', { level: 1, name: 'LOJA ZB' });
  await userEvent.click(await link('Voltar aos grupos'));
  await waitFor(async () => expect(document.activeElement).toBe(await link('LOJA ZB')));
  expect(address()).toBe('/grupos?page=2');
  // Another way of looking starts at the first page.
  await userEvent.click(option('Um mês'));
  await waitFor(() => expect(address()).toBe('/grupos?from=2026-03&to=2026-03'));
});

test('S-006/AC-4: a group opened: its name, its figures and each movement, with the whole description', async () => {
  open('/grupos?from=2026-03&to=2026-03');
  await userEvent.click(await link('CAFE CENTRAL'));
  await screen.findByRole('heading', { level: 1, name: 'CAFE CENTRAL' });
  // The browser keeps the titles of what was visited.
  expect(document.title).toBe('Grupo · Classificador Bancário');
  expect(screen.getByText('Saídas · março de 2026')).toBeDefined();
  expect(screen.getAllByRole('definition').slice(0, 1).map(({ textContent }) => plain(textContent))).toEqual(['2,50 €']);
  expect(screen.getByText(copy.detail.mixed)).toBeDefined();
  expect(await lines('Movimentos')).toEqual([
    ['13/03/2026', 'CAFE CENTRAL', 'Saída:-1,30 €', CARD_ID, 'Supermercado'],
    ['12/03/2026', 'CAFE CENTRAL', 'Saída:-1,20 €', CARD_ID, 'Restauração'],
  ]);
  // To correct them one by one, and back.
  await userEvent.click(await link('Corrigir em Movimentos'));
  expect(address()).toMatch(/^\/movimentos\?from=2026-03&to=2026-03&direction=out&counted_as=counted&group_id=[\w-]+$/);
  await userEvent.click(await link('Voltar ao grupo'));
  await screen.findByRole('heading', { level: 1, name: 'CAFE CENTRAL' });
});

test('S-006/AC-7 in the group itself: the choice, the message, and the focus on its name', async () => {
  open();
  await userEvent.click(await link(PLACE));
  await userEvent.selectOptions(await choice(PLACE), 'Supermercado');
  expect(screen.queryByText(copy.rule.beyond)).toBeNull();
  await userEvent.click(await screen.findByRole('button', { name: 'Criar regra' }));
  expect(await screen.findByText(/3 movimentos foram alterados/)).toBeDefined();
  expect((await screen.findByText(/^Todos estes movimentos estão em/)).textContent).toBe('Todos estes movimentos estão em «Supermercado».');
  expect(document.activeElement).toBe(screen.getByRole('heading', { level: 1, name: PLACE }));
  await userEvent.click(screen.getByRole('button', { name: 'Anular regra' }));
  expect(await choice(PLACE)).toBeDefined();
  expect(document.activeElement).toBe(screen.getByRole('heading', { level: 1, name: PLACE }));
});

test('a group that is gone, one without movements in these months, and an address without a group', async () => {
  open(`/grupos/grupo?group_id=${idOf('nenhum')}&from=2026-03&to=2026-03`);
  expect(await screen.findByText(messages.transactions.list.groupGone)).toBeDefined();
  expect((await link('Voltar aos grupos')).getAttribute('href')).toBe('/grupos?from=2026-03&to=2026-03');
  cleanup();
  open();
  const { href } = (await link(PLACE)) as HTMLAnchorElement;
  cleanup();
  open(`${new URL(href).pathname}${new URL(href).search}&from=2025-01&to=2025-01`);
  expect(await screen.findByText(copy.detail.nothing)).toBeDefined();
  cleanup();
  open('/grupos/grupo?group_id=PINGO');
  await table();
  expect(address()).toBe('/grupos');
});

test('a group far from the page of its address is found all the same', async () => {
  open('/grupos', MANY);
  await userEvent.click(await screen.findByRole('button', { name: 'Seguinte' }));
  const { href } = (await link('LOJA ZB')) as HTMLAnchorElement;
  cleanup();
  open(`/grupos/grupo?group_id=${new URL(href).searchParams.get('group_id')}`, MANY);
  await screen.findByRole('heading', { level: 1, name: 'LOJA ZB' });
});

test('what cannot be read is said, and asked for again; what is of something else is not left there', async () => {
  refuse = () => true;
  open();
  await userEvent.click(await screen.findByRole('button', { name: messages.errors.retry }));
  refuse = undefined;
  await userEvent.click(await screen.findByRole('button', { name: messages.errors.retry }));
  await table();
  refuse = (to) => to.includes('/reports/groups');
  await userEvent.click(option('Entradas'));
  expect(await screen.findByRole('alert')).toBeDefined();
  expect(screen.queryByRole('table')).toBeNull();
  expect(option('Entradas')).toHaveProperty('checked', true);
});

test('nothing imported yet, and an account without movements: the way to import', async () => {
  open('/grupos', []);
  expect(await screen.findByText(messages.transactions.empty)).toBeDefined();
  expect(screen.queryByRole('radio')).toBeNull();
  cleanup();
  open(`/grupos?account_id=${CARD}`);
  expect(await screen.findByText(messages.transactions.list.noneInAccount)).toBeDefined();
  expect(within(screen.getByRole('main')).getByRole('link', { name: 'Importar ficheiro' }).getAttribute('href')).toBe(
    `/importar?account_id=${CARD}`,
  );
});

/** The newest has no number: the text it proposes is not in the others. One more is of another place. */
const IN_PART: Entry[] = [
  ['2026-03-20', 'COMPRA LOJA AZUL', -4000, NONE, 'uncategorized'],
  ['2026-03-10', 'COMPRA 1234 LOJA AZUL', -3000, NONE, 'uncategorized'],
  ['2026-02-09', 'COMPRA 9876 LOJA AZUL', -2000, NONE, 'uncategorized'],
  ['2026-02-08', 'COMPRA 5521 LOJA AZUL', -1000, NONE, 'uncategorized'],
  ['2026-03-05', 'COMPRA LOJA AZUL DA PRAIA', -500, NONE, 'uncategorized'],
];
const BLUE = 'COMPRA LOJA AZUL';
const numbers = () =>
  [...document.querySelectorAll('dialog .preview__applies')].map(({ textContent }) => plain(textContent));

test('QA 1, QA 2: a rule that takes part of the group, and one of another, says both before, and again with each text', async () => {
  // In March there are only two of the four: the rule is of all of them.
  open('/grupos?from=2026-03&to=2026-03', IN_PART);
  await userEvent.selectOptions(await choice(BLUE), 'Supermercado');
  await waitFor(() =>
    expect(numbers()).toEqual([
      '2 passam para a categoria «Supermercado».',
      '1 dos que mudam não é deste grupo.',
      '3 dos 4 movimentos deste grupo ficam de fora e não mudam.',
    ]),
  );
  // Another text, another answer to all of it.
  const text = screen.getByRole('textbox');
  await userEvent.clear(text);
  await userEvent.type(text, 'LOJA AZUL');
  await waitFor(() =>
    expect(numbers()).toEqual(['5 passam para a categoria «Supermercado».', '1 dos que mudam não é deste grupo.']),
  );
  await userEvent.clear(text);
  await userEvent.type(text, '9876 LOJA');
  await waitFor(() =>
    expect(numbers()).toEqual(['1 passa para a categoria «Supermercado».', '3 dos 4 movimentos deste grupo ficam de fora e não mudam.']),
  );
  await userEvent.clear(text);
  await userEvent.type(text, 'DA PRAIA');
  await waitFor(() => expect(numbers()).toContain('Nenhum movimento deste grupo muda com esta regra.'));
});

test('QA 1: afterwards it says how many stayed out, leads to them, and there the others can still be given one', async () => {
  open('/grupos?from=2026-03&to=2026-03', IN_PART);
  await userEvent.selectOptions(await choice(BLUE), 'Supermercado');
  await userEvent.click(await screen.findByRole('button', { name: 'Criar regra' }));
  const left = await screen.findByText(/^3 movimentos deste grupo ficaram de fora e não mudaram\./);
  expect(left.closest('.message')!.className).toContain('warning');
  expect((await lines())[0]![4]).toBe('várias');
  await userEvent.click(within(left).getByRole('link', { name: 'Ver os movimentos deste grupo' }));
  await screen.findByRole('heading', { level: 1, name: BLUE });
  expect(address()).toMatch(/^\/grupos\/grupo\?group_id=[\w-]+$/);
  expect(await screen.findByText(/^3 ainda não têm nenhuma\./)).toBeDefined();
  expect(await link('Corrigir em Movimentos')).toBeDefined();

  await userEvent.selectOptions(await choice(BLUE), 'Supermercado');
  const text = await screen.findByRole('textbox');
  await userEvent.clear(text);
  await userEvent.type(text, 'LOJA AZUL');
  await waitFor(() =>
    expect(numbers()).toEqual(['3 passam para a categoria «Supermercado».', '1 dos 4 movimentos deste grupo fica de fora e não muda. 1 movimento deste grupo já está nesta categoria.']),
  );
  await userEvent.click(screen.getByRole('button', { name: 'Criar regra' }));
  // The one that was already there is not something to correct.
  const done = await screen.findByText(/3 movimentos foram alterados/);
  expect(done.closest('.message')!.className).toContain('success');
  expect(screen.queryByText(/ficou de fora/)).toBeNull();
  await waitFor(() => expect(screen.queryByRole('combobox', { name: /^Escolher categoria/ })).toBeNull());
});

test('QA 1: the page of a group promises nothing about what the rule takes', async () => {
  open('/grupos', IN_PART);
  await userEvent.click(await link(BLUE));
  await choice(BLUE);
  expect(screen.getByText('Nenhum destes movimentos tem categoria. Escolha uma e veja quais mudam, antes de criar a regra.')).toBeDefined();
  expect(screen.queryByText(/todos com a que escolher/)).toBeNull();
});

test('a group deleted in another window while its rule is offered: said, and nothing is created', async () => {
  open('/grupos', IN_PART);
  const select = await choice(BLUE);
  rows = rows.filter(({ place }) => place.endsWith('PRAIA'));
  await userEvent.selectOptions(select, 'Supermercado');
  expect(await screen.findByText(messages.transactions.list.groupGone)).toBeDefined();
  expect(screen.queryByRole('dialog')).toBeNull();
  expect(asked.filter((to) => to === '/api/rules')).toEqual([]);
  await waitFor(() => expect(document.activeElement).toBe(screen.getByRole('heading', { name: copy.list.heading.out })));
});

test('in the group itself, the way to what stayed out is "Movimentos"', async () => {
  open('/grupos', IN_PART);
  await userEvent.click(await link(BLUE));
  await userEvent.selectOptions(await choice(BLUE), 'Supermercado');
  await userEvent.click(await screen.findByRole('button', { name: 'Criar regra' }));
  const left = await screen.findByText(/^3 movimentos deste grupo ficaram de fora e não mudaram\./);
  expect(within(left).getByRole('link').getAttribute('href')).toMatch(/^\/movimentos\?direction=out&counted_as=counted&group_id=/);
});

test('review 4: a rule for a group of "Entradas" is about what came in, not about what went out to the same place', async () => {
  open('/grupos?direction=in', [
    ['2026-03-04', 'TRF 1234 LOJA AZUL', 5000, NONE, 'uncategorized'],
    ['2026-03-03', 'TRF 5678 LOJA AZUL', 4000, NONE, 'uncategorized'],
    ['2026-03-02', 'TRF 9999 LOJA AZUL', -1000, NONE, 'uncategorized'],
  ]);
  await userEvent.selectOptions(await choice('TRF LOJA AZUL'), 'Reembolsos');
  // It takes the whole group: nothing stays out, and nothing else changes.
  await waitFor(() => expect(numbers()).toEqual(['2 passam para a categoria «Reembolsos».']));
  await userEvent.click(screen.getByRole('button', { name: 'Criar regra' }));
  await screen.findByText(/criada\. 2 movimentos foram alterados/);
  expect(sent.length).toBeGreaterThan(1);
  expect(sent.map(({ group }) => group)).toEqual(sent.map(() => ({ group_id: expect.any(String), direction: 'in' })));
});

test('review 4: an internal transfer of the same place is not among the movements its total is made of', async () => {
  open('/grupos', [
    ['2026-03-10', 'TRF 1234 LOJA AZUL', -3000, 'Supermercado', 'spending'],
    ['2026-03-11', 'TRF 5678 LOJA AZUL', -9000, 'Pagamento do cartão de crédito', 'internal_transfer'],
  ]);
  await userEvent.click(await link('TRF LOJA AZUL'));
  await screen.findByRole('heading', { level: 1, name: 'TRF LOJA AZUL' });
  expect((await lines('Movimentos')).map(([, description]) => description)).toEqual(['TRF 1234 LOJA AZUL']);
  expect(screen.getByText('1 movimento')).toBeDefined();
});
