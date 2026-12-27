import { cleanup, render, screen, waitFor, within } from '@testing-library/react';
import userEvent from '@testing-library/user-event';
import { MemoryRouter, useLocation, useNavigate } from 'react-router';
import { afterEach, beforeEach, expect, test } from 'vitest';
import { answerWith } from '../../gallery/fake-api';
import { CARD, CHECKING, idOf, reportsOver, rowsOf, stoppedAt, type Row } from '../../gallery/report-data';
import type { Summary } from '../api/client';
import { messages } from '../messages';
import { ReportScreen } from './ReportScreen';

const copy = messages.report;
const text = (element: Element | null) => element?.textContent?.replaceAll('\u00a0', ' ');

const ACCOUNTS = [
  { id: CARD, name: 'Cartão', type: 'credit_card' as const },
  { id: CHECKING, name: 'Conta à ordem', type: 'checking' as const },
  { id: 'vazia', name: 'Conta vazia', type: 'checking' as const },
].map((one) => ({ ...one, has_mapping: true, transaction_count: 1 }));

/** What was asked, and a way to hold or refuse the answers. */
let asked: string[];
let hold: ((address: string) => Promise<void> | undefined) | undefined;
let refuse: boolean;
const original = window.fetch;
/** October has no movement; the card starts in January. */
const ROWS = rowsOf(8, { without: [5], cardFrom: 2 });

type Behind = Parameters<typeof reportsOver>[1];
function answers(rows: Row[], behind?: Behind) {
  answerWith({ accounts: ACCOUNTS, reports: reportsOver(rows, behind) });
  const answer = window.fetch;
  window.fetch = async (address, options) => {
    asked.push(String(address));
    await hold?.(String(address));
    return refuse && !String(address).includes('session') ? new Response('{}', { status: 500 }) : answer(address, options);
  };
}
beforeEach(() => {
  asked = [];
  hold = undefined;
  refuse = false;
});
afterEach(() => {
  cleanup();
  window.fetch = original;
});

let goBack: () => void;
function Address() {
  const { pathname, search } = useLocation();
  const navigate = useNavigate();
  goBack = () => void navigate(-1);
  return <p data-testid="address">{pathname + search}</p>;
}
function open(address = '/relatorio', rows = ROWS, behind?: Behind) {
  answers(rows, behind);
  render(
    <MemoryRouter initialEntries={[address]}>
      <ReportScreen />
      <Address />
    </MemoryRouter>,
  );
}
const address = () => screen.getByTestId('address').textContent;
const month = () => screen.findByRole<HTMLSelectElement>('combobox', { name: copy.month });
const account = () => screen.getByRole('combobox', { name: 'Conta' });
const button = (name: string) => screen.getByRole('button', { name });
const showing = (name: string) => screen.findByRole('heading', { level: 2, name: `Receitas e despesas de ${name}` });
const said = () => screen.getByRole('status').textContent;

test('S-007/AC-1: the most recent month with data, and the others by the buttons, over the empty ones', async () => {
  open();
  await showing('março de 2026');
  expect((await month()).value).toBe('2026-03');
  expect(button(copy.next).getAttribute('aria-disabled')).toBe('true');
  expect(said()).toBe('');

  for (const name of ['fevereiro de 2026', 'janeiro de 2026', 'dezembro de 2025', 'novembro de 2025', 'setembro de 2025']) {
    await userEvent.click(button(copy.previous));
    await showing(name);
    expect(document.activeElement).toBe(button(copy.previous));
    expect(said()).toBe(`Relatório de ${name}`);
  }
  expect(address()).toBe('/relatorio?month=2025-09');
  goBack();
  await showing('novembro de 2025');
});

test('the first month has none before it; its button keeps the focus and does nothing', async () => {
  open('/relatorio?month=2025-08');
  await showing('agosto de 2025');
  const previous = button(copy.previous);
  await userEvent.click(previous);
  expect(document.activeElement).toBe(previous);
  expect(address()).toBe('/relatorio?month=2025-08');
});

test('the list of months takes to any of them', async () => {
  open();
  const field = await month();
  expect([...field.options].map(({ textContent }) => textContent)).toEqual([
    'março de 2026',
    'fevereiro de 2026',
    'janeiro de 2026',
    'dezembro de 2025',
    'novembro de 2025',
    'setembro de 2025',
    'agosto de 2025',
  ]);
  await userEvent.selectOptions(field, 'novembro de 2025');
  await showing('novembro de 2025');
});

test('what is not a month is as if it was not there', async () => {
  open('/relatorio?month=2026-13');
  await showing('março de 2026');
});

test('a month without movements is said, and the buttons go to the nearest on each side', async () => {
  open('/relatorio?month=2025-10');
  expect(await screen.findByText('Não há movimentos em outubro de 2025.')).toBeDefined();
  expect((await month()).selectedOptions[0]!.textContent).toBe('outubro de 2025');
  expect(asked.some((one) => one.includes('/summary'))).toBe(false);
  await userEvent.click(button(copy.next));
  await showing('novembro de 2025');
});

test('S-007/AC-12: another account keeps the month when it has data there, or goes to its most recent', async () => {
  open('/relatorio?month=2026-02');
  await showing('fevereiro de 2026');
  await userEvent.selectOptions(account(), 'Cartão');
  await waitFor(() => expect(said()).toBe('Relatório de fevereiro de 2026, Cartão'));
  expect(address()).toBe(`/relatorio?month=2026-02&account_id=${CARD}`);
  expect(document.activeElement).toBe(account());
  cleanup();

  open('/relatorio?month=2025-09');
  await showing('setembro de 2025');
  await userEvent.selectOptions(account(), 'Cartão');
  await showing('março de 2026');
  // Coming back to it, or keeping the address, shows the same.
  await waitFor(() => expect(address()).toBe(`/relatorio?month=2026-03&account_id=${CARD}`));
  goBack();
  await showing('setembro de 2025');
});

test('an account without movements says so, and the others are one choice away', async () => {
  open('/relatorio?account_id=vazia');
  // Also said, for who does not see it, only after a change.
  expect(await screen.findByText('Ainda não há movimentos nesta conta.')).toBeDefined();
  expect(screen.getByRole('link', { name: 'Importar ficheiro' }).getAttribute('href')).toBe('/importar?account_id=vazia');
  await userEvent.selectOptions(account(), 'Todas as contas');
  await showing('março de 2026');
});

test('without any movement, only the way to import', async () => {
  open('/relatorio', []);
  expect(await screen.findByText('Ainda não há movimentos. Importe um ficheiro de extrato.')).toBeDefined();
  expect(screen.queryByRole('combobox')).toBeNull();
});

test('the month shown stays until the next arrives; an answer to an earlier choice is dropped', async () => {
  open();
  await showing('março de 2026');
  const waiting: (() => void)[] = [];
  hold = (one) => (one.includes('from=2026-02') ? new Promise<void>((go) => waiting.push(go)) : undefined);
  await userEvent.click(button(copy.previous));
  await waitFor(() => expect(waiting).toHaveLength(1));
  // The figures are still those of March, about to be replaced.
  expect((await showing('março de 2026')).closest('[aria-busy]')).not.toBeNull();
  // The button goes on from the month chosen, and not from the one shown.
  await userEvent.click(button(copy.previous));
  await showing('janeiro de 2026');
  waiting[0]!();
  await new Promise((go) => setTimeout(go, 20));
  await showing('janeiro de 2026');
  expect(said()).toBe('Relatório de janeiro de 2026');
});

test('a reading that fails: the figures of the other month go, and it can be tried again', async () => {
  open();
  await showing('março de 2026');
  refuse = true;
  await userEvent.click(button(copy.previous));
  expect(await screen.findByRole('alert')).toBeDefined();
  expect(screen.queryByRole('heading', { level: 2 })).toBeNull();
  refuse = false;
  await userEvent.click(button('Tentar de novo'));
  await showing('fevereiro de 2026');
  expect(screen.queryByRole('alert')).toBeNull();
});

test('S-007/AC-8: every figure leads to its movements, with the month and the account', async () => {
  open(`/relatorio?month=2026-03&account_id=${CARD}`);
  await showing('março de 2026');
  const scope = `account_id=${CARD}&from=2026-03&to=2026-03`;
  const uncategorized = idOf('Por categorizar');
  const linkIn = (place: Element, name: string | RegExp) =>
    within(place as HTMLElement).getByRole('link', { name }).getAttribute('href');
  const figure = (label: string) => screen.getAllByText(label, { selector: 'dt' })[0]!.parentElement!;
  const leads = (place: Element, name: string | RegExp, query: string) => {
    const [path, found] = linkIn(place, name)!.split('?');
    expect(path).toBe('/movimentos');
    expect([...new URLSearchParams(found)].sort()).toEqual([...new URLSearchParams(`${scope}&${query}`)].sort());
  };
  leads(figure(copy.balance), /€/, 'counted_as=counted');
  leads(figure(copy.income), /€/, 'counted_as=income');
  leads(figure(copy.spending), /€/, 'counted_as=spending');
  leads(figure(copy.fixed.total), /€/, 'counted_as=spending&fixed_commitment=true');
  leads(figure(copy.fixed.other), /€/, 'counted_as=spending&fixed_commitment=false');
  const spending = screen.getByRole('table', { name: copy.spendingByCategory });
  leads(spending, 'Supermercado', `category_id=${idOf('Supermercado')}`);
  leads(spending, 'Por categorizar', `category_id=${uncategorized}&direction=out`);
  const toKnow = screen.getByRole('region', { name: copy.toKnow });
  leads(toKnow, /^[1-9].*€$/, `category_id=${uncategorized}&direction=out`);
  leads(toKnow, /^0,00/, `category_id=${uncategorized}&direction=in`);
  leads(toKnow, 'Ver este movimento', `category_id=${uncategorized}`);
  const group = screen.getByRole('table', { name: copy.groups.heading });
  const { top_spending_groups: places } = reportsOver(ROWS)('summary', new URLSearchParams(scope)) as Summary;
  leads(
    group,
    'CINEMA INVENTADO',
    `group_id=${places.find(({ name }) => name === 'CINEMA INVENTADO')!.group_id}&direction=out&counted_as=counted`,
  );
}, 10_000);

test('S-007/AC-2, AC-7: the figures by their names, and what is uncategorized on each side', async () => {
  const row = (place: string, cents: number, category: string, kind: Row['kind']): Row => ({
    month: '2026-03',
    day: 5,
    place,
    cents,
    category,
    kind,
    account: CHECKING,
  });
  open('/relatorio', [
    row('ORDENADO', 150_000, 'Salário', 'income'),
    row('RENDA', -80_000, 'Habitação', 'spending'),
    row('LOJA', -15_000, 'Supermercado', 'spending'),
    row('SEM CATEGORIA', -5_000, 'Por categorizar', 'uncategorized'),
    row('CARTAO', -30_000, 'Pagamento do cartão de crédito', 'internal_transfer'),
  ]);
  await showing('março de 2026');
  const figures = screen.getAllByRole('definition').map(text);
  expect(figures.slice(0, 2)).toEqual(['500,00 €', 'Em 05/03/2026']);
  expect(figures).toContain('1 500,00 €');
  expect(figures).toContain('1 000,00 €');
  // S-007/AC-5: 800,00 € of 1 500,00 €.
  expect(figures.slice(-3)).toEqual(['800,00 €', '200,00 €', '53%']);
  expect(text(screen.getByRole('region', { name: copy.toKnow }))).toContain(
    '1 movimento por categorizar: 50,00 € de saídas e 0,00 € de entradas.',
  );
  expect(document.body.textContent).not.toContain('Saldo');
});

test('spending above income is negative; without income there is no percentage of it', async () => {
  open('/relatorio', rowsOf(1).filter(({ kind }) => kind === 'spending'));
  await showing('março de 2026');
  const [balance] = screen.getAllByRole('definition');
  expect(text(balance!)).toMatch(/^-/);
  expect(text(screen.getByText(copy.fixed.share).parentElement)).toContain('—sem valor');
  expect(screen.getByText(copy.noIncome)).toBeDefined();
  expect(screen.queryByRole('region', { name: copy.toKnow })).toBeNull();
});

test('SP-020/TC-5: a month that an account left in doubt says so, with its import; the others do not', async () => {
  const rows = rowsOf(6, { cardUntil: 2 }).filter(({ kind }) => kind !== 'uncategorized');
  const behind = [stoppedAt('credit_card', '2026-01-24', '2026-01')];
  open('/relatorio?month=2026-02', rows, behind);
  await showing('fevereiro de 2026');
  const toKnow = within(screen.getByRole('region', { name: copy.toKnow }));
  expect(toKnow.getByText(/^O cartão/).textContent).toBe(
    'O cartão «Cartão» só tem movimentos até 24/01/2026: podem faltar compras deste mês.',
  );
  expect(toKnow.getByRole('link', { name: 'Importar ficheiro para «Cartão»' }).getAttribute('href')).toBe(
    `/importar?account_id=${CARD}`,
  );
  expect(toKnow.getByText('E se não faltar nada?')).toBeDefined();
  await userEvent.selectOptions(await month(), 'dezembro de 2025');
  await showing('dezembro de 2025');
  expect(screen.queryByRole('region', { name: copy.toKnow })).toBeNull();
  cleanup();
  open(`/relatorio?month=2026-01&account_id=${CARD}`, rows, behind);
  await showing('janeiro de 2026');
  expect(screen.queryByText(/só tem movimentos/)).toBeNull();
});

test('SP-021/TC-1: with a bill that proves it, the month says so too, and what makes the sentence go away', async () => {
  const rows = rowsOf(6, { cardUntil: 2 });
  open('/relatorio?month=2026-03', rows, [stoppedAt('credit_card', '2026-01-24', '2026-01', '2026-02-11')]);
  await showing('março de 2026');
  const toKnow = within(screen.getByRole('region', { name: copy.toKnow }));
  expect(toKnow.getByText(/^O cartão/).textContent).toBe(
    'O cartão «Cartão» só tem movimentos até 24/01/2026: podem faltar compras deste mês. Em 11/02/2026 foi paga uma conta do cartão que não está nos ficheiros que importou.',
  );
  expect(
    toKnow.getByText(
      'O pagamento de 11/02/2026 mostra que falta um extrato do cartão. O aviso desaparece quando importar o ficheiro que o tem.',
    ),
  ).toBeDefined();
});
