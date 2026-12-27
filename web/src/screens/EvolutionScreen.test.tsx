import { cleanup, render, screen, waitFor, within } from '@testing-library/react';
import userEvent from '@testing-library/user-event';
import { MemoryRouter, useLocation } from 'react-router';
import { afterEach, expect, test } from 'vitest';
import { answerWith } from '../../gallery/fake-api';
import { CARD, CHECKING, firstDayOf, idOf, REPORT_CATEGORIES, reportsOver, rowsOf, type Row } from '../../gallery/report-data';
import { messages } from '../messages';
import { EvolutionScreen } from './EvolutionScreen';

const copy = messages.evolution;
const ACCOUNTS = [
  { id: CARD, name: 'Cartão', type: 'credit_card' as const },
  { id: CHECKING, name: 'Conta à ordem', type: 'checking' as const },
].map((one) => ({ ...one, has_mapping: true, transaction_count: 1 }));

const original = window.fetch;
afterEach(() => {
  cleanup();
  window.fetch = original;
});
function Address() {
  const { pathname, search } = useLocation();
  return <p data-testid="address">{pathname + search}</p>;
}
function open(address: string, rows: Row[]) {
  answerWith({
    accounts: ACCOUNTS.map((one) => ({ ...one, first_movement_date: firstDayOf(rows, one.id) })),
    categories: REPORT_CATEGORIES, reports: reportsOver(rows) });
  render(
    <MemoryRouter initialEntries={[address]}>
      <EvolutionScreen />
      <Address />
    </MemoryRouter>,
  );
}
const address = () => screen.getByTestId('address').textContent;
const field = (name: string) => screen.findByRole<HTMLSelectElement>('combobox', { name });
const table = (name: string) => screen.findByRole('table', { name });
const lines = async (name: string) =>
  within(await table(name))
    .getAllByRole('row')
    .slice(1)
    .map((row) =>
      [...row.children].map((cell) => cell.textContent.replaceAll('\u00a0', ' ').replace('—sem valor', '—')),
    );
const image = () => screen.queryByRole('img', { name: /Receitas e despesas por mês/ });
const said = () => screen.getByRole('status').textContent;

test('S-007/AC-9, AC-11: the last twelve months, as a chart and as a table, with an empty one at zero', async () => {
  open('/evolucao', rowsOf(14, { without: [5] }));
  const rows = await lines(copy.months);
  expect(rows).toHaveLength(12);
  expect(rows[0]![0]).toBe('março de 2026 até 28/03');
  expect(rows[5]).toEqual(['outubro de 2025', '0,00 €', '0,00 €', '0,00 €']);
  expect(rows[11]![0]).toBe('abril de 2025');
  expect(image()!.getAttribute('aria-label')).toBe(
    'Receitas e despesas por mês, de abril de 2025 a março de 2026. Os valores estão na tabela a seguir.',
  );
  expect((await field(copy.from)).value).toBe('2025-04');
  expect((await field(copy.to)).value).toBe('2026-03');
  expect(said()).toBe('');
});

test('S-007/AC-9: a shorter history starts at its first month, with the gap inside it', async () => {
  open('/evolucao', rowsOf(4, { without: [1, 2] }));
  const rows = await lines(copy.months);
  expect(rows.map(([month]) => month)).toEqual(['março de 2026 até 28/03', 'fevereiro de 2026', 'janeiro de 2026', 'dezembro de 2025']);
  expect(rows[1]!.slice(1)).toEqual(['0,00 €', '0,00 €', '0,00 €']);
});

test('the ends of the range: every month between the first and the last; one takes the other along', async () => {
  open('/evolucao', rowsOf(14, { without: [5] }));
  const from = await field(copy.from);
  expect(from.options).toHaveLength(14);
  await userEvent.selectOptions(await field(copy.to), 'junho de 2025');
  await waitFor(async () => expect(await lines(copy.months)).toHaveLength(3));
  expect(address()).toBe('/evolucao?from=2025-04&to=2025-06');
  expect(said()).toBe('Evolução de abril de 2025 a junho de 2025');
  await userEvent.selectOptions(await field(copy.from), 'agosto de 2025');
  await waitFor(() => expect(address()).toBe('/evolucao?from=2025-08&to=2025-08'));
  // One month alone is not compared.
  expect(await screen.findByText(copy.tooFew)).toBeDefined();
  expect(image()).toBeNull();
  expect(await lines(copy.months)).toHaveLength(1);
});

test('more than 60 months: said under the first end, and the figures stay', async () => {
  open('/evolucao', rowsOf(70));
  await table(copy.months);
  await userEvent.selectOptions(await field(copy.from), 'junho de 2020');
  const from = await field(copy.from);
  expect(from.getAttribute('aria-invalid')).toBe('true');
  expect(screen.getByRole('alert').textContent).toBe(copy.tooLong);
  expect(await lines(copy.months)).toHaveLength(12);
  expect(address()).toBe('/evolucao');
  // Bringing the other end closer is enough.
  await userEvent.selectOptions(await field(copy.to), 'junho de 2021');
  await waitFor(async () => expect(await lines(copy.months)).toHaveLength(13));
  expect(screen.queryByRole('alert')).toBeNull();
});

test('S-007/AC-10: one category month by month, with the difference in euros and in percent', async () => {
  const row = (month: string, cents: number): Row => ({
    month,
    day: 1,
    place: 'LOJA',
    cents,
    category: 'Supermercado',
    kind: 'spending',
    account: CARD,
  });
  open('/evolucao', [row('2025-11', -10_000), row('2025-12', -11_000), row('2026-02', -5_000), row('2026-03', -4_850)]);
  await table(copy.months);
  const category = await field(copy.category);
  const options = [...category.options].map(({ textContent }) => textContent);
  expect(options[0]).toBe('Nenhuma');
  expect(options).not.toContain('Por categorizar');
  expect(options).not.toContain('Pagamento do cartão de crédito');
  await userEvent.selectOptions(category, 'Supermercado');
  expect(await lines('Supermercado por mês')).toEqual([
    ['março de 2026 até 01/03', '48,50 €', '-1,50 €', '-3%'],
    ['fevereiro de 2026', '50,00 €', '+50,00 €', '—'],
    ['janeiro de 2026', '0,00 €', '-110,00 €', '-100%'],
    ['dezembro de 2025', '110,00 €', '+10,00 €', '+10%'],
    ['novembro de 2025', '100,00 €', '—', '—'],
  ]);
  const { href } = within(await table('Supermercado por mês')).getAllByRole<HTMLAnchorElement>('link')[0]!;
  expect([...new URL(href).searchParams].sort()).toEqual([
    ['category_id', idOf('Supermercado')],
    ['from', '2026-03'],
    ['to', '2026-03'],
  ]);
  // Its panel is before the one of all the months.
  expect(screen.getAllByRole('heading', { level: 2 }).map(({ textContent }) => textContent)).toEqual([
    'Supermercado',
    copy.months,
  ]);
  expect(said()).toBe('Evolução de novembro de 2025 a março de 2026, Supermercado');
});

test('S-007/AC-12: another account goes back to its own months and keeps the category; its links have it', async () => {
  open(`/evolucao?from=2025-05&to=2025-06&category_id=${idOf('Supermercado')}`, rowsOf(12, { cardFrom: 3 }));
  await table(copy.months);
  await userEvent.selectOptions(await field('Conta'), 'Cartão');
  await waitFor(async () => expect(await lines(copy.months)).toHaveLength(4));
  expect(address()).toBe(`/evolucao?account_id=${CARD}&category_id=${idOf('Supermercado')}`);
  expect(document.activeElement).toBe(await field('Conta'));
  const months = within(await table(copy.months)).getAllByRole('link');
  expect(months[0]!.getAttribute('href')).toBe(`/relatorio?month=2026-03&account_id=${CARD}`);
});

test('a category that cannot be followed, or a range that cannot be read, is as if it was not there', async () => {
  open(`/evolucao?from=2026-03&to=2025-01&category_id=${idOf('Por categorizar')}`, rowsOf(14));
  expect(await lines(copy.months)).toHaveLength(12);
  expect((await field(copy.category)).value).toBe('');
  expect(screen.queryByRole('alert')).toBeNull();
});

const drawn = (mark: string) => {
  const all = [...document.querySelectorAll(`.months__drawing .months__mark--${mark}`)];
  return all.map((one) => one.classList.contains('months__mark--partial'));
};

test('SP-013/TC-2: the months before the card, and the one that is not over, are not drawn as whole ones', async () => {
  open('/evolucao', rowsOf(6, { cardFrom: 3, until: 14 }));
  const rows = await lines(copy.months);
  expect(rows.map(([month]) => month)).toEqual([
    'março de 2026 até 14/03',
    'fevereiro de 2026',
    'janeiro de 2026',
    'dezembro de 2025 cartão desde 05/12',
    'novembro de 2025 sem compras do cartão',
    'outubro de 2025 sem compras do cartão',
  ]);
  // What came in is whole without the card; what went out and the difference are not.
  expect(drawn('in')).toEqual([false, false, false, false, false, true]);
  expect(drawn('out')).toEqual([true, true, false, false, false, true]);
  expect(drawn('difference')).toEqual([true, true, false, false, false, true]);
  expect(screen.getByText('Mês incompleto')).toBeDefined();
  expect(screen.getByText('Cartão desde 05/12/2025')).toBeDefined();
  // Only the end in doubt is named.
  expect(screen.getByText('Os movimentos vão até 14/03/2026: o último mês pode não estar completo.')).toBeDefined();
  expect(screen.getByText(/^2 pagamentos do cartão \(/)).toBeDefined();
});

test('QA 1: the card is marked where it begins also when nothing is known of older bills', async () => {
  const rows = rowsOf(6, { cardFrom: 3 }).filter(({ kind }) => kind !== 'internal_transfer');
  open('/evolucao', rows);
  await table(copy.months);
  expect(screen.queryByText(/pagamentos? do cartão/)).toBeNull();
  expect(screen.getByText('Cartão desde 05/12/2025')).toBeDefined();
  expect(drawn('out')).toEqual([true, true, false, false, false, true]);
  cleanup();
  // The checking account alone never had those purchases: nothing begins in it.
  open(`/evolucao?account_id=${CHECKING}`, rows);
  await table(copy.months);
  expect(screen.queryByText('Cartão desde 05/12/2025')).toBeNull();
  expect(drawn('out')).toEqual([false, false, false, false, false, true]);
});

test('whole months: nothing is said nor drawn as missing; a range inside the data is whole too', async () => {
  const whole = rowsOf(3).flatMap((row) => (row.day === 1 ? [row, { ...row, day: 31 }] : [row]));
  open('/evolucao', whole);
  await table(copy.months);
  expect(screen.queryByText(/completo/)).toBeNull();
  expect(screen.queryByText(/pagamentos? do cartão/)).toBeNull();
  expect(drawn('out')).toEqual([false, false, false]);
  cleanup();
  open('/evolucao?from=2025-06&to=2025-08', rowsOf(12));
  expect((await lines(copy.months)).map(([month]) => month)).toEqual(['agosto de 2025', 'julho de 2025', 'junho de 2025']);
  expect(screen.queryByText(/completo/)).toBeNull();
});

test('QA 2: beside a category followed, how much has no category yet, and the way to it', async () => {
  open(`/evolucao?category_id=${idOf('Supermercado')}`, rowsOf(3));
  await table('Supermercado por mês');
  const text = screen.getByText(/por categorizar neste período/);
  expect(text.textContent.replaceAll('\u00a0', ' ')).toBe(
    'Há 2 movimentos por categorizar neste período (71,32 €). Os que forem de «Supermercado» faltam neste total.',
  );
  const { href } = screen.getByRole<HTMLAnchorElement>('link', { name: 'Ver estes movimentos' });
  expect([...new URL(href).searchParams].sort()).toEqual([
    ['category_id', idOf('Por categorizar')],
    ['direction', 'out'],
    ['from', '2026-01'],
    ['to', '2026-03'],
  ]);
  cleanup();
  // Nothing uncategorized: nothing said. Nothing followed: neither.
  open(`/evolucao?category_id=${idOf('Supermercado')}`, rowsOf(3).filter(({ kind }) => kind !== 'uncategorized'));
  await table('Supermercado por mês');
  expect(screen.queryByText(/por categorizar/)).toBeNull();
});

test('QA 8: with an income category followed, the card is a matter of the panel of all the months', async () => {
  open(`/evolucao?category_id=${idOf('Salário')}`, rowsOf(6, { cardFrom: 3, until: 14 }));
  const months = (await lines('Salário por mês')).map(([month]) => month);
  expect(months).toEqual([
    'março de 2026 até 14/03',
    'fevereiro de 2026',
    'janeiro de 2026',
    'dezembro de 2025',
    'novembro de 2025',
    'outubro de 2025',
  ]);
  const panel = screen.getByRole('region', { name: 'Salário' });
  expect(within(panel).queryByText(/cartão/i)).toBeNull();
  expect(within(screen.getByRole('region', { name: copy.months })).getByText(/^2 pagamentos do cartão/)).toBeDefined();
});

test.each(['from=2010-01', 'to=2062-03', 'from=2019-01&to=2019-12', 'from=2025-05&to=2062-01'])(
  'a range typed by hand that is not in the data (%s) leads back to a valid one',
  async (typed) => {
    open(`/evolucao?${typed}`, rowsOf(14));
    expect(await lines(copy.months)).toHaveLength(12);
    expect((await field(copy.from)).value).toBe('2025-04');
    expect((await field(copy.to)).value).toBe('2026-03');
    // And the next choice does not carry it along.
    await userEvent.selectOptions(await field(copy.category), 'Supermercado');
    await table('Supermercado por mês');
    expect(address()).toBe(`/evolucao?category_id=${idOf('Supermercado')}`);
  },
);

test('no movements at all, and none in one account', async () => {
  open('/evolucao', []);
  expect(await screen.findByText('Ainda não há movimentos. Importe um ficheiro de extrato.')).toBeDefined();
  cleanup();
  open(`/evolucao?account_id=${CARD}`, rowsOf(3, { cardFrom: -1 }));
  expect(await screen.findByText('Ainda não há movimentos nesta conta.')).toBeDefined();
  expect(screen.queryByRole('combobox', { name: copy.from })).toBeNull();
  expect(await field('Conta')).toBeDefined();
});
