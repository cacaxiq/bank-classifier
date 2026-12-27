import { cleanup, render, screen, waitFor, within } from '@testing-library/react';
import userEvent from '@testing-library/user-event';
import { MemoryRouter, useLocation } from 'react-router';
import { afterEach, expect, test } from 'vitest';
import { answerWith } from '../../gallery/fake-api';
import { CARD, CHECKING, daysOf, idOf, REPORT_CATEGORIES, reportsOver, rowsOf, stoppedAt, type Row } from '../../gallery/report-data';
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
function open(
  address: string,
  rows: Row[],
  behind?: Parameters<typeof reportsOver>[1],
  accounts = ACCOUNTS,
  noChecking?: Parameters<typeof reportsOver>[3],
) {
  answerWith({
    accounts: accounts.map((one) => ({ ...one, ...daysOf(rows, one.id) })),
    categories: REPORT_CATEGORIES,
    reports: reportsOver(rows, behind, undefined, noChecking),
  });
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
  expect(screen.getByText('Pode estar incompleto')).toBeDefined();
  expect(screen.getByText('Cartão desde 05/12/2025')).toBeDefined();
  // Said beside the month and in the drawing, and by no sentence above it.
  expect(screen.queryByText(/^Os movimentos/)).toBeNull();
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

const plain = (text: string | null | undefined) => text?.replaceAll('\u00a0', ' ');
const STOPPED = rowsOf(12, { cardUntil: 2 });
const CARD_BEHIND = stoppedAt('credit_card', '2026-01-24', '2026-01');
const sentences = () => [...document.querySelectorAll('.behind > p')].map(({ textContent }) => plain(textContent));

test('SP-020/TC-1, TC-3, TC-5: a card that stopped is told once, with its import, and its months are not drawn as whole', async () => {
  open('/evolucao', STOPPED, [CARD_BEHIND]);
  const rows = await lines(copy.months);
  expect(rows.slice(0, 4).map(([month]) => month)).toEqual([
    'março de 2026 até 28/03 · sem compras do cartão',
    'fevereiro de 2026 sem compras do cartão',
    'janeiro de 2026 cartão até 24/01',
    'dezembro de 2025',
  ]);
  expect(drawn('out').slice(-4)).toEqual([false, true, true, true]);
  expect(drawn('difference').slice(-4)).toEqual([false, true, true, true]);
  expect(drawn('in').slice(-4)).toEqual([false, false, false, true]);
  expect(sentences()).toEqual(['O cartão «Cartão» só tem movimentos até 24/01/2026: podem faltar as compras daí em diante.']);
  const button = screen.getByRole('link', { name: 'Importar ficheiro para «Cartão»' });
  expect(button.getAttribute('href')).toBe(`/importar?account_id=${CARD}`);
  await userEvent.click(screen.getByText('E se não faltar nada?'));
  expect(
    screen.getByText(
      'Importe outra vez o ficheiro mais recente deste cartão: mesmo que não traga movimentos novos, o aviso desaparece. Se o cartão está parado há mais de cinco semanas, desaparece sozinho cerca de três meses depois do último movimento, desde que a conta à ordem não tenha mais pagamentos dele.',
    ),
  ).toBeDefined();
  // One account alone: its own ends, as always.
  await userEvent.selectOptions(await field('Conta'), 'Cartão');
  await waitFor(() => expect(sentences()).toEqual([]));
  expect((await lines(copy.months))[0]![0]).toBe('janeiro de 2026 até 24/01');
});

test('SP-021/TC-1, TC-3: a bill that proves it is told after the sentence, and no advice is given that does not work', async () => {
  const PAID = 'Em 11/03/2026 foi paga uma conta do cartão que não está nos ficheiros que importou.';
  const DETAIL =
    'E se não faltar nada?O pagamento de 11/03/2026 mostra que falta um extrato do cartão. O aviso desaparece quando importar o ficheiro que o tem.';
  const details = () => [...document.querySelectorAll('.behind details')].map(({ textContent }) => plain(textContent));
  const proven = stoppedAt('credit_card', '2026-01-24', '2026-01', '2026-03-11');
  open('/evolucao', STOPPED, [proven]);
  await table(copy.months);
  expect(sentences()).toEqual([
    `O cartão «Cartão» só tem movimentos até 24/01/2026: podem faltar as compras daí em diante. ${PAID}`,
  ]);
  expect(details()).toEqual([DETAIL]);
  cleanup();
  // The bill cannot be given to one of two cards; a checking account goes on with its own detail.
  const other = { ...proven, account_id: 'outro', account_name: 'Outro cartão', last_movement_date: '2026-01-30', in_doubt_from: '2026-02' };
  open('/evolucao', STOPPED, [proven, other, stoppedAt('checking', '2026-02-14', '2026-02')]);
  await table(copy.months);
  expect(sentences().map((said) => said!.endsWith(PAID))).toEqual([true, true, false]);
  expect(details().slice(0, 2)).toEqual([DETAIL, DETAIL]);
  expect(details()[2]).toContain('desta conta');
});

test('SP-021/TC-5: a month in the middle without the checking account is there, drawn as incomplete, without a sentence', async () => {
  // January has only what was bought with the card.
  const rows = rowsOf(6).filter(({ month, account }) => month !== '2026-01' || account === CARD);
  open('/evolucao', rows, [], ACCOUNTS, ['2026-01']);
  const all = await lines(copy.months);
  expect(all).toHaveLength(6);
  expect(all[2]!.slice(0, 2)).toEqual(['janeiro de 2026 sem movimentos da conta à ordem', '0,00 €']);
  expect(drawn('out')).toEqual([false, false, false, true, false, true]);
  expect(drawn('difference')).toEqual([false, false, false, true, false, true]);
  expect(sentences()).toEqual([]);
  expect(document.querySelector('.evolution__missing')).toBeNull();
  // A category of what comes in is in doubt there too.
  await userEvent.selectOptions(await field(copy.category), 'Salário');
  expect((await lines('Salário por mês'))[2]![0]).toBe('janeiro de 2026 sem movimentos da conta à ordem');
});

test('SP-020 Behavior 4: with a category followed, only its panel has the sentence; for income, only of checking accounts', async () => {
  const behind = [CARD_BEHIND, stoppedAt('checking', '2026-02-14', '2026-02')];
  const panels = async (category: string) => {
    open(`/evolucao?category_id=${idOf(category)}`, STOPPED, behind);
    await table(copy.months);
    const all = [...document.querySelectorAll('.panel')].map((panel) =>
      [...panel.querySelectorAll('.behind bdi:first-child')].map(({ textContent }) => textContent),
    );
    const last = (await lines(`${category} por mês`))[0]![0];
    cleanup();
    return { all, last };
  };
  expect(await panels('Supermercado')).toEqual({
    all: [['Cartão', 'Conta à ordem'], []],
    last: 'março de 2026 até 28/03 · sem movimentos de uma conta à ordem · sem compras do cartão',
  });
  expect(await panels('Salário')).toEqual({
    all: [['Conta à ordem'], []],
    last: 'março de 2026 até 28/03 · sem movimentos de uma conta à ordem',
  });
});

test('with a category, an account that stopped and older bills: at most two sentences before its chart', async () => {
  open(`/evolucao?category_id=${idOf('Supermercado')}`, rowsOf(8, { cardFrom: 5, cardUntil: 2 }), [CARD_BEHIND]);
  await table(copy.months);
  const [followed, all] = [...document.querySelectorAll<HTMLElement>('.panel')];
  expect(followed!.querySelectorAll('.notes > p, .notes > div > p')).toHaveLength(2);
  expect(within(followed!).queryByText(/pagamentos do cartão \(/)).toBeNull();
  expect(within(all!).getByText(/pagamentos do cartão \(/)).toBeDefined();
});

test('SP-020/TC-4: a checking account that stopped; the only one is not said to go away by itself', async () => {
  const behind = [stoppedAt('checking', '2026-02-14', '2026-02')];
  open('/evolucao', rowsOf(4), behind);
  await table(copy.months);
  expect(sentences()).toEqual([
    'A conta «Conta à ordem» só tem movimentos até 14/02/2026: podem faltar as receitas e as despesas daí em diante.',
  ]);
  expect(drawn('in')).toEqual([false, false, true, true]);
  const detail = () => document.querySelector('.behind details')!.textContent;
  const only =
    'E se não faltar nada?Importe outra vez o ficheiro mais recente desta conta: mesmo que não traga movimentos novos, o aviso desaparece, a não ser que a conta esteja parada há mais de cinco semanas.';
  expect(detail()).toBe(only);
  cleanup();
  const other = { ...ACCOUNTS[1]!, id: 'outra', name: 'Outra conta' };
  // One without movements is no other account yet.
  open('/evolucao', rowsOf(4), behind, [...ACCOUNTS, { ...other, id: 'vazia' }]);
  await table(copy.months);
  expect(detail()).toBe(only);
  cleanup();
  // The other one stopped long ago: it has movements all the same.
  const rows = rowsOf(4);
  open('/evolucao', [...rows, { ...rows[0]!, month: '2025-01', account: 'outra' }], behind, [...ACCOUNTS, other]);
  await table(copy.months);
  expect(detail()).toBe(
    'E se não faltar nada?Importe outra vez o ficheiro mais recente desta conta: mesmo que não traga movimentos novos, o aviso desaparece. Se a conta está parada há mais de cinco semanas, desaparece sozinho cerca de três meses depois do último movimento.',
  );
});

test('QA 3: a card from July in the place of one until June: no mark, no note, no line, no sentence', async () => {
  const rows = rowsOf(12).map((row) =>
    row.account === CARD && row.month >= '2025-07' ? { ...row, account: 'novo' } : row,
  );
  open('/evolucao', rows, [], [...ACCOUNTS, { ...ACCOUNTS[0]!, id: 'novo', name: 'Cartão novo' }]);
  const names = (await lines(copy.months)).map(([month]) => month);
  expect(names.filter((name) => /cart(ão|ões)/.test(name!))).toEqual([]);
  expect(names[0]).toBe('março de 2026 até 28/03');
  expect(drawn('out').filter(Boolean)).toHaveLength(1);
  expect(document.querySelector('.months__since')).toBeNull();
  expect(sentences()).toEqual([]);
});

test('SP-020/TC-7: a card that begins after the range leaves its months in doubt, without a line', async () => {
  open('/evolucao?from=2025-10&to=2025-11', rowsOf(6, { cardFrom: 3 }));
  expect((await lines(copy.months)).map(([month]) => month)).toEqual([
    'novembro de 2025 sem compras do cartão',
    'outubro de 2025 sem compras do cartão',
  ]);
  expect(drawn('out')).toEqual([true, true]);
  expect(screen.queryByText(/^Cartão desde/)).toBeNull();
});

test('SP-020/TC-8: after a gap of years, "De" and "Até" are the first and the last month of the table', async () => {
  const rows = rowsOf(4).filter(({ account }) => account === CHECKING);
  open('/evolucao', [...rows, { ...rows[0]!, month: '1990-01' }]);
  const months = (await lines(copy.months)).map(([month]) => month);
  const chosen = async (name: string) => (await field(name)).selectedOptions[0]!.textContent;
  expect(months.at(-1)).toBe(await chosen(copy.from));
  expect(months[0]).toBe(`${await chosen(copy.to)} até 28/03`);
  expect(months.at(-1)).toBe('abril de 2025');
});

test('whole months: nothing is said nor drawn as missing; a range inside the data is whole too', async () => {
  const whole = rowsOf(3).flatMap((row) => (row.day === 1 ? [row, { ...row, day: 31 }] : [row]));
  open('/evolucao', whole);
  await table(copy.months);
  expect(screen.queryByText(/incompleto/)).toBeNull();
  expect(screen.queryByText(/pagamentos? do cartão/)).toBeNull();
  expect(drawn('out')).toEqual([false, false, false]);
  cleanup();
  open('/evolucao?from=2025-06&to=2025-08', rowsOf(12));
  expect((await lines(copy.months)).map(([month]) => month)).toEqual(['agosto de 2025', 'julho de 2025', 'junho de 2025']);
  expect(screen.queryByText(/incompleto/)).toBeNull();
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
